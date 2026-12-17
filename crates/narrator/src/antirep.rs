//! Anti-repetición (Anexo H).
//!
//! Tramas de tres palabras (trigramas de palabras) contra el buffer de la
//! sesión: a lo sumo el 4 % reciclado. Las aperturas no se repiten en 12
//! turnos. La blacklist de meta (140 frases) vive en `banks`. Máximo una
//! recomposición por escena (§5.8, vía `rng.fork("regen")`).

use std::collections::HashSet;

use crate::banks;

/// Buffer de la sesión: las últimas `PRESUPUESTO` palabras narradas, que se
/// derivan del registro de la obra (el motor es el único dueño del estado).
pub const PRESUPUESTO: usize = 400;

/// Ventana de aperturas sin repetir (turnos).
pub const VENTANA_APERTURAS: usize = 12;

/// Techo de trigramas reciclados (4 %).
pub const TECHO_TRIGRAMAS: f64 = 0.04;

pub fn palabras_de(texto: &str) -> Vec<String> {
    texto
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Trigramas de palabras (ventanas de tres) en minúsculas.
pub fn trigramas(texto: &str) -> Vec<String> {
    let p = palabras_de(texto);
    p.windows(3).map(|w| w.join(" ")).collect()
}

/// Proporción de trigramas de `texto` que ya están en `buffer` (0..1).
pub fn reciclado(texto: &str, buffer: &str) -> f64 {
    let previos: HashSet<String> = trigramas(buffer).into_iter().collect();
    let nuevos = trigramas(texto);
    if nuevos.is_empty() {
        return 0.0;
    }
    let repetidos = nuevos.iter().filter(|t| previos.contains(*t)).count();
    repetidos as f64 / nuevos.len() as f64
}

/// Firma de apertura: las primeras tres palabras en minúscula.
pub fn firma_apertura(texto: &str) -> String {
    palabras_de(texto)
        .into_iter()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
}

/// ¿`texto` repite alguna de las últimas `VENTANA_APERTURAS` aperturas?
pub fn apertura_repetida(texto: &str, aperturas_previas: &[String]) -> bool {
    let firma = firma_apertura(texto);
    aperturas_previas
        .iter()
        .rev()
        .take(VENTANA_APERTURAS)
        .any(|a| a == &firma)
}

/// ¿La frase contiene algo de la blacklist de meta (Anexo H)? Compara con
/// las 140 frases normalizadas y con sus prefijos de tres palabras, para
/// cazar también el meta a medias («Como IA, …»).
pub fn tiene_meta(texto: &str) -> bool {
    let norm = palabras_de(texto).join(" ");
    banks::BLACKLIST_META.iter().any(|m| {
        let m_norm = palabras_de(m).join(" ");
        if norm.contains(&m_norm) {
            return true;
        }
        let prefijo = palabras_de(m)
            .into_iter()
            .take(3)
            .collect::<Vec<_>>()
            .join(" ");
        prefijo.split_whitespace().count() == 3 && norm.contains(&prefijo)
    })
}

/// Últimas `PRESUPUESTO` palabras del historial narrado (para el buffer).
pub fn buffer_sesion(historial: &str) -> String {
    let p = palabras_de(historial);
    let desde = p.len().saturating_sub(PRESUPUESTO);
    p.into_iter().skip(desde).collect::<Vec<_>>().join(" ")
}
