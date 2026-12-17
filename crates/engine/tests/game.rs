//! Superficie del motor (Anexo D) y bucle de turno (§5.7).

use lv_engine::game::model::{Character, Mode, Run, World};
use lv_engine::game::turn::{resolve, EngineError, Intent, TurnInput};

fn obra() -> Run {
    let mut world = World::default();
    world.id = "prueba".into();
    world.title = "Obra de prueba".into();
    world.premise = "un lugar que no debería existir".into();
    world.places = vec!["la carpa".into()];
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
    Run::new("Obra", world, "Probadora", Mode::Play)
}

fn entrada(intent: Intent, raw: &str) -> TurnInput {
    TurnInput {
        intent,
        raw: raw.to_string(),
        target: None,
        declared_combo: None,
    }
}

#[test]
fn un_turno_es_una_accion() {
    let mut run = obra();
    let out = resolve(&mut run, &entrada(Intent::Exploration, "Cruzo la pista")).unwrap();
    assert_eq!(run.turn, 1, "un turno = una acción");
    assert!(!out.beats.is_empty(), "el turno produce beats");
    assert!(out.roll.is_some(), "toda acción resuelve con tirada");
    let r = out.roll.unwrap();
    assert!(r.die >= 1 && r.die <= 100);
    assert_eq!(r.margin, i16::from(r.dc) - i16::from(r.die));
}

#[test]
fn la_partida_cerrada_no_se_reabre() {
    let mut run = obra();
    run.closed = true;
    let err = resolve(&mut run, &entrada(Intent::Dialogue, "Hola")).unwrap_err();
    assert_eq!(err, EngineError::PartidaCerrada);
}

#[test]
fn objetivo_desconocido_y_combo_invalido() {
    let mut run = obra();
    let mut e = entrada(Intent::Social, "Persuado");
    e.target = Some("el vacío".into());
    assert!(matches!(
        resolve(&mut run, &e).unwrap_err(),
        EngineError::ObjetivoDesconocido(_)
    ));

    let mut e2 = entrada(Intent::Social, "Persuado");
    e2.declared_combo = Some(" ".into());
    assert!(matches!(
        resolve(&mut run, &e2).unwrap_err(),
        EngineError::ComboNoValido(_)
    ));
}

#[test]
fn el_objetivo_valido_pasa() {
    let mut run = obra();
    let mut e = entrada(Intent::Dialogue, "Le hablo");
    e.target = Some("La Trapecista".into());
    assert!(resolve(&mut run, &e).is_ok());
}

#[test]
fn todo_va_al_ledger() {
    let mut run = obra();
    let out = resolve(&mut run, &entrada(Intent::Skill, "Fuerzo la cerradura")).unwrap();
    assert_eq!(out.facts.len(), 1, "la acción queda como hecho");
    assert!(run.facts.len() <= 300);
    assert!(out.clocks.iter().all(|c| c.n <= c.max));
}

#[test]
fn el_bucle_es_determinista() {
    let entrada_t = |i: u64| {
        entrada(
            match i % 3 {
                0 => Intent::Dialogue,
                1 => Intent::Exploration,
                _ => Intent::Combat,
            },
            &format!("acción {i}"),
        )
    };
    let mut a = obra();
    let mut b = obra();
    for i in 0..12u64 {
        let ta = resolve(&mut a, &entrada_t(i)).unwrap();
        let tb = resolve(&mut b, &entrada_t(i)).unwrap();
        assert_eq!(ta.beats, tb.beats, "turno {i} diverge");
        assert_eq!(ta.roll, tb.roll, "tirada {i} diverge");
    }
}

#[test]
fn las_seis_intenciones_resuelven() {
    let todas = [
        Intent::Dialogue,
        Intent::Combat,
        Intent::Exploration,
        Intent::Skill,
        Intent::Social,
        Intent::Management,
    ];
    let mut run = obra();
    for intent in todas {
        let out = resolve(&mut run, &entrada(intent, "algo")).unwrap();
        assert!(!out.beats.is_empty());
    }
    assert_eq!(run.turn, 6);
}
