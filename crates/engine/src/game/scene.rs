use crate::game::dice::Band;
use crate::game::model::Run;
use crate::game::rng::Rng;

pub struct Turn {
    pub beats: Vec<String>,
    pub prose: String,
    pub moves: Vec<crate::game::mind::Move>,
    pub hook: String,
    pub warnings: Vec<String>,
    pub roll: Option<crate::game::dice::Roll>,
    pub mood: String,
}

const SENSES: [&str; 8] = [
    "huele a azúcar quemada y a lona mojada",
    "las bombillas de la marquesina zumban con retraso",
    "el suelo de ajedrez se estira hasta donde alcanza la vista",
    "hay confeti pegado al techo, de una fiesta que nadie recuerda",
    "una trompeta ensaya tres notas y se rinde",
    "el aire está frío por arriba y tibio por los tobillos",
    "alguien ha dibujado una flecha en el polvo, apuntando abajo",
    "las cuerdas del trapecio gotean",
];

const HOOKS: [&str; 7] = [
    "Al fondo, una cortina se mueve sin viento.",
    "El Presentador aplaude una sola vez y el sonido tarda de más.",
    "Alguien te llama por un nombre que no es el tuyo.",
    "La taquilla marca una cifra nueva en el contador.",
    "Se apaga un foco y el hueco queda más oscuro que el resto.",
    "Una niña te ofrece un globo y no lo suelta.",
    "El reloj de la carpa da una hora que no existe.",
];

pub fn compose(run: &mut Run, action: &str, roll: Option<crate::game::dice::Roll>) -> Turn {
    let mut rng = run.rng("scene");
    let mut beats: Vec<String> = Vec::new();

    let place = run.here.clone();
    beats.push(format!("Estás en {}.", place));
    beats.push(format!("Aquí {}", rng.pick(&SENSES)));

    if !action.trim().is_empty() {
        let act = action.trim().trim_end_matches(['.', '!', '?']);
        beats.push(format!("{} {}.", run.player.clone(), crate::game::text::lower_first(act)));
    }

    let mut warnings = Vec::new();
    if let Some(r) = &roll {
        let consequence = match r.band {
            Band::Critical => {
                run.streak = run.streak.saturating_add(1);
                "Sale mejor de lo que esperabas y alguien toma nota."
            }
            Band::Success => "Sale. No es limpio, pero sale.",
            Band::Partial => {
                run.fails = run.fails.saturating_add(1);
                "Sale a medias: consigues algo y pagas otra cosa."
            }
            Band::Fail => {
                run.fails = run.fails.saturating_add(1);
                "No sale. El circo se queda con la diferencia."
            }
            Band::Fumble => {
                run.fails = run.fails.saturating_add(2);
                "Se rompe algo, y no es del decorado."
            }
        };
        beats.push(format!("({}) {}", r.line(), consequence));
    }

    let mut moves = Vec::new();
    let ids: Vec<String> = run
        .onstage()
        .iter()
        .filter(|c| !c.ghost)
        .take(3)
        .map(|c| c.id.clone())
        .collect();

    for id in &ids {
        let snapshot = match run.world.mind(id) {
            Some(c) => c.clone(),
            None => continue,
        };
        let m = crate::game::mind::deliberate(run, &snapshot, &mut rng);
        if let Some(c) = run.world.mind_mut(id) {
            c.last_line = m.line.clone();
            c.remember(&format!("turno {}: {}", run.turn, crate::game::text::trim_words(&m.line, 12)));
            c.emotion = c.emotion.shift(if m.intent == "confrontar" { -1 } else { 1 });
            if m.intent == "confrontar" {
                c.tension = (c.tension + 8).min(100);
            } else if m.intent == "ofrecer" {
                c.trust = (c.trust + 5).min(100);
            }
            c.clamp_mood();
        }
        beats.push(m.line.clone());
        moves.push(m);
    }

    if let Some(c) = run.world.clocks.iter().find(|c| c.full()) {
        beats.push(format!(
            "El reloj de «{}» ya no cabe en su casilla.",
            c.key
        ));
        warnings.push(format!("reloj lleno: {}", c.key));
    }

    if run.turn % 4 == 0 {
        let host = run
            .world
            .cast
            .iter()
            .find(|c| c.role.contains("presentador"))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "El Presentador".into());
        beats.push(format!(
            "{} asoma la cabeza por el telón: «¡Todo va bien! ¡Todo va estupendamente!».",
            host
        ));
    }

    let hook = rng.pick(&HOOKS).to_string();
    beats.push(hook.clone());

    let prose = crate::game::prose::polish(&beats, &mut rng);
    warnings.extend(crate::game::continuity::check(run, &prose));

    let mood = run
        .world
        .cast
        .iter()
        .filter(|c| c.alive)
        .map(|c| c.emotion)
        .max_by_key(|e| *e as u8)
        .unwrap_or_default();

    Turn {
        beats,
        prose,
        moves,
        hook,
        warnings,
        roll,
        mood: mood.label().to_string(),
    }
}

pub fn suggestions(run: &Run) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(c) = run.onstage().first() {
        out.push((
            format!("Preguntarle a {} por {}", c.name, c.traits.want),
            "safe".into(),
        ));
    }
    out.push(("Cruzar la pista sin mirar atrás".into(), "bold".into()));
    if let Some(f) = run.facts.iter().rev().find(|f| f.weight >= 2) {
        out.push((
            format!("Sacar a la luz lo de «{}»", crate::game::text::trim_words(&f.text, 8)),
            "bold".into(),
        ));
    } else {
        out.push(("Tocar la campana que nadie toca".into(), "safe".into()));
    }
    out.truncate(3);
    out
}
