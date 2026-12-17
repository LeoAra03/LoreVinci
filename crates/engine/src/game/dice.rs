//! Motor de dados §5.2 — sustituye a las bandas 3.0.
//!
//! d100 roll-under contra un DC (umbral de éxito: dado ≤ DC). El margen
//! `m = DC − dado` decide la banda:
//!
//! - `m ≥ 25` o `dado ≤ 5` → crítico (efecto + testigo + título)
//! - `m ≥ 0` → éxito
//! - `m ≥ −12` → parcial (objetivo con coste)
//! - `m ≥ −24` → fallo
//! - `m ≤ −25` o `dado ≥ 96` → pifia (evento compuesto; nunca «fallaste»)
//!
//! Ventaja = el menor de dos dados; desventaja, el mayor. El DC se calcula
//! como `clamp(base(clase) + Δtier + estado + entorno + fatiga + sobreconfianza
//! − apoyo, 5, 95)` con las seis bases del contrato (20/35/50/65/80/92).
//! Todo va al ledger; quien llama es `turn::resolve` (§5.7).

use serde::{Deserialize, Serialize};

use crate::game::model::Run;
use crate::game::rng::Rng;

/// Las seis bases de clase del contrato, en umbral de éxito (dado ≤ DC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    /// Base 20: lo que casi nunca sale a la primera.
    Epica,
    /// Base 35: pericia exigente (combate, gestión bajo presión).
    Experta,
    /// Base 50: trabajo diestro.
    Dura,
    /// Base 65: lo común con margen.
    Media,
    /// Base 80: lo que suele salir.
    Comun,
    /// Base 92: lo trivial.
    Sencilla,
}

impl Class {
    pub fn base(&self) -> i16 {
        match self {
            Class::Epica => 20,
            Class::Experta => 35,
            Class::Dura => 50,
            Class::Media => 65,
            Class::Comun => 80,
            Class::Sencilla => 92,
        }
    }
}

/// Los seis ajustes del contrato §5.2, cada uno con el signo de su impacto
/// sobre el umbral de éxito (ver `from_run` para la lectura desde una obra).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Deltas {
    /// Δtier: el desafío puntual que sube o baja el umbral.
    pub tier: i16,
    /// Estado: cómo estás tú (positivo = mejor).
    pub state: i16,
    /// Entorno: el lugar y el momento (positivo = favorable).
    pub env: i16,
    /// Fatiga: negativa cuando acumulas fallos.
    pub fatigue: i16,
    /// Sobreconfianza: negativa cuando la racha te ciega.
    pub overconfidence: i16,
    /// Apoyo: se RESTA en la fórmula; se pasa negativo cuando los aliados
    /// ayudan, de modo que el apoyo sube el umbral.
    pub support: i16,
}

impl Deltas {
    /// Lectura del estado de la obra. Fórmula de trabajo (decisión 10 del
    /// ARCHITECTURE, revisable con el Anexo Q): fatiga −6 por fallo,
    /// sobreconfianza −3 por éxito seguido, apoyo −3 por aliado en escena
    /// (entra restado, así que ayuda), entorno `3 − presión/10`, estado +4
    /// sin fallos acumulados.
    pub fn from_run(run: &Run) -> Deltas {
        let allies = run.onstage().len() as i16;
        let pressure = crate::game::world::pressure(run) as i16;
        Deltas {
            tier: 0,
            state: if run.fails == 0 { 4 } else { 0 },
            env: 3 - pressure / 10,
            fatigue: -6 * i16::from(run.fails),
            overconfidence: -3 * i16::from(run.streak),
            support: -3 * allies,
        }
    }
}

/// `DC = clamp(base + Δtier + estado + entorno + fatiga + sobreconfianza
/// − apoyo, 5, 95)`.
pub fn dc(class: Class, d: Deltas) -> u8 {
    let value = class.base() + d.tier + d.state + d.env + d.fatigue + d.overconfidence - d.support;
    value.clamp(5, 95) as u8
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Band {
    Fumble,
    Fail,
    Partial,
    Success,
    Critical,
}

impl Band {
    pub fn label(&self) -> &'static str {
        match self {
            Band::Fumble => "pifia",
            Band::Fail => "fallo",
            Band::Partial => "parcial",
            Band::Success => "éxito",
            Band::Critical => "crítico",
        }
    }

    pub fn won(&self) -> bool {
        matches!(self, Band::Success | Band::Critical)
    }

    pub fn lost(&self) -> bool {
        matches!(self, Band::Fail | Band::Fumble)
    }
}

/// Ventaja: el menor de dos dados; desventaja: el mayor (§5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ventaja {
    Ninguna,
    Ventaja,
    Desventaja,
}

/// La tirada del Anexo D: DC, dado, margen, banda y si vino oculta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roll {
    pub dc: u8,
    pub die: u8,
    pub margin: i16,
    pub band: Band,
    pub hidden: bool,
}

impl Roll {
    pub fn line(&self) -> String {
        format!(
            "d100 {} contra {} → {}",
            self.die,
            self.dc,
            self.band.label()
        )
    }
}

fn band_for(dc: u8, die: u8) -> Band {
    let m = i16::from(dc) - i16::from(die);
    if m >= 25 || die <= 5 {
        Band::Critical
    } else if m <= -25 || die >= 96 {
        Band::Fumble
    } else if m >= 0 {
        Band::Success
    } else if m >= -12 {
        Band::Partial
    } else {
        Band::Fail
    }
}

/// Tirada simple (sin ventaja, a la vista).
pub fn check(rng: &mut Rng, dc: u8) -> Roll {
    check_with(rng, dc, Ventaja::Ninguna, false)
}

/// Tirada con ventaja/desventaja y ocultación. Un solo `Rng` inyectado:
/// ninguna tirada inventa su azar.
pub fn check_with(rng: &mut Rng, dc: u8, ventaja: Ventaja, hidden: bool) -> Roll {
    let first = rng.d100();
    let die = match ventaja {
        Ventaja::Ninguna => first,
        Ventaja::Ventaja => first.min(rng.d100()),
        Ventaja::Desventaja => first.max(rng.d100()),
    };
    Roll {
        dc,
        die,
        margin: i16::from(dc) - i16::from(die),
        band: band_for(dc, die),
        hidden,
    }
}

/// Dificultad por riesgo declarado (interfaz del CLI 3.0): `safe` → Común,
/// `bold` → Experta, resto → Media, con los ajustes del estado de la obra.
pub fn target_for(run: &Run, risk: &str) -> u8 {
    let class = match risk {
        "safe" => Class::Comun,
        "bold" => Class::Experta,
        _ => Class::Media,
    };
    dc(class, Deltas::from_run(run))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bandas_por_margen() {
        assert_eq!(band_for(80, 50), Band::Critical); // margen 30
        assert_eq!(band_for(80, 56), Band::Success); // margen 24
        assert_eq!(band_for(80, 76), Band::Success); // margen 4
        assert_eq!(band_for(80, 85), Band::Partial); // margen −5
        assert_eq!(band_for(80, 93), Band::Fail); // margen −13
        assert_eq!(band_for(80, 100), Band::Fumble); // dado ≥ 96
        assert_eq!(band_for(50, 3), Band::Critical); // dado ≤ 5
    }

    #[test]
    fn limites_de_margen() {
        assert_eq!(band_for(80, 55), Band::Critical); // m = 25 exacto
        assert_eq!(band_for(80, 92), Band::Partial); // m = −12 exacto
        assert_eq!(band_for(30, 55), Band::Fumble); // m = −25 exacto
        assert_eq!(band_for(95, 96), Band::Fumble); // dado ≥ 96
    }

    #[test]
    fn dc_con_los_seis_terminos() {
        let d = Deltas {
            tier: 10,
            state: 5,
            env: -20,
            fatigue: -30,
            overconfidence: -5,
            support: -10,
        };
        // 20 + 10 + 5 − 20 − 30 − 5 + 10 = −10 → clamp 5
        assert_eq!(dc(Class::Epica, d), 5);
        let d2 = Deltas {
            tier: 100,
            state: 100,
            env: 100,
            fatigue: 100,
            overconfidence: 100,
            support: -100,
        };
        // desborda hacia arriba → clamp 95
        assert_eq!(dc(Class::Sencilla, d2), 95);
    }

    #[test]
    fn ventaja_toma_el_dado_menor() {
        let mut a = Rng::from_str("ventaja");
        let r = check_with(&mut a, 50, Ventaja::Ventaja, false);
        let mut b = Rng::from_str("ventaja");
        let first = b.d100();
        let second = b.d100();
        assert_eq!(r.die, first.min(second));
        assert_eq!(r.margin, 50 - i16::from(r.die));
    }
}
