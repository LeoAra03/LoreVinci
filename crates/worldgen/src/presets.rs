use lv_engine::game::model::{Character, Clock, Mode, Run, Traits, World};
use lv_engine::game::rng::Rng;

struct Seed {
    id: &'static str,
    title: &'static str,
    premise: &'static str,
    genre: &'static str,
    palette: [&'static str; 3],
    places: [&'static str; 4],
    laws: [&'static str; 2],
    cast: [(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, f64); 4],
}

const SEEDS: [Seed; 6] = [
    Seed {
        id: "circo",
        title: "El Circo Digital",
        premise: "un circo que se come el nombre de quien entra",
        genre: "surreal",
        palette: ["#2a0f2e", "#d7263d", "#f0b429"],
        places: ["la pista central", "la taquilla", "el trapecio", "los camerinos"],
        laws: [
            "Quien olvide su nombre no sale del recinto.",
            "Toda función se paga en recuerdos.",
        ],
        cast: [
            ("presentador", "El Presentador", "maestro de ceremonias", "teatral", "aplaude a destiempo", "el silencio del público", 0.3),
            ("trapo", "Trapo", "trapecista", "cortante", "cuenta hasta tres antes de hablar", "la red", 0.45),
            ("billete", "Billete", "taquillero", "meloso", "muerde el borde de un papel", "la taquilla vacía", 0.35),
            ("nena", "La Nena del Globo", "acróbata", "infantil-filosófico", "mira el globo al mentir", "el pinchazo", 0.5),
        ],
    },
    Seed {
        id: "hotel",
        title: "Hotel de Habitaciones Iguales",
        premise: "un hotel donde todas las puertas dan a la misma habitación",
        genre: "intriga",
        palette: ["#101820", "#3d5a6c", "#c9a227"],
        places: ["el vestíbulo", "el pasillo 3", "la habitación 12", "el sótano"],
        laws: [
            "La habitación 12 no se puede reservar dos veces.",
            "El recepcionista nunca dice la hora.",
        ],
        cast: [
            ("recepcion", "Marta", "recepcionista", "solemne", "ordena los llaveros en silencio", "que le pregunten la hora", 0.25),
            ("huesped", "El Huésped", "huésped eterno", "meloso", "deja la llave en el borde", "salir a la calle", 0.4),
            ("limpieza", "Nuria", "limpieza", "nervioso", "cuenta las puertas en voz baja", "el sótano", 0.55),
            ("botones", "Tino", "botones", "absurdo", "silba sin melodía", "que lo llamen por su nombre", 0.6),
        ],
    },
    Seed {
        id: "faros",
        title: "Los Faros Que No Alumbran",
        premise: "un archipiélago donde los faros guían a lo que se hunde",
        genre: "marítimo",
        palette: ["#0b1b26", "#1f6f78", "#e0a458"],
        places: ["el muelle", "el faro viejo", "la cala", "la taberna"],
        laws: [
            "Ningún barco vuelve dos veces del mismo faro.",
            "La marea cobra lo que se promete en tierra.",
        ],
        cast: [
            ("farero", "Ismael", "farero", "solemne", "moja el dedo antes de hablar", "la oscuridad total", 0.3),
            ("patrona", "Rita", "patrona de bar", "cortante", "limpia vasos que ya están limpios", "quedarse sola", 0.35),
            ("buzo", "Cala", "buzo", "nervioso", "se toca la muñeca", "el fondo", 0.5),
            ("cronista", "El Cronista", "cronista local", "meloso", "apunta lo que oye aunque no le hablen", "equivocarse en un nombre", 0.45),
        ],
    },
    Seed {
        id: "biblioteca",
        title: "La Biblioteca de Libros Vivos",
        premise: "una biblioteca cuyos libros recuerdan a quien los leyó",
        genre: "fantástico",
        palette: ["#1a1423", "#6b4e71", "#d9c5b2"],
        places: ["la sala de lectura", "el depósito", "el índice", "la mesa del bibliotecario"],
        laws: [
            "Un libro abierto dos veces recuerda al lector.",
            "Nadie sale con un libro que no ha terminado.",
        ],
        cast: [
            ("bibliotecario", "Don Emilio", "bibliotecario", "solemne", "sopla el polvo antes de abrir", "que se lleven un libro a medias", 0.25),
            ("lectora", "Irene", "lectora", "meloso", "dobla la esquina de la página", "el depósito", 0.4),
            ("indexador", "Pau", "indexador", "absurdo", "recita números de estantería", "perder una ficha", 0.55),
            ("restauradora", "Lía", "restauradora", "cortante", "huele el papel antes de tocarlo", "el fuego", 0.35),
        ],
    },
    Seed {
        id: "estacion",
        title: "Estación de Trenes Que No Llegan",
        premise: "un andén donde los trenes anunciados nunca aparecen",
        genre: "melancólico",
        palette: ["#14161c", "#4b5563", "#d4a373"],
        places: ["el andén 2", "la cantina", "el paso elevado", "la sala de espera"],
        laws: [
            "El tren de las 3:15 no existe, pero se espera.",
            "Quien deja la maleta, la pierde.",
        ],
        cast: [
            ("jefe", "Sr. Ochoa", "jefe de estación", "cortante", "mira el reloj de pared", "el tren de las 3:15", 0.3),
            ("viajera", "Ada", "viajera", "meloso", "sujeta el billete con las dos manos", "perder el tren", 0.4),
            ("cantinera", "Rosa", "cantinera", "nervioso", "seca el vaso con el delantal", "que cierren la cantina", 0.5),
            ("niño", "El Niño del Andén", "vendedor", "absurdo", "ofrece chicles a los que lloran", "que se olviden de él", 0.6),
        ],
    },
    Seed {
        id: "taller",
        title: "Taller de Reparaciones Imposibles",
        premise: "un taller que arregla objetos y, de paso, recuerdos",
        genre: "cotidiano",
        palette: ["#1c1a17", "#8a5a44", "#e9c46a"],
        places: ["el mostrador", "el banco de trabajo", "el almacén", "la trastienda"],
        laws: [
            "Nada se repara gratis: se paga con un recuerdo.",
            "Lo que se arregla dos veces ya no se rompe.",
        ],
        cast: [
            ("maestro", "Chema", "maestro del taller", "solemne", "sopla las virutas del banco", "el almacén cerrado", 0.25),
            ("aprendiz", "Nico", "aprendiz", "nervioso", "ordena los destornilladores por tamaño", "romper algo delante de Chema", 0.5),
            ("clienta", "Bego", "clienta fija", "cortante", "deja las cosas sin mirar", "que le devuelvan el recuerdo", 0.35),
            ("voz", "La Voz del Almacén", "presencia", "absurdo", "tararea", "que abran la puerta", 0.4),
        ],
    },
];

fn character(id: &str, name: &str, role: &str, reg: &str, tic: &str, fear: &str, impulse: f64, rng: &mut Rng) -> Character {
    Character {
        id: id.to_string(),
        name: name.to_string(),
        role: role.to_string(),
        traits: Traits {
            register: reg.to_string(),
            tic: tic.to_string(),
            want: String::new(),
            fear: fear.to_string(),
            secret: String::new(),
            impulse,
        },
        onstage: true,
        alive: true,
        trust: 45,
        tension: 15,
        pitch: 0.3 + rng.f64() as f32 * 0.6,
        rate: 0.85 + rng.f64() as f32 * 0.4,
        portrait: rng.next_u32() as u64,
        ..Default::default()
    }
}

pub fn list() -> Vec<serde_json::Value> {
    SEEDS
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id, "title": s.title, "premise": s.premise,
                "genre": s.genre, "palette": s.palette,
                "cast": s.cast.iter().map(|c| c.1).collect::<Vec<_>>(),
            })
        })
        .collect()
}

pub fn build(id: &str, title: Option<&str>, player: &str, mode: Mode) -> Option<Run> {
    let seed = SEEDS.iter().find(|s| s.id == id)?;
    let mut rng = Rng::from_str(&format!("preset:{}", seed.id));

    let mut cast = Vec::new();
    for (cid, name, role, reg, tic, fear, imp) in seed.cast {
        let mut c = character(cid, name, role, reg, tic, fear, imp, &mut rng);
        c.traits.want = match cid {
            "presentador" => "una función que nadie olvide".into(),
            "trapo" => "salir de noche sin red".into(),
            "billete" => "que todos paguen".into(),
            _ => "que alguien la recuerde".into(),
        };
        c.traits.secret = format!("sabe algo de {}", seed.premise);
        lv_engine::game::mind::ensure_agenda(&mut c);
        cast.push(c);
    }

    let world = World {
        id: seed.id.into(),
        title: title.unwrap_or(seed.title).into(),
        premise: seed.premise.into(),
        genre: seed.genre.into(),
        palette: seed.palette.iter().map(|s| s.to_string()).collect(),
        laws: seed.laws.iter().map(|s| s.to_string()).collect(),
        places: seed.places.iter().map(|s| s.to_string()).collect(),
        clocks: vec![
            Clock { key: "marea".into(), n: 0, max: 6 },
            Clock { key: "asedio".into(), n: 0, max: 4 },
        ],
        cast,
        events: Vec::new(),
    };

    let mut run = Run::new(title.unwrap_or(seed.title), world, player, mode);
    for law in run.world.laws.clone() {
        let _ = lv_engine::game::canon::assert(&mut run, &law, 3, false);
    }
    run.host_line = "¡Bienvenidos, bienvenidos! No se salten las normas: el suelo se las come.".into();
    Some(run)
}

pub fn empty_world(title: &str, premise: &str, player: &str, mode: Mode) -> Run {
    let mut rng = Rng::from_str(title);
    let mut cast = Vec::new();
    for (id, name, role, reg, tic, fear) in [
        ("a", "El Anfitrión", "anfitrión", "teatral", "cuenta hasta tres", "el silencio"),
        ("b", "La Ayudante", "ayudante", "nervioso", "se ríe antes de hablar", "el público"),
        ("c", "El Vecino", "vecino", "cortante", "golpea el suelo con el pie", "las obras"),
    ] {
        let mut c = character(id, name, role, reg, tic, fear, 0.4, &mut rng);
        c.traits.want = "salir de aquí".into();
        lv_engine::game::mind::ensure_agenda(&mut c);
        cast.push(c);
    }
    let world = World {
        id: "propio".into(),
        title: title.into(),
        premise: premise.into(),
        genre: "surreal".into(),
        palette: vec!["#241333".into(), "#c02f4d".into(), "#f4b942".into()],
        laws: vec!["Nadie sale sin decir su nombre en voz alta.".into()],
        places: vec!["la entrada".into(), "el pasillo".into(), "la sala".into()],
        clocks: vec![Clock { key: "marea".into(), n: 0, max: 6 }],
        cast,
        events: Vec::new(),
    };
    let mut run = Run::new(title, world, player, mode);
    for law in run.world.laws.clone() {
        let _ = lv_engine::game::canon::assert(&mut run, &law, 3, false);
    }
    run.host_line = "Esto lo has montado tú. Yo solo pongo las luces.".into();
    run
}
