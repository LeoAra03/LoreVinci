use lv_engine::game::dice::Roll;
use lv_engine::game::model::Run;

pub const HOST: &str = r#"Eres el Narrador de un circo digital, en español, segunda persona del presente.
Reglas:
- 5 a 8 párrafos cortos, separados por línea en blanco.
- Surrealismo amable y algo amenazante: bombillas, confeti, suelo de ajedrez, cuerdas tensas.
- Nada de muletillas de modelo ("en este turno", "sin duda", "cabe destacar").
- No contradigas el canon. Si algo es ley, respétalo.
- Cierra con un gancho, sin preguntar al lector.
- No escribas diálogo del jugador.
- Máximo 320 palabras."#;

pub fn narrator(run: &Run, action: &str, roll: Option<&Roll>) -> Vec<(String, String)> {
    let mut sys = String::from(HOST);
    sys.push_str("\n\nLUGAR: ");
    sys.push_str(&run.here);
    sys.push_str("\nPREMISA: ");
    sys.push_str(&run.world.premise);

    if !run.facts.is_empty() {
        sys.push_str("\n\nCANON (no contradecir):");
        for f in run.facts.iter().rev().take(12) {
            sys.push_str(&format!("\n- [{}] {}", f.weight, f.text));
        }
    }

    sys.push_str("\n\nELENCO PRESENTE:");
    for c in run.onstage().iter().take(4) {
        sys.push_str(&format!(
            "\n- {} ({}), registro {}, tic: {}, deseo: {}, miedo: {}, ánimo: {}",
            c.name, c.role, c.traits.register, c.traits.tic, c.traits.want, c.traits.fear,
            c.emotion.label()
        ));
    }

    let mut user = String::new();
    if !action.trim().is_empty() {
        user.push_str(&format!("ACCIÓN DEL JUGADOR: {}\n", action));
    }
    if let Some(r) = roll {
        user.push_str(&format!("TIRADA: {} ({})\n", r.line(), r.band.label()));
        if r.band.won() {
            user.push_str("La acción sale bien; no la resuelvas sin coste.\n");
        } else if r.band.lost() {
            user.push_str("La acción falla; algo se paga.\n");
        }
    }
    user.push_str("Narra el turno.");

    vec![("system".into(), sys), ("user".into(), user)]
}

pub fn chapter(run: &Run, goal: &str) -> Vec<(String, String)> {
    let sys = format!(
        "Escribe un capítulo de novela en español, tercera persona, pasado, tono literario y sobrio. \
         Premisa: {}. Objetivo del capítulo: {}. Entre 500 y 800 palabras, párrafos separados por línea en blanco. \
         Nada de muletillas de modelo. Cierra con una imagen, no con una pregunta.",
        run.world.premise, goal
    );
    vec![
        ("system".into(), sys),
        ("user".into(), format!("Escribe el capítulo titulado «{}».", goal)),
    ]
}

pub fn revise(op: &str, text: &str) -> Vec<(String, String)> {
    let instruction = match op {
        "tighten" => "Recorta un 20% sin perder información. Elimina adverbios y frases de relleno.",
        "expand" => "Añade cuerpo sensorial sin alargar la trama. Mismo inicio y mismo final.",
        "reframe" => "Reordena los párrafos para que la revelación caiga más tarde.",
        _ => "Pule la prosa: ritmo, variedad de aperturas, imágenes más precisas.",
    };
    vec![
        ("system".into(), format!("Eres editor literario en español. {instruction} Devuelve solo el texto.")),
        ("user".into(), text.to_string()),
    ]
}
