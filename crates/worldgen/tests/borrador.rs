//! Pruebas del borrador (F4): fijar, reroldar, editar y descartar, y la
//! reparación de incoherencias con `rng.fork("repair")` al sellar.

use worldgen::topic::TOPICOS;
use worldgen::{Borrador, Error, Seccion};

#[test]
fn reroldar_cambia_la_pieza_y_respeta_fijados() {
    let t = &TOPICOS[0];
    let mut b = Borrador::nuevo(t, "semilla-ops");
    let antes = b.lugares[0].clone();
    b.reroldar(Seccion::Lugares, "l0").unwrap();
    assert_ne!(b.lugares[0], antes, "el reroll debe cambiar la pieza");

    // Fijada: no se reroldea ni se descarta.
    b.fijar(Seccion::Lugares, "l1").unwrap();
    assert_eq!(b.reroldar(Seccion::Lugares, "l1"), Err(Error::Fijado));
    assert_eq!(b.descartar(Seccion::Lugares, "l1"), Err(Error::Fijado));
    b.desfijar(Seccion::Lugares, "l1").unwrap();
    assert!(!b.fijados.contains("l1"));
    b.reroldar(Seccion::Lugares, "l1").unwrap();
}

#[test]
fn editar_y_descartar_con_ids_estables() {
    let t = &TOPICOS[1];
    let mut b = Borrador::nuevo(t, "semilla-ops2");
    b.editar(
        Seccion::Leyes,
        "y0",
        "Nadie duerme dos veces en la misma noche.",
    )
    .unwrap();
    assert_eq!(
        b.leyes[0].texto,
        "Nadie duerme dos veces en la misma noche."
    );

    // Descartar y0 no descoloca las demás leyes: sus ids son estables.
    b.descartar(Seccion::Leyes, "y0").unwrap();
    assert_eq!(b.leyes.len(), 2);
    assert!(b.leyes.iter().all(|l| l.id != "y0"));
    b.reroldar(Seccion::Leyes, "y2").unwrap();
    b.editar(Seccion::Hitos, "h5", "Algo pasó aquí.").unwrap();
    assert_eq!(b.hitos[5].texto, "Algo pasó aquí.");
    b.descartar(Seccion::Hitos, "h5").unwrap();
    assert_eq!(b.hitos.len(), 5);

    // Piezas inexistentes: error, nunca pánico.
    assert_eq!(
        b.editar(Seccion::Elenco, "p99", "x"),
        Err(Error::NoEncontrado)
    );
    assert_eq!(
        b.descartar(Seccion::Facciones, "f99"),
        Err(Error::NoEncontrado)
    );
}

#[test]
fn descartar_faccion_conserva_minimos_y_reasigna_elenco() {
    let mut b = Borrador::nuevo(&TOPICOS[0], "semilla-facciones");
    b.descartar(Seccion::Facciones, "f1").unwrap();
    b.descartar(Seccion::Facciones, "f2").unwrap();
    assert_eq!(b.facciones.len(), 5);
    assert!(b
        .elenco
        .iter()
        .all(|p| b.facciones.iter().any(|f| f.id == p.faccion_id)));
    assert_eq!(
        b.descartar(Seccion::Facciones, "f3"),
        Err(Error::MinimoRequerido)
    );
}

#[test]
fn incoherente_se_repara_con_fork_repair() {
    let t = &TOPICOS[2];
    let mut b = Borrador::nuevo(t, "semilla-repair");
    // Dos leyes deliberadamente contradictorias (par negativo/positivo con
    // solapamiento léxico): el sellado debe detectar la incoherencia.
    b.editar(Seccion::Leyes, "y0", "El puente nunca se cierra.")
        .unwrap();
    b.editar(Seccion::Leyes, "y1", "El puente se cierra.")
        .unwrap();
    let c = b.sellar("Probadora");
    assert!(
        c.reparaciones >= 1,
        "la incoherencia debe disparar fork(\"repair\")"
    );
    // El canon sellado queda jugable pese a la reparación.
    assert!(!c.run.world.laws.is_empty());
}

#[test]
fn sellar_cuadra_con_lo_editado() {
    let t = &TOPICOS[3];
    let mut b = Borrador::nuevo(t, "semilla-sellado");
    b.editar(Seccion::Lugares, "l3", "la plaza del reloj parado")
        .unwrap();
    let c = b.sellar("Probadora");
    assert!(c
        .run
        .world
        .places
        .iter()
        .any(|p| p == "la plaza del reloj parado"));
    assert_eq!(c.run.world.title, t.titulo);
    assert_ne!(c.sellado, 0);
}
