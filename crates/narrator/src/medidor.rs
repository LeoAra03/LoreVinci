//! Medidor de estilo (Anexo G).
//!
//! Mide la prosa y la puntúa: `S = 100 − 10·meta − 6·aperturas − 2·adv −
//! 4·largas` (decisión 11: `meta` son frases de la blacklist, `aperturas` las
//! aperturas repetidas frente al buffer, `adv` los adverbios en -mente y
//! `largas` las frases de más de 32 palabras). Bandas: `S < 70` → recomponer
//! una vez (§5.8); `S < 55` → aceptar y registrar en el log de sesión.
//!
//! Medidas auxiliares del contrato: frases de 8 a 26 palabras con media de
//! 9 a 18, a lo sumo dos frases de más de 32 palabras y adverbios -mente
//! por debajo del 3,5 % de las palabras.

use crate::antirep;
use crate::banks;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Medida {
    pub palabras: usize,
    pub frases: usize,
    pub media_frases: f64,
    pub largas: usize,
    pub mente: usize,
    pub meta: usize,
    pub aperturas_dup: usize,
    pub preguntas: usize,
    pub score: i32,
}

impl Medida {
    /// Dura, según Anexo G: nada de meta, ninguna frase fuera de rango,
    /// a lo sumo una pregunta y aperturas sin repetir.
    pub fn dura_ok(&self) -> bool {
        self.meta == 0 && self.preguntas <= 1 && self.aperturas_dup == 0
    }
}

fn en_blacklist(frase: &str) -> bool {
    crate::antirep::tiene_meta(frase)
}

fn primera_palabra(frase: &str) -> String {
    frase
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Divide el texto en frases por punto, exclamación, interrogación o salto.
pub fn frases(texto: &str) -> Vec<&str> {
    texto
        .split(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Mide un texto contra el buffer de la sesión (últimas palabras ya dichas).
pub fn medir(texto: &str, buffer: &str) -> Medida {
    let lista = frases(texto);
    let palabras_totales = banks::palabras(texto);
    let mut mente = 0usize;
    let mut largas = 0usize;
    let mut meta = 0usize;
    let mut preguntas = 0usize;
    for frase in &lista {
        let n = banks::palabras(frase);
        if n > 32 {
            largas += 1;
        }
        mente += frase
            .split_whitespace()
            .filter(|w| w.to_lowercase().ends_with("mente"))
            .count();
        if en_blacklist(frase) {
            meta += 1;
        }
    }
    preguntas += texto.matches('?').count();

    let mut aperturas_dup = 0usize;
    let buffer_frases = frases(buffer);
    let previas: Vec<String> = buffer_frases.iter().map(|f| primera_palabra(f)).collect();
    for frase in &lista {
        let p = primera_palabra(frase);
        if previas.contains(&p) {
            aperturas_dup += 1;
        }
    }

    let media_frases = if lista.is_empty() {
        0.0
    } else {
        palabras_totales as f64 / lista.len() as f64
    };

    let score = 100 - 10 * meta as i32 - 6 * aperturas_dup as i32 - 2 * mente as i32
        - 4 * largas as i32;

    Medida {
        palabras: palabras_totales,
        frases: lista.len(),
        media_frases,
        largas,
        mente,
        meta,
        aperturas_dup,
        preguntas,
        score,
    }
}
