//! Port exacto de `js/net/adapters/template.js` (templateTurn).
//! El orden de llamadas al RNG debe ser idéntico al JS para mantener la
//! paridad bit a bit con las fixtures.

use crate::rng::Rng;
use crate::text::slice16;

const SENSES: [&str; 5] = [
    "huele a sal y a cuerda mojada",
    "el aire pesa como antes de una tormenta",
    "el suelo cruje con cada paso",
    "una lámpara parpadea y no termina de apagarse",
    "hay polvo suspendido en la luz",
];
const HOOKS: [&str; 5] = [
    "Algo se mueve detrás de la puerta y no es el viento.",
    "Una voz te llama por un nombre que aún no has dicho.",
    "La marea sube más rápido de lo que debería.",
    "Alguien deja una moneda en el umbral, del lado de dentro.",
    "El reloj se detiene, y luego sigue.",
];
const ACTIONS: [&str; 5] = [
    "avanzas sin apartar la vista",
    "esperas con la mano en el pomo",
    "retrocedes medio paso",
    "hablas bajo, para no despertar nada",
    "tocas la madera y está tibia",
];
const PLACES: [&str; 4] = ["pasillo", "patio", "archivo", "muelle"];
const CAST: [&str; 3] = ["Iria", "El cobrador", "Una sombra del gremio"];

pub struct RollView {
    pub ok: bool,
    pub roll: u32,
    pub target: i32,
}

/// `templateTurn(run, text, roll)` — idéntico al JS, beat a beat.
pub fn template_turn(run_id: &str, turn: u64, text: Option<&str>, roll: Option<&RollView>) -> String {
    let mut rng = Rng::from_seed(&format!("{}:{}:tpl", run_id, turn));
    let mut beats: Vec<String> = Vec::new();
    let n = 6 + (rng.next() * 5.0).floor() as usize;

    beats.push(format!(
        "El {} no cambia porque tú lo mires.",
        rng.pick(&PLACES)
    ));

    // dos tiradas: la inicial del primero + el resto del segundo (como el JS)
    let s1 = *rng.pick(&SENSES);
    let s2 = *rng.pick(&SENSES);
    let first = s1.chars().next().unwrap().to_ascii_uppercase();
    beats.push(format!("{}{}.", first, slice16(s2, 1, None)));

    if let Some(r) = roll {
        beats.push(if r.ok {
            format!(
                "La tirada aguanta: {} contra {}. El gesto sale limpio y algo cede.",
                r.roll, r.target
            )
        } else {
            format!(
                "La tirada falla: {} contra {}. El gesto sale torcido y algo se rompe.",
                r.roll, r.target
            )
        });
    }

    if let Some(t) = text {
        beats.push(format!(
            "Haces lo que has dicho — {} — y el mundo responde con lentitud.",
            slice16(t, 0, Some(80))
        ));
    }

    while beats.len() < n {
        let who = *rng.pick(&CAST);
        let act = *rng.pick(&ACTIONS);
        beats.push(format!("{} {}, sin prisa.", who, act));
    }

    let hook = *rng.pick(&HOOKS);
    format!("{}\n\n{}", beats.join("\n\n"), hook)
}
