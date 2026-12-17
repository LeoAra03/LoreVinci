//! Bucle de turno (§5.7) y superficie del motor (Anexo D).
//!
//! Un turno es una acción: Intención → Reglas → Mundo → Canon → Narración.
//! `resolve` recibe la intención del jugador y una obra, y devuelve la
//! salida del motor sin I/O. El azar pasa siempre por el `Rng` de la obra
//! (semilla `{run_id}:{turn}:{salt}`); ninguna tirada se cuela aparte.
//! La partida cerrada no se reabre: `resolve` sobre una obra cerrada
//! devuelve `EngineError::PartidaCerrada`.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::game::dice::{self, Deltas, Ventaja};
use crate::game::model::Run;

/// La tirada del Anexo D (definida en `dice`, re-exportada aquí por ser
/// parte de la superficie del motor).
pub use crate::game::dice::Roll;

/// La clase de acción del Anexo D. Cada una arrastra su base de clase
/// (decisión 10 del ARCHITECTURE: diálogo común, combate y gestión
/// exigentes; la épica queda para los momentos que la pidan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Intent {
    Dialogue,
    Combat,
    Exploration,
    Skill,
    Social,
    Management,
}

impl Intent {
    pub fn class(&self) -> dice::Class {
        match self {
            Intent::Dialogue => dice::Class::Comun,
            Intent::Exploration => dice::Class::Media,
            Intent::Social => dice::Class::Media,
            Intent::Skill => dice::Class::Dura,
            Intent::Management => dice::Class::Dura,
            Intent::Combat => dice::Class::Experta,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Intent::Dialogue => "diálogo",
            Intent::Combat => "combate",
            Intent::Exploration => "exploración",
            Intent::Skill => "habilidad",
            Intent::Social => "social",
            Intent::Management => "gestión",
        }
    }
}

/// Entrada del turno (Anexo D).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnInput {
    pub intent: Intent,
    pub raw: String,
    pub target: Option<String>,
    pub declared_combo: Option<String>,
}

/// Vista de reloj para la salida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClockView {
    pub key: String,
    pub n: u8,
    pub max: u8,
}

/// Salida del turno (Anexo D): beats, eventos, tirada, relojes, hechos y
/// avisos. Todo va al ledger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnOutput {
    pub beats: Vec<String>,
    pub events: Vec<String>,
    pub roll: Option<Roll>,
    pub clocks: Vec<ClockView>,
    pub facts: Vec<String>,
    pub notices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// La partida está cerrada y no se reabre (§5.7).
    PartidaCerrada,
    /// El objetivo declarado no existe en el mundo.
    ObjetivoDesconocido(String),
    /// El combo declarado no es válido.
    ComboNoValido(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::PartidaCerrada => write!(f, "la partida está cerrada y no se reabre"),
            EngineError::ObjetivoDesconocido(t) => write!(f, "objetivo desconocido: {t}"),
            EngineError::ComboNoValido(c) => write!(f, "combo no válido: {c}"),
        }
    }
}

impl std::error::Error for EngineError {}

const COMBO_MAX: usize = 200;

/// Función de narración del paso 5 (§5.7): recibe la obra, la intención y la
/// tirada ya resuelta, y devuelve `(beats, avisos)`. La composición 3.0 del
/// engine es el valor por defecto; `narrator` (§5.8) se enchufa desde la
/// capa de comandos con `resolve_con`.
pub type Narrar<'a> = &'a dyn Fn(&mut Run, &TurnInput, Roll) -> (Vec<String>, Vec<String>);

/// Un turno = una acción (§5.7), con la narración 3.0 de la escena.
pub fn resolve(run: &mut Run, input: &TurnInput) -> Result<TurnOutput, EngineError> {
    resolve_con(run, input, &|run, input, roll| {
        let escena = crate::game::scene::compose(run, &input.raw, Some(roll));
        (escena.beats, escena.warnings)
    })
}

/// Un turno = una acción (§5.7) con narración delegada. Sin I/O: solo
/// `&mut Run` y su `Rng`.
pub fn resolve_con(
    run: &mut Run,
    input: &TurnInput,
    narrar: Narrar<'_>,
) -> Result<TurnOutput, EngineError> {
    // 0. Cierre: la partida cerrada no se reabre.
    if run.closed {
        return Err(EngineError::PartidaCerrada);
    }

    // 1. Intención: validar lo declarado.
    if let Some(target) = &input.target {
        let known = run.world.places.iter().any(|p| p == target)
            || run
                .world
                .cast
                .iter()
                .any(|c| &c.id == target || &c.name == target);
        if !known {
            return Err(EngineError::ObjetivoDesconocido(target.clone()));
        }
    }
    if let Some(combo) = &input.declared_combo {
        if combo.trim().is_empty() || combo.len() > COMBO_MAX {
            return Err(EngineError::ComboNoValido(combo.clone()));
        }
    }

    // 2. Reglas: DC §5.2 y tirada con el Rng de la obra (roll-under).
    let deltas = Deltas::from_run(run);
    let dc = dice::dc(input.intent.class(), deltas);
    let mut rng = run.rng(&format!("turn:{}", input.intent.label()));
    let roll = dice::check_with(&mut rng, dc, Ventaja::Ninguna, false);

    // 3. Mundo: relojes y actores fuera de pantalla avanzan.
    let events_before = run.world.events.len();
    crate::game::world::advance(run);
    let events: Vec<String> = run
        .world
        .events
        .iter()
        .skip(events_before)
        .map(|e| e.text.clone())
        .collect();

    // 4. Canon: la acción queda como hecho (con duda si sale mal).
    let mut facts = Vec::new();
    let action = input.raw.trim();
    if !action.is_empty() {
        let fact = format!("turno {}: {}", run.turn, action);
        let doubt = roll.band.lost();
        if crate::game::canon::assert(run, &fact, 1, doubt).is_ok() {
            facts.push(fact);
        }
    }

    // 5. Narración: el narrador compone los beats con la tirada como precio.
    let (beats, mut notices) = narrar(run, input, roll);
    notices.extend(
        run.world
            .clocks
            .iter()
            .filter(|c| c.full())
            .map(|c| format!("reloj lleno: {}", c.key)),
    );

    // 1 turno = 1 acción.
    run.turn += 1;
    run.touch();

    let clocks = run
        .world
        .clocks
        .iter()
        .map(|c| ClockView {
            key: c.key.clone(),
            n: c.n,
            max: c.max,
        })
        .collect();

    Ok(TurnOutput {
        beats,
        events,
        roll: Some(roll),
        clocks,
        facts,
        notices,
    })
}
