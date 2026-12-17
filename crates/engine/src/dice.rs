//! Port exacto de `js/engine/dice.js` (versión v2: la letalidad BAJA el objetivo).

use crate::rng::d100;

pub const BANDS: [(&str, u32); 5] = [
    ("pifia", 10),
    ("fallo", 40),
    ("éxito parcial", 70),
    ("éxito", 90),
    ("crítico", 100),
];

pub struct Bands;
impl Bands {
    pub fn label(roll: u32) -> &'static str {
        BANDS.iter().find(|(_, max)| roll <= *max).map(|(l, _)| *l).unwrap_or("crítico")
    }
}

/// Letalidad alta = mundo más letal = objetivo MÁS duro (menor).
pub fn difficulty_for(lethality: i32) -> i32 {
    (55 - (lethality - 3) * 7).clamp(5, 95)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Roll {
    pub roll: u32,
    pub target: i32,
    pub band: &'static str,
    pub ok: bool,
    pub crit: bool,
    pub fumble: bool,
}

pub fn roll(lethality: i32, seed: &str) -> Roll {
    let r = d100(seed);
    let target = difficulty_for(lethality);
    let band = Bands::label(r);
    let crit = band == "crítico";
    let fumble = band == "pifia";
    let ok = (r as i32) <= target || crit;
    Roll { roll: r, target, band, ok, crit, fumble }
}

#[derive(Debug, Clone, Default)]
pub struct RunStats {
    pub lethality: i32,
    pub fails: i32,
    pub streak: i32,
    pub deaths: i32,
}

/// Adaptación de dificultad: 5 éxitos seguidos suben letalidad;
/// 3 fallos seguidos matan; 2 muertes la bajan.
pub fn adapt(run: &mut RunStats, ok: bool) {
    if ok {
        run.streak += 1;
    } else {
        run.streak = 0;
    }
    if run.streak >= 5 {
        run.lethality = (run.lethality + 1).min(6);
        run.streak = 0;
    }
    if ok {
        run.fails = 0;
    } else {
        run.fails += 1;
    }
    if run.fails >= 3 {
        run.deaths += 1;
        run.fails = 0;
    }
    if run.deaths >= 2 {
        run.lethality = (run.lethality - 1).max(1);
        run.deaths = 0;
    }
}

pub fn render(r: &Roll) -> String {
    format!("d100 → {} · objetivo {} · {}", r.roll, r.target, r.band)
}
