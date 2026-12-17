use serde::Serialize;

use crate::game::model::Run;

#[derive(Debug, Serialize)]
pub struct Line {
    pub speaker: String,
    pub text: String,
    pub kind: String,
    pub portrait: u64,
}

#[derive(Debug, Serialize)]
pub struct Script {
    pub place: String,
    pub mood: String,
    pub lines: Vec<Line>,
}

pub fn script(run: &Run) -> Script {
    let lines = run
        .log
        .iter()
        .rev()
        .take(40)
        .rev()
        .map(|e| Line {
            speaker: if e.speaker.is_empty() {
                "Narrador".into()
            } else {
                e.speaker.clone()
            },
            text: e.text.clone(),
            kind: e.kind.clone(),
            portrait: run
                .world
                .cast
                .iter()
                .find(|c| c.name == e.speaker)
                .map(|c| c.portrait_seed())
                .unwrap_or(0),
        })
        .collect();

    Script {
        place: run.here.clone(),
        mood: run.mood.clone(),
        lines,
    }
}

pub fn choices(run: &Run) -> Vec<serde_json::Value> {
    crate::game::scene::suggestions(run)
        .into_iter()
        .map(|(t, r)| serde_json::json!({ "text": t, "risk": r }))
        .collect()
}
