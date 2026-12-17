//! Soak de 400 turnos del bucle §5.7 (Anexo R / §13).
//!
//! Ignorado por defecto por peso; CI lo ejecuta aparte con
//! `cargo test --workspace -- --ignored soak`. Verifica determinismo
//! (misma semilla y entradas → misma salida), los caps del ledger
//! (400 log / 300 hechos / 200 eventos / 24 memorias) y que ningún turno
//! del bucle falla.

use lv_engine::game::model::{Character, Mode, Run, World};
use lv_engine::game::turn::{resolve, Intent, TurnInput};

const INTENTS: [Intent; 6] = [
    Intent::Dialogue,
    Intent::Combat,
    Intent::Exploration,
    Intent::Skill,
    Intent::Social,
    Intent::Management,
];

fn obra() -> Run {
    let mut world = World::default();
    world.id = "soak".into();
    world.title = "Soak".into();
    world.premise = "un lugar que no debería existir".into();
    world.places = vec!["la carpa".into(), "la pista".into()];
    world.cast = vec![
        Character {
            id: "p1".into(),
            name: "El Presentador".into(),
            role: "presentador".into(),
            onstage: true,
            alive: true,
            ..Default::default()
        },
        Character {
            id: "c2".into(),
            name: "La Trapecista".into(),
            role: "trapecista".into(),
            onstage: true,
            alive: true,
            ..Default::default()
        },
        Character {
            id: "c3".into(),
            name: "El Cobrador".into(),
            role: "cobrador".into(),
            onstage: false,
            alive: true,
            ..Default::default()
        },
    ];
    Run::new("Soak", world, "Probadora", Mode::Play)
}

/// Corre los 400 turnos y devuelve un hash FNV-1a estable de la salida
/// narrativa (beats y tiradas): lo que debe ser byte a byte igual.
fn corrida() -> u64 {
    let mut run = obra();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for i in 0..400u64 {
        let input = TurnInput {
            intent: INTENTS[(i % 6) as usize],
            raw: format!("acción {i}"),
            target: None,
            declared_combo: None,
        };
        let out = resolve(&mut run, &input).expect("el bucle no falla");
        assert!(!out.beats.is_empty(), "turno {i} sin beats");
        for beat in &out.beats {
            for b in beat.as_bytes() {
                hash ^= u64::from(*b);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        if let Some(r) = &out.roll {
            hash ^= u64::from(r.die);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // Caps del contrato: 400 log / 300 hechos / 200 eventos / 24 memorias.
        assert!(run.log.len() <= 400, "log desbordado en el turno {i}");
        assert!(run.facts.len() <= 300, "hechos desbordados en el turno {i}");
        assert!(
            run.world.events.len() <= 200,
            "eventos desbordados en el turno {i}"
        );
        for c in &run.world.cast {
            assert!(c.memories.len() <= 24, "memorias desbordadas en {i}");
        }
    }
    assert_eq!(run.turn, 400, "cuatrocientas acciones, cuatrocientos turnos");
    hash
}

#[test]
#[ignore]
fn soak_400_turnos_del_bucle() {
    let a = corrida();
    let b = corrida();
    assert_eq!(a, b, "misma semilla y entradas → misma salida, byte a byte");
}
