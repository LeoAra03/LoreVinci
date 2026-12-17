use crate::game::model::{Fact, Run};

pub fn assert(run: &mut Run, text: &str, weight: u8, doubt: bool) -> Result<u64, String> {
    if let Some(old) = contradicts(run, text) {
        return Err(old);
    }
    let id = run.next_fact_id();
    run.facts.push(Fact {
        id,
        text: text.to_string(),
        weight,
        doubt,
        at: crate::game::now(),
    });
    // Cap del contrato: 300 hechos (como en `extract`).
    if run.facts.len() >= 300 {
        run.facts.remove(0);
    }
    Ok(id)
}

pub fn contradicts(run: &Run, text: &str) -> Option<String> {
    let low = text.to_lowercase();
    let neg = low.contains(" no ") || low.contains("nunca") || low.contains("ya no");
    for f in run.facts.iter().filter(|f| f.weight >= 2) {
        let ft = f.text.to_lowercase();
        let neg_f = ft.contains(" no ") || ft.contains("nunca") || ft.contains("ya no");
        if neg != neg_f {
            let key = ft.split_whitespace().filter(|w| w.len() > 4).count();
            let hits = ft
                .split_whitespace()
                .filter(|w| w.len() > 4 && low.contains(w))
                .count();
            if key > 0 && hits * 3 >= key * 2 {
                return Some(f.text.clone());
            }
        }
    }
    None
}

pub fn law(run: &Run) -> Vec<&Fact> {
    run.facts.iter().filter(|f| f.weight >= 3).collect()
}

pub fn extract(run: &mut Run, text: &str) {
    for s in crate::game::text::sentences(text) {
        let low = s.to_lowercase();
        let weight = if low.contains("muere") || low.contains("muerte") || low.contains("nunca") {
            3
        } else if low.contains("deuda") || low.contains("debe") || low.contains("promete") {
            2
        } else if low.contains("secreto") || low.contains("nombre") || low.contains("puerta") {
            1
        } else {
            0
        };
        if weight > 0 && s.len() > 24 {
            let _ = assert(run, s.trim(), weight, false);
        }
    }
    if run.facts.len() >= 300 {
        run.facts.remove(0);
    }
}
