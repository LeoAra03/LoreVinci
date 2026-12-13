use serde::{Deserialize, Serialize};

pub type WorkId = String;
pub type RunId = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact { pub id: i64, pub text: String, pub weight: u8, pub doubt: bool, pub at: i64 }

#[derive(Debug, thiserror::Error)]
pub enum Conflict {
    #[error("contradice: {0}")] Contradicted(String),
    #[error("ley dura violada")] Law,
}

impl Canon {
    /// peso 3 = ley/muerte (irrevocable), 2 = deuda, 1 = color.
    /// `doubt` = dicho por un NPC que miente; entra pero marcado.
    pub fn assert(&mut self, text: &str, weight: u8, doubt: bool) -> Result<i64, Conflict> {
        if weight == 3 && self.law_violated(text) { return Err(Conflict::Law); }
        if let Some(old) = self.contradicts(text) { return Err(Conflict::Contradicted(old)); }
        self.insert(text, weight, doubt)
    }

    /// Corregir canon no es sobrescribir: es un hecho `corrige:` de peso mayor.
    pub fn correct(&mut self, target: i64, text: &str) -> Result<i64, Conflict> {
        let w = self.get(target)?.weight.saturating_add(1).min(3);
        self.insert(&format!("corrige:{target}: {text}"), w, false)
    }
}
