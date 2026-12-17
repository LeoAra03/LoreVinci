use serde::{Deserialize, Serialize};

use crate::game::rng::Rng;

pub type Id = String;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Write,
    Play,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Emotion {
    #[default]
    Calm,
    Wary,
    Want,
    Fear,
    Grief,
}

impl Emotion {
    pub fn label(&self) -> &'static str {
        match self {
            Emotion::Calm => "calma",
            Emotion::Wary => "recelo",
            Emotion::Want => "deseo",
            Emotion::Fear => "miedo",
            Emotion::Grief => "duelo",
        }
    }

    pub fn shift(self, toward: i8) -> Self {
        match (self, toward.signum()) {
            (Emotion::Calm, 1) => Emotion::Want,
            (Emotion::Calm, -1) => Emotion::Wary,
            (Emotion::Wary, -1) => Emotion::Fear,
            (Emotion::Want, -1) => Emotion::Wary,
            (Emotion::Fear, 1) => Emotion::Wary,
            (Emotion::Grief, 1) => Emotion::Wary,
            (e, _) => e,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Intent {
    Agenda(usize),
    Confront,
    Probe,
    Offer,
    Withdraw,
    Tic(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Traits {
    pub register: String,
    pub tic: String,
    pub want: String,
    pub fear: String,
    pub secret: String,
    pub impulse: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Belief {
    pub text: String,
    pub doubt: bool,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Step {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Character {
    pub id: Id,
    pub name: String,
    pub role: String,
    pub traits: Traits,
    pub beliefs: Vec<Belief>,
    pub emotion: Emotion,
    pub agenda: Vec<Step>,
    pub step: usize,
    pub onstage: bool,
    pub alive: bool,
    pub ghost: bool,
    pub pitch: f32,
    pub rate: f32,
    pub portrait: u64,
    pub trust: i32,
    pub tension: i32,
    pub memories: Vec<String>,
    pub last_line: String,
}

impl Character {
    pub fn clamp_mood(&mut self) {
        self.trust = self.trust.clamp(-100, 100);
        self.tension = self.tension.clamp(0, 100);
    }

    pub fn remember(&mut self, text: &str) {
        if self.memories.len() >= 24 {
            self.memories.remove(0);
        }
        self.memories.push(text.to_string());
    }

    pub fn portrait_seed(&self) -> u64 {
        if self.portrait == 0 {
            crate::game::rng::hash(&self.id) as u64
        } else {
            self.portrait
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Event {
    pub at: i64,
    pub place: Id,
    pub text: String,
    pub impact: u8,
    pub source: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Clock {
    pub key: String,
    pub n: u8,
    pub max: u8,
}

impl Clock {
    pub fn tick(&mut self, by: u8) {
        self.n = self.n.saturating_add(by).min(self.max.max(1));
    }

    pub fn full(&self) -> bool {
        self.n >= self.max.max(1)
    }

    pub fn ratio(&self) -> f32 {
        self.n as f32 / self.max.max(1) as f32
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct World {
    pub id: Id,
    pub title: String,
    pub premise: String,
    pub genre: String,
    pub palette: Vec<String>,
    pub laws: Vec<String>,
    pub places: Vec<Id>,
    pub clocks: Vec<Clock>,
    pub cast: Vec<Character>,
    pub events: Vec<Event>,
}

impl World {
    pub fn here_default(&self) -> Id {
        self.places.first().cloned().unwrap_or_else(|| "la carpa".into())
    }

    pub fn clock(&mut self, key: &str) -> &mut Clock {
        if let Some(i) = self.clocks.iter().position(|c| c.key == key) {
            return &mut self.clocks[i];
        }
        self.clocks.push(Clock {
            key: key.to_string(),
            n: 0,
            max: 4,
        });
        let i = self.clocks.len() - 1;
        &mut self.clocks[i]
    }

    pub fn events_near(&self, place: &str, reach: u8) -> Vec<&Event> {
        self.events
            .iter()
            .rev()
            .filter(|e| e.place == place && e.impact <= reach.max(1))
            .take(6)
            .collect()
    }

    pub fn offscreen(&self) -> Vec<Id> {
        self.cast
            .iter()
            .filter(|c| c.alive && !c.onstage)
            .map(|c| c.id.clone())
            .collect()
    }

    pub fn mind_mut(&mut self, id: &str) -> Option<&mut Character> {
        self.cast.iter_mut().find(|c| c.id == id)
    }

    pub fn mind(&self, id: &str) -> Option<&Character> {
        self.cast.iter().find(|c| c.id == id)
    }

    pub fn push_event(&mut self, place: &str, text: &str, impact: u8, source: &str) {
        self.events.push(Event {
            at: crate::game::now(),
            place: place.to_string(),
            text: text.to_string(),
            impact,
            source: source.to_string(),
        });
        if self.events.len() >= 200 {
            self.events.remove(0);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Fact {
    pub id: u64,
    pub text: String,
    pub weight: u8,
    pub doubt: bool,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Entry {
    pub at: i64,
    pub role: String,
    pub speaker: String,
    pub text: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Beat {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Chapter {
    pub id: Id,
    pub title: String,
    pub goal: String,
    pub paragraphs: Vec<String>,
    pub status: String,
    pub target: u32,
}

impl Chapter {
    pub fn words(&self) -> usize {
        self.paragraphs.iter().map(|p| crate::game::text::words(p)).sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Run {
    pub id: Id,
    pub title: String,
    pub player: String,
    pub mode: Mode,
    pub world: World,
    pub here: Id,
    pub turn: u64,
    pub fails: u8,
    pub streak: u8,
    pub closed: bool,
    pub seed: u32,
    pub created: i64,
    pub updated: i64,
    pub facts: Vec<Fact>,
    pub log: Vec<Entry>,
    pub l1: Vec<String>,
    pub l2: Vec<String>,
    pub l3: Vec<String>,
    pub outline: Vec<Beat>,
    pub chapters: Vec<Chapter>,
    pub warnings: Vec<String>,
    pub host_line: String,
    pub mood: String,
}

impl Run {
    pub fn new(title: &str, world: World, player: &str, mode: Mode) -> Self {
        let seed = crate::game::rng::hash(&format!("{title}:{player}:{}", world.id));
        Self {
            id: crate::game::rng::token(seed),
            title: title.to_string(),
            player: if player.trim().is_empty() {
                "Tú".into()
            } else {
                player.to_string()
            },
            mode,
            here: world.here_default(),
            world,
            seed,
            created: crate::game::now(),
            updated: crate::game::now(),
            ..Default::default()
        }
    }

    pub fn rng(&self, salt: &str) -> Rng {
        Rng::from_str(&format!("{}:{}:{}", self.id, self.turn, salt))
    }

    pub fn onstage(&self) -> Vec<&Character> {
        self.world
            .cast
            .iter()
            .filter(|c| c.alive && c.onstage)
            .collect()
    }

    pub fn living(&self) -> usize {
        self.world.cast.iter().filter(|c| c.alive).count()
    }

    pub fn next_fact_id(&self) -> u64 {
        self.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1
    }

    pub fn log_entry(&mut self, role: &str, speaker: &str, text: &str, kind: &str) {
        self.log.push(Entry {
            at: crate::game::now(),
            role: role.to_string(),
            speaker: speaker.to_string(),
            text: text.to_string(),
            kind: kind.to_string(),
        });
        if self.log.len() >= 400 {
            self.log.remove(0);
        }
    }

    pub fn touch(&mut self) {
        self.updated = crate::game::now();
    }
}
