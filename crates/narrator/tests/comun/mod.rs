//! Común de las pruebas del narrador: obra fija y hash estable.

use lv_engine::game::model::{Character, Mode, Run, Traits, World};
use lv_engine::game::turn::{Intent, Roll, TurnInput};
use lv_engine::game::dice::Band;

pub const BANDAS: [&str; 5] = ["crítico", "éxito", "parcial", "fallo", "pifia"];

pub const INTENTS: [Intent; 6] = [
    Intent::Dialogue,
    Intent::Combat,
    Intent::Exploration,
    Intent::Skill,
    Intent::Social,
    Intent::Management,
];

/// Obra fija de pruebas: mismo id, mismo mundo, misma voz.
pub fn obra() -> Run {
    let mut world = World::default();
    world.id = "dorada".into();
    world.title = "Obra dorada".into();
    world.premise = "un lugar que no debería existir".into();
    world.places = vec!["la carpa".into(), "la pista".into()];
    world.cast = vec![
        Character {
            id: "p1".into(),
            name: "El Presentador".into(),
            role: "presentador".into(),
            traits: Traits {
                register: "formal".into(),
                tic: "Ya te digo.".into(),
                ..Default::default()
            },
            onstage: true,
            alive: true,
            ..Default::default()
        },
        Character {
            id: "c2".into(),
            name: "La Trapecista".into(),
            role: "trapecista".into(),
            traits: Traits {
                register: "vulgar".into(),
                tic: "Ojo.".into(),
                ..Default::default()
            },
            onstage: true,
            alive: true,
            ..Default::default()
        },
    ];
    Run::new("Obra dorada", world, "Probadora", Mode::Play)
}

pub fn banda_de(nombre: &str) -> Band {
    match nombre {
        "crítico" => Band::Critical,
        "éxito" => Band::Success,
        "parcial" => Band::Partial,
        "fallo" => Band::Fail,
        _ => Band::Fumble,
    }
}

pub fn entrada(variante: u64) -> TurnInput {
    TurnInput {
        intent: INTENTS[(variante % 6) as usize],
        raw: format!("acción {variante}"),
        target: None,
        declared_combo: None,
    }
}

pub fn tirada(banda: &str, variante: u64) -> Roll {
    Roll {
        dc: 70,
        die: ((variante * 17 % 98) + 1) as u8,
        margin: 0,
        band: banda_de(banda),
        hidden: false,
    }
}

/// FNV-1a de 64 bits sobre el texto (hash congelado de las doradas).
pub fn hash_texto(texto: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in texto.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
