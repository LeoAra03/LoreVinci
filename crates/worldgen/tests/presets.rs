//! Pruebas de los escenarios de partida con la capa de juego completa
//! (migradas de `crates/core/tests/core.rs`).

use lv_engine::game::model::Mode;
use lv_engine::game::{canon, death, dice, scene};
use worldgen::presets;

#[test]
fn el_turno_narra_y_mueve_personajes() {
    let mut run = presets::build("circo", None, "Leo", Mode::Play).unwrap();
    let mut rng = run.rng("t");
    let roll = dice::check(&mut rng, 55);
    let t = scene::compose(&mut run, "Cruzo la pista", Some(roll));
    assert!(t.prose.split_whitespace().count() > 30);
    assert!(!t.moves.is_empty());
}

#[test]
fn muerte_y_sucesor() {
    let mut run = presets::build("circo", None, "Leo", Mode::Play).unwrap();
    run.fails = 3;
    let e = death::check(&mut run);
    assert!(e.is_some());
    assert_eq!(run.world.cast.iter().filter(|c| !c.alive).count(), 1);
    assert!(death::successor(&mut run).is_some());
}

#[test]
fn canon_detecta_contradiccion() {
    let mut run = presets::build("circo", None, "Leo", Mode::Write).unwrap();
    canon::assert(&mut run, "La puerta está abierta.", 2, false).unwrap();
    assert!(canon::assert(&mut run, "La puerta no está abierta.", 2, false).is_err());
}

#[test]
fn los_seis_escenarios_listan() {
    let list = presets::list();
    assert_eq!(list.len(), 6);
    let ids: Vec<String> = list
        .iter()
        .filter_map(|p| p.get("id").and_then(|v| v.as_str()).map(String::from))
        .collect();
    for esperado in ["circo", "hotel", "faros", "biblioteca", "estacion", "taller"] {
        assert!(ids.iter().any(|i| i == esperado), "falta {esperado}");
    }
}

#[test]
fn el_mundo_vacio_escribible() {
    let run = presets::empty_world("Título", "premisa", "Tú", Mode::Write);
    assert_eq!(run.title, "Título");
    assert!(matches!(run.mode, Mode::Write));
}
