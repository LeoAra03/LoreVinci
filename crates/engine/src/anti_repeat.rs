//! Port exacto de `js/antiRepeat.js` (versión v2: firma de apertura literal).

use crate::text::fold_normalize;
use std::collections::HashSet;

fn is_keep(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == 'ñ' || c == 'á' || c == 'é' || c == 'í' || c == 'ó' || c == 'ú'
}

pub fn tokens(text: &str) -> Vec<String> {
    fold_normalize(text)
        .chars()
        .map(|c| if is_keep(c) { c } else { ' ' })
        .collect::<String>()
        .split(' ')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn split_paragraphs(text: &str) -> Vec<String> {
    // /\n+/ : los saltos de línea consecutivos cierran párrafo.
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            while chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

/// La firma de apertura son las primeras palabras LITERALES del párrafo.
pub fn openings(text: &str) -> Vec<String> {
    split_paragraphs(text)
        .iter()
        .map(|p| {
            tokens(p)
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn trigrams(text: &str) -> HashSet<String> {
    let t = tokens(text);
    let mut out = HashSet::new();
    if t.len() >= 3 {
        for w in t.windows(3) {
            out.insert(format!("{} {} {}", w[0], w[1], w[2]));
        }
    }
    out
}

/// Equivalente a `(text.match(/[^.!?]*\?/g) || []).length`: es el número de '?'.
pub fn rhetorical(text: &str) -> usize {
    text.chars().filter(|c| *c == '?').count()
}

#[derive(Debug, Clone)]
pub struct Measure {
    pub score: i64,
    pub violations: Vec<String>,
    pub words: usize,
    pub dup_openings: usize,
    pub dup_tri: usize,
    pub questions: usize,
}

fn has_meta(text: &str) -> bool {
    let lower = fold_normalize(text);
    let find = |needle: &str| -> bool {
        let mut idx = 0usize;
        while let Some(p) = lower[idx..].find(needle) {
            let pos = idx + p;
            let boundary = pos == 0
                || !lower[..pos]
                    .chars()
                    .next_back()
                    .map(|c| c.is_ascii_alphanumeric() || c == '_')
                    .unwrap_or(false);
            if boundary {
                return true;
            }
            idx = pos + needle.len();
        }
        false
    };
    find("como ia") || find("como modelo") || lower.contains("quieres que continue") || lower.contains("continuo?")
}

pub fn measure(text: &str, prior: &[String]) -> Measure {
    let o = openings(text);
    let mut dup_openings = 0usize;
    for (i, x) in o.iter().enumerate() {
        if o.iter().take(i).any(|y| y == x) {
            dup_openings += 1;
        }
    }
    for x in &o {
        if prior.iter().any(|p| openings(p).contains(x)) {
            dup_openings += 1;
        }
    }

    let mine = trigrams(text);
    let prior_tri: Vec<HashSet<String>> = prior.iter().map(|p| trigrams(p)).collect();
    let dup_tri = mine
        .iter()
        .filter(|g| prior_tri.iter().any(|p| p.contains(*g)))
        .count();

    let questions = rhetorical(text);
    let words = tokens(text).len();

    let mut violations = Vec::new();
    if dup_openings > 1 {
        violations.push(format!("aperturas duplicadas: {}", dup_openings));
    }
    let tri_limit = (6.0f64).max(mine.len() as f64 * 0.18);
    if (dup_tri as f64) > tri_limit {
        violations.push(format!("trigramas reciclados: {}", dup_tri));
    }
    if questions > 2 {
        violations.push(format!("preguntas retóricas: {}", questions));
    }
    if words < 180 {
        violations.push(format!("corto: {}", words));
    }
    if words > 260 {
        violations.push(format!("largo: {}", words));
    }
    if has_meta(text) {
        violations.push("meta".to_string());
    }

    Measure {
        score: dup_openings as i64 + dup_tri as i64 + (questions as i64) * 2,
        violations,
        words,
        dup_openings,
        dup_tri,
        questions,
    }
}

pub fn needs_regen(m: &Measure) -> bool {
    !m.violations.is_empty()
}
