use crate::game::rng::Rng;
use crate::game::text;

const OPENERS: [&str; 6] = [
    "La carpa",
    "El suelo",
    "Alguien",
    "Un hilo de luz",
    "Las cuerdas",
    "Detrás de ti",
];

pub fn polish(beats: &[String], rng: &mut Rng) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut last_open = String::new();

    for b in beats {
        let mut s = b.trim().to_string();
        if s.is_empty() {
            continue;
        }
        let open = text::first_word(&s);
        if open == last_open && rng.chance(0.7) {
            s = format!("{} {}", rng.pick(&OPENERS), text::lower_first(&s));
        }
        last_open = text::first_word(&s);
        if !s.ends_with(['.', '!', '?', '…', '»', '"']) {
            s.push('.');
        }
        out.push(text::capitalize(&s));
    }
    out.join("\n\n")
}

pub fn tighten(s: &str) -> String {
    let mut out = Vec::new();
    for sentence in text::sentences(s) {
        let mut w: Vec<&str> = sentence.split_whitespace().collect();
        w.retain(|x| {
            let l = x.to_lowercase();
            !matches!(
                l.trim_matches(|c: char| !c.is_alphanumeric()),
                "realmente" | "bastante" | "ciertamente" | "simplemente" | "básicamente" | "muy"
            )
        });
        if !w.is_empty() {
            out.push(w.join(" "));
        }
    }
    out.join(" ")
}

pub fn expand(s: &str, rng: &mut Rng) -> String {
    let mut out = Vec::new();
    for sentence in text::sentences(s) {
        out.push(sentence);
        if rng.chance(0.45) {
            out.push(
                rng.pick(&[
                    "El aire huele a azúcar quemada.",
                    "Alguien tose en la grada y nadie lo mira.",
                    "Las bombillas parpadean dos veces, como si dudaran.",
                    "Se oye una cuerda tensarse hasta el límite.",
                    "El suelo de ajedrez se mancha de pisadas.",
                ])
                .to_string(),
            );
        }
    }
    out.join(" ")
}

pub fn reframe(s: &str, rng: &mut Rng) -> String {
    let mut ss = text::sentences(s);
    if ss.len() < 2 {
        return s.to_string();
    }
    rng.shuffle(&mut ss);
    ss.join(" ")
}

pub fn meter_note(s: &str) -> String {
    let m = crate::game::anti_repeat::measure(s);
    let mut notes = vec![m.report()];
    if m.words < 60 {
        notes.push("corto: pide expansión".into());
    }
    if m.adverbs * 100 / m.words.max(1) > 6 {
        notes.push("muchos adverbios".into());
    }
    notes.join(" · ")
}
