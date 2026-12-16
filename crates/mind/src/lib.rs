use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Emotion { Calm, Wary, Want, Fear, Grief }

impl Emotion {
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

pub struct Mind {
    pub traits: Traits,
    pub beliefs: Vec<Belief>,   // puede creer cosas falsas
    pub emotion: Emotion,
    pub agenda: [Step; 3],
    pub onstage: bool,
    pub step: usize,
}

impl Mind {
    /// Percepción acotada: en escena, radio de la escena; fuera, solo ecos globales.
    pub fn perceive(&mut self, world: &World, scene: &Scene) {
        let reach = if self.onstage { scene.radius() } else { 1 };
        for ev in world.events_near(scene.place(), reach) {
            self.beliefs.push(Belief::from(ev, self.distrust(ev)));
        }
        self.emotion = self.emotion.shift(self.traits.toward(scene.last()));
    }

    /// El tic gana a la razón con probabilidad = impulso.
    pub fn decide(&mut self, rng: &mut Rng, scene: &Scene) -> Intent {
        if rng.chance(self.traits.impulse()) { return Intent::Tic(self.traits.tic.clone()); }
        if matches!(self.emotion, Emotion::Fear) && self.can_flee(scene) { return Intent::Withdraw; }
        self.act_on_agenda(rng)
    }

    /// Fuera de escena: la agenda no se congela. El mundo recibe el eco.
    pub fn tick_offscreen(&mut self, rng: &mut Rng) -> Option<Event> {
        self.step = (self.step + 1).min(2);
        self.agenda[self.step].fire(rng)
    }
}
