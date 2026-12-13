//! Port funcional de `js/engine/canon.js` sobre estructuras en memoria:
//! el canon manda sobre todo lo demás, y el mundo recuerda a los muertos.

#[derive(Debug, Clone)]
pub struct Fact {
    pub id: String,
    pub run_id: String,
    pub fact: String,
    pub weight: i32,
    pub at: u64,
}

pub fn add(facts: &mut Vec<Fact>, id: &str, run_id: &str, fact: &str, weight: i32, at: u64) {
    facts.push(Fact {
        id: id.to_string(),
        run_id: run_id.to_string(),
        fact: fact.trim().to_string(),
        weight,
        at,
    });
}

/// Orden del JS: peso descendente, luego antigüedad ascendente.
pub fn list(facts: &[Fact], run_id: &str, limit: usize) -> Vec<Fact> {
    let mut out: Vec<Fact> = facts.iter().filter(|f| f.run_id == run_id).cloned().collect();
    out.sort_by(|a, b| b.weight.cmp(&a.weight).then(a.at.cmp(&b.at)));
    out.truncate(limit);
    out
}

pub fn starts_with_ci(s: &str, prefix: &str) -> bool {
    match s.get(..prefix.len()) {
        Some(head) => head.eq_ignore_ascii_case(prefix),
        None => false,
    }
}

/// `/^muerte:/i`
pub fn dead(facts: &[Fact], run_id: &str) -> Vec<Fact> {
    list(facts, run_id, 200)
        .into_iter()
        .filter(|f| starts_with_ci(&f.fact, "muerte:"))
        .collect()
}

/// `/^deuda:/i`
pub fn debts(facts: &[Fact], run_id: &str) -> Vec<Fact> {
    list(facts, run_id, 200)
        .into_iter()
        .filter(|f| starts_with_ci(&f.fact, "deuda:"))
        .collect()
}

pub fn render(rows: &[Fact]) -> String {
    rows.iter().map(|f| format!("- {}", f.fact)).collect::<Vec<_>>().join("\n")
}
