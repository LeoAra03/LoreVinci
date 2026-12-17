use std::collections::HashMap;

use crate::game::text::{first_word, sentences, words};

#[derive(Debug, Default)]
pub struct Measure {
    pub words: usize,
    pub sentences: usize,
    pub adverbs: usize,
    pub passive: usize,
    pub meta: usize,
    pub max_open_repeat: usize,
    pub repeated_trigram: bool,
}

impl Measure {
    pub fn fails(&self) -> bool {
        self.meta > 0 || self.max_open_repeat > 2 || self.repeated_trigram
    }

    pub fn report(&self) -> String {
        format!(
            "{} palabras, {} frases, {} adverbios, {} meta",
            self.words, self.sentences, self.adverbs, self.meta
        )
    }
}

const META: [&str; 9] = [
    "en este turno",
    "como ia",
    "como modelo",
    "a continuación",
    "cabe destacar",
    "en resumen",
    "por supuesto",
    "sin duda",
    "dicho esto",
];

pub fn measure(text: &str) -> Measure {
    let mut m = Measure::default();
    m.words = words(text);
    let ss = sentences(text);
    m.sentences = ss.len();

    for w in text.split_whitespace() {
        let lw = w.to_lowercase();
        if lw.ends_with("mente") && lw.len() > 7 {
            m.adverbs += 1;
        }
        if matches!(lw.as_str(), "fue" | "fueron" | "era" | "eran" | "sido") {
            m.passive += 1;
        }
    }

    let low = text.to_lowercase();
    for p in META {
        if low.contains(p) {
            m.meta += 1;
        }
    }

    let mut opens: HashMap<String, usize> = HashMap::new();
    for s in &ss {
        *opens.entry(first_word(s)).or_insert(0) += 1;
    }
    m.max_open_repeat = opens.values().copied().max().unwrap_or(0);

    let ws: Vec<String> = text
        .split_whitespace()
        .map(|w| {
            w.to_lowercase()
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_string()
        })
        .collect();
    let mut tri: HashMap<String, usize> = HashMap::new();
    for w in ws.windows(3) {
        if w.iter().all(|x| x.len() > 2) {
            *tri.entry(w.join(" ")).or_insert(0) += 1;
        }
    }
    m.repeated_trigram = tri.values().any(|&n| n > 2);

    m
}
