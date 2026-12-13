use serde::{Deserialize, Serialize};

use crate::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Band {
    Fumble,
    Fail,
    Partial,
    Success,
    Critical,
}

impl Band {
    pub fn label(&self) -> &'static str {
        match self {
            Band::Fumble => "pifia",
            Band::Fail => "fallo",
            Band::Partial => "a medias",
            Band::Success => "éxito",
            Band::Critical => "crítico",
        }
    }

    pub fn won(&self) -> bool {
        matches!(self, Band::Success | Band::Critical)
    }

    pub fn lost(&self) -> bool {
        matches!(self, Band::Fail | Band::Fumble)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Roll {
    pub die: u8,
    pub target: u8,
    pub margin: i16,
    pub band: Band,
}

impl Roll {
    pub fn line(&self) -> String {
        format!("d100 {} contra {} → {}", self.die, self.target, self.band.label())
    }
}

pub fn check(rng: &mut Rng, target: u8) -> Roll {
    let die = rng.d100();
    let margin = die as i16 - target as i16;
    let band = if die == 100 || margin >= 30 {
        Band::Critical
    } else if die == 1 || margin <= -30 {
        Band::Fumble
    } else if margin >= 0 {
        Band::Success
    } else if margin >= -10 {
        Band::Partial
    } else {
        Band::Fail
    };
    Roll {
        die,
        target,
        margin,
        band,
    }
}

pub fn target_for(run: &crate::model::Run, risk: &str) -> u8 {
    let base: i16 = match risk {
        "safe" => 65,
        "bold" => 45,
        _ => 50,
    };
    let allies = run.onstage().len() as i16 * 3;
    let hurt = run.fails as i16 * 6;
    (base + allies - hurt).clamp(15, 92) as u8
}
