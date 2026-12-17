//! Capa 4: medidor de estilo y regeneración acotada (§5.8, Anexos G y H).
//!
//! La escena se compone, se mide y, si `S < 70`, se recompones UNA sola vez
//! con `rng.fork("regen")`; si la medida sigue bajo 55, se acepta y queda
//! constancia en el log de sesión. El texto externo (endpoint opcional)
//! pasaría por este mismo medidor; el estado lo calcula siempre el motor.

use lv_engine::game::model::Run;
use lv_engine::game::turn::{Roll, TurnInput};

use crate::escena::{self, Beat};
use crate::medidor::{self, Medida};

#[derive(Debug, Clone)]
pub struct Narracion {
    /// Beats con sus tipos (capa 1), para verificar las reglas del Anexo C.
    pub beats: Vec<Beat>,
    pub texto: String,
    pub avisos: Vec<String>,
    pub recomposiciones: u8,
    pub medida: Medida,
}

impl Narracion {
    pub fn textos(&self) -> Vec<String> {
        self.beats.iter().map(|b| b.texto.clone()).collect()
    }
}

/// Narra una acción ya resuelta por el motor (tirada incluida).
pub fn narrar(run: &mut Run, input: &TurnInput, roll: Roll) -> Narracion {
    let banda = roll.band.label().to_string();
    let historial: String = run
        .log
        .iter()
        .filter(|e| e.kind == "narracion")
        .map(|e| e.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let buffer = crate::antirep::buffer_sesion(&historial);

    let mut rng = run.rng(&format!("narrar:{}", roll.die));
    let mut beats: Vec<Beat> = escena::componer(run, &input.raw, &banda, &mut rng);
    let mut texto = juntar(&beats);
    let mut medida = medidor::medir(&texto, &buffer);

    let mut recomposiciones = 0u8;
    if medida.score < 70 {
        let mut rng_regen = rng.fork("regen");
        let candidata = escena::componer(run, &input.raw, &banda, &mut rng_regen);
        let texto_candidato = juntar(&candidata);
        let medida_candidata = medidor::medir(&texto_candidato, &buffer);
        if medida_candidata.score >= medida.score {
            beats = candidata;
            texto = texto_candidato;
            medida = medida_candidata;
        }
        recomposiciones = 1;
    }

    let mut avisos = Vec::new();
    if medida.score < 55 {
        avisos.push(format!("medida baja aceptada (S={})", medida.score));
        run.log_entry(
            "sistema",
            "Sistema",
            &format!("medida baja aceptada: S={}", medida.score),
            "aviso",
        );
    }

    // El motor es el único dueño del estado: la narración entra en el log
    // de sesión, que alimenta el buffer y las aperturas de las próximas.
    run.log_entry("narrador", "", &texto, "narracion");

    Narracion {
        beats,
        texto,
        avisos,
        recomposiciones,
        medida,
    }
}

fn juntar(beats: &[Beat]) -> String {
    beats
        .iter()
        .map(|b| b.texto.as_str())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Adaptador para `lv_engine::game::turn::resolve_con`: `(beats, avisos)`.
pub fn narrar_para(run: &mut Run, input: &TurnInput, roll: Roll) -> (Vec<String>, Vec<String>) {
    let n = narrar(run, input, roll);
    (n.textos(), n.avisos)
}
