//! Port exacto de `js/engine/death.js` (epitaph, versión v2).
//! Epílogo obligatorio: 110–130 palabras, en pasado, sin excepciones.

use crate::text::slice16;

fn trim5(fact: &str) -> String {
    let cleaned = fact.trim().trim_end_matches('.');
    let words: Vec<&str> = cleaned.split_whitespace().take(5).collect();
    words.join(" ")
}

pub fn epitaph(name: Option<&str>, turn: u64, facts: &[String]) -> String {
    let name = match name {
        Some(n) if !n.trim().is_empty() => n.trim(),
        _ => "el que llegó sin nombre",
    };
    let rem: Vec<String> = facts
        .iter()
        .take(2)
        .map(|f| trim5(f))
        .filter(|s| !s.is_empty())
        .collect();
    let tail = if rem.len() >= 2 {
        format!(
            "Quedaron dos anotaciones: {}; {}.",
            rem[0].to_lowercase(),
            rem[1].to_lowercase()
        )
    } else if rem.len() == 1 {
        format!("Quedó una anotación: {}.", rem[0].to_lowercase())
    } else {
        "El mundo no anotó nada más.".to_string()
    };
    format!(
        "Así terminó la parte de la historia que le tocó a {name}. Aguantó {turn} turnos —cada uno escrito con la mano del jugador— y no todos fueron amables. \
Hubo un momento, al final, en que la suerte ya no se pidió: se comprobó, y falló tres veces seguidas. \
Nadie tuvo que estar allí para verlo: el mundo lo contó solo. \
Lo que dejó no fue un inventario: fue una lista de nombres, de promesas hechas a la luz y de cosas que no se devolvieron. \
Las paredes del mundo guardaron su nombre tachado pero legible, y el reloj que le quedaba siguió corriendo sin él. \
{tail}",
        name = name,
        turn = turn,
        tail = tail
    )
    .trim()
    .to_string()
}

/// Reexport útil para tests de longitud.
pub fn word_count(s: &str) -> usize {
    slice16(s, 0, None).split_whitespace().count()
}
