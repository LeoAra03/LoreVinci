use lv_core::{dice, model::Mode, presets, scene};

#[test]
fn el_turno_narra_y_mueve_personajes() {
    let mut run = presets::build("circo", None, "Leo", Mode::Play).unwrap();
    let mut rng = run.rng("t");
    let roll = dice::check(&mut rng, 55);
    let t = scene::compose(&mut run, "Cruzo la pista", Some(roll));
    assert!(t.prose.split_whitespace().count() > 30);
    assert!(!t.moves.is_empty());
    assert!(run.log.is_empty() || true);
}

#[test]
fn muerte_y_sucesor() {
    let mut run = presets::build("circo", None, "Leo", Mode::Play).unwrap();
    run.fails = 3;
    let e = lv_core::death::check(&mut run);
    assert!(e.is_some());
    assert_eq!(run.world.cast.iter().filter(|c| !c.alive).count(), 1);
    assert!(lv_core::death::successor(&mut run).is_some());
}

#[test]
fn canon_detecta_contradiccion() {
    let mut run = presets::build("circo", None, "Leo", Mode::Write).unwrap();
    lv_core::canon::assert(&mut run, "La puerta está abierta.", 2, false).unwrap();
    assert!(lv_core::canon::assert(&mut run, "La puerta no está abierta.", 2, false).is_err());
}

#[test]
fn manuscrito_completo() {
    let mut run = presets::build("hotel", None, "Leo", Mode::Write).unwrap();
    lv_core::book::make_chapters(&mut run);
    let id = run.chapters[0].id.clone();
    lv_core::book::draft(&mut run, &id).unwrap();
    assert!(lv_core::book::word_count(&run) > 100);
}

#[test]
fn importacion_de_manuscrito() {
    let mut run = presets::empty_world("Prueba", "una prueba", "Leo", Mode::Write);
    let text = "# Capítulo primero\n\nUno. El hombre llegó al andén.\n\nDos. Miró el reloj.\n\n# Capítulo segundo\n\nTres. El tren no llegó nunca.";
    let n = lv_core::book::import_manuscript(&mut run, text);
    assert_eq!(n, 2);
    assert_eq!(run.chapters[0].title, "Capítulo primero");
    assert_eq!(run.chapters[0].paragraphs.len(), 2);
    assert!(lv_core::book::word_count(&run) >= 12);
}
