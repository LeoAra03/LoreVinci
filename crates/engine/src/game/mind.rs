use crate::game::model::{Character, Emotion, Intent, Run, Step};
use crate::game::rng::Rng;

pub struct Move {
    pub npc: String,
    pub intent: String,
    pub line: String,
    pub tic: String,
}

const CORTANTE: [&str; 6] = [
    "—Ya.",
    "—No.",
    "—Estás tarde.",
    "—Enséñame las manos.",
    "—Otra vez tú.",
    "—Habla rápido.",
];

const MELOSO: [&str; 5] = [
    "—Cuéntamelo despacio, como si me importaras.",
    "—Ay, cariño, qué cara traes.",
    "—Siéntate, que se te ve el susto.",
    "—Yo te lo guardo, si quieres.",
    "—Ven, que aquí no muerde nadie.",
];

const NERVIOSO: [&str; 5] = [
    "—¿Y si no sale?",
    "—Yo solo cobro, ¿eh?",
    "—No me mires así.",
    "—Quedan tres minutos.",
    "—Esto ya pasó antes.",
];

const SOLEMNE: [&str; 5] = [
    "—La función no perdona.",
    "—Aquí se paga.",
    "—Ya está dicho.",
    "—Respeta la carpa.",
    "—Nadie sale igual.",
];

const ABSURDO: [&str; 5] = [
    "—¡Aplausos para el accidente!",
    "—Yo tenía una idea y se me fue.",
    "—¿Alguien ha visto mi otro zapato?",
    "—El suelo está de mal humor hoy.",
    "—¡Qué bonito cuando se rompe!",
];

pub fn bank(register: &str) -> &'static [&'static str] {
    match register {
        "cortante" | "seco" => &CORTANTE,
        "meloso" => &MELOSO,
        "nervioso" => &NERVIOSO,
        "solemne" | "teatral" => &SOLEMNE,
        "absurdo" | "infantil-filosófico" => &ABSURDO,
        _ => &SOLEMNE,
    }
}

pub fn deliberate(run: &Run, c: &Character, rng: &mut Rng) -> Move {
    let mut opts: Vec<(u32, Intent)> = Vec::new();
    opts.push((6, Intent::Confront));
    opts.push((5, Intent::Probe));
    opts.push((4 + (c.trust.max(0) as u32 / 25), Intent::Offer));
    if matches!(c.emotion, Emotion::Fear | Emotion::Grief) {
        opts.push((8, Intent::Withdraw));
    }
    if c.step < c.agenda.len() {
        opts.push((5 + c.tension as u32 / 20, Intent::Agenda(c.step)));
    }
    let total: u32 = opts.iter().map(|o| o.0).sum();
    let mut pick = rng.range(total);
    let mut chosen = Intent::Probe;
    for (w, i) in &opts {
        if pick < *w {
            chosen = match i {
                Intent::Agenda(n) => Intent::Agenda(*n),
                Intent::Confront => Intent::Confront,
                Intent::Probe => Intent::Probe,
                Intent::Offer => Intent::Offer,
                Intent::Withdraw => Intent::Withdraw,
                Intent::Tic(t) => Intent::Tic(t.clone()),
            };
            break;
        }
        pick -= w;
    }

    let mut line = if rng.chance(0.25) && !c.traits.tic.is_empty() {
        format!("—{}", crate::game::text::capitalize(&c.traits.tic))
    } else {
        bank(&c.traits.register).get(rng.range(6) as usize).copied().unwrap_or("—Aquí sigo.")
            .to_string()
    };

    let intent = match chosen {
        Intent::Agenda(n) => {
            let goal = c.agenda.get(n).map(|s| s.text.clone()).unwrap_or_default();
            line = format!("{line} {}", agenda_line(&goal, c, rng));
            "avanzar su agenda".to_string()
        }
        Intent::Confront => {
            line = format!("{line} {}", confront_line(c, rng));
            "confrontar".to_string()
        }
        Intent::Probe => {
            line = format!("{line} {}", probe_line(c, rng));
            "sondear".to_string()
        }
        Intent::Offer => {
            line = format!("{line} {}", offer_line(c, rng));
            "ofrecer".to_string()
        }
        Intent::Withdraw => {
            line = format!("{line} {}", withdraw_line(c, rng));
            "retroceder".to_string()
        }
        Intent::Tic(_) => "ceder al tic".to_string(),
    };

    Move {
        npc: c.id.clone(),
        intent,
        line,
        tic: c.traits.tic.clone(),
    }
}

fn agenda_line(goal: &str, c: &Character, rng: &mut Rng) -> String {
    let g = if goal.is_empty() {
        "lo suyo".to_string()
    } else {
        goal.to_string()
    };
    match rng.range(3) {
        0 => format!("Y de fondo, lo de siempre: {g}."),
        1 => format!("Hay algo de «{g}» en cómo te mira."),
        _ => format!("No ha venido a charlar; ha venido a {g}."),
    }
}

fn confront_line(c: &Character, rng: &mut Rng) -> String {
    let fear = if c.traits.fear.is_empty() {
        "el ruido"
    } else {
        c.traits.fear.as_str()
    };
    match rng.range(3) {
        0 => format!("Sabe dónde te duele y lo señala con el dedo: {fear}."),
        1 => "Da un paso que no toca el suelo del todo.".to_string(),
        _ => "Se le quiebra la sonrisa solo un instante.".to_string(),
    }
}

fn probe_line(c: &Character, rng: &mut Rng) -> String {
    let want = if c.traits.want.is_empty() {
        "algo"
    } else {
        c.traits.want.as_str()
    };
    match rng.range(3) {
        0 => format!("Pregunta sin preguntar por {want}."),
        1 => "Te estudia como quien cuenta monedas.".to_string(),
        _ => "Repite tu última palabra, por si se le escapa algo.".to_string(),
    }
}

fn offer_line(c: &Character, rng: &mut Rng) -> String {
    match rng.range(3) {
        0 => "Te ofrece un hueco donde no cabía nadie.".to_string(),
        1 => format!("«Yo te lo cambio», dice, y no dice por qué."),
        _ => "Alarga la mano y espera.".to_string(),
    }
}

fn withdraw_line(c: &Character, rng: &mut Rng) -> String {
    match rng.range(3) {
        0 => "Retrocede hasta la cuerda y se agarra.".to_string(),
        1 => "Se le va la voz y la recupera a medias.".to_string(),
        _ => format!("«Yo aquí ya no pinto nada», dice {}.", c.name),
    }
}

pub fn tick_offscreen(c: &mut Character, rng: &mut Rng) -> Option<String> {
    if c.agenda.is_empty() {
        return None;
    }
    if c.step + 1 < c.agenda.len() {
        c.step += 1;
    }
    if rng.chance(0.4) {
        Some(format!("{} se mueve por su cuenta: {}", c.name, c.agenda[c.step].text))
    } else {
        None
    }
}

pub fn ensure_agenda(c: &mut Character) {
    if c.agenda.is_empty() {
        let want = if c.traits.want.is_empty() {
            "salir de aquí".to_string()
        } else {
            c.traits.want.clone()
        };
        c.agenda = vec![
            Step {
                text: format!("tantear cómo conseguir {want}"),
                done: false,
            },
            Step {
                text: format!("cobrar una deuda por {want}"),
                done: false,
            },
            Step {
                text: format!("jugárselo todo a {want}"),
                done: false,
            },
        ];
    }
}
