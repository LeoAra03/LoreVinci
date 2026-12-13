//! Espejo de `tests/engine.test.js` y `tests/soak.test.js` del motor JS.

use lv_engine::anti_repeat::measure;
use lv_engine::arcs::{act_for, is_act_close};
use lv_engine::death::{epitaph, word_count};
use lv_engine::dice::{adapt, difficulty_for, roll, Bands, RunStats};
use lv_engine::rng::{d100, rng_from};
use lv_engine::template::template_turn;

#[test]
fn d100_determinista_y_en_rango() {
    assert_eq!(d100("x"), d100("x"));
    for i in 0..500 {
        let v = d100(&format!("s{}", i));
        assert!(v >= 1 && v <= 100);
    }
}

#[test]
fn bandas() {
    assert_eq!(Bands::label(1), "pifia");
    assert_eq!(Bands::label(100), "crítico");
    assert_eq!(Bands::label(55), "éxito parcial");
}

#[test]
fn objetivo_baja_con_letalidad() {
    assert!(difficulty_for(5) < difficulty_for(1));
    assert!(difficulty_for(99) >= 5);
    assert!(difficulty_for(-5) <= 95);
}

#[test]
fn tres_fallos_matan_y_dos_muertes_bajan_letalidad() {
    let mut run = RunStats { lethality: 3, fails: 0, deaths: 0, streak: 0 };
    for _ in 0..3 {
        adapt(&mut run, false);
    }
    assert_eq!(run.deaths, 1);
    adapt(&mut run, false);
    adapt(&mut run, false);
    adapt(&mut run, false);
    assert_eq!(run.lethality, 2);
}

#[test]
fn cinco_exitos_suben_letalidad() {
    let mut run = RunStats { lethality: 3, fails: 0, deaths: 0, streak: 0 };
    for _ in 0..5 {
        adapt(&mut run, true);
    }
    assert_eq!(run.lethality, 4);
}

#[test]
fn tirada_reproducible() {
    let a = roll(3, "run:1");
    let b = roll(3, "run:1");
    assert_eq!(a, b);
}

#[test]
fn antirepeticion_detecta_meta_y_corto() {
    let m = measure("Como IA, esto sigue. ¿Continúo?", &[]);
    assert!(m.violations.iter().any(|v| v == "meta"));
    let m2 = measure("Corto.", &[]);
    assert!(m2.violations.iter().any(|v| v.starts_with("corto")));
}

#[test]
fn antirepeticion_detecta_aperturas_duplicadas() {
    let t = "El pasillo huele.\nEl pasillo huele otra vez.\nEl pasillo huele aún.";
    assert!(measure(t, &[]).dup_openings > 1);
}

#[test]
fn actos_de_cinco() {
    assert_eq!(act_for(0), 0);
    assert_eq!(act_for(120), 4);
    assert!(is_act_close(24));
}

#[test]
fn rng_reproducible_por_semilla() {
    let mut a = rng_from("abc");
    let mut b = rng_from("abc");
    for _ in 0..10 {
        assert_eq!(a.next(), b.next());
    }
}

#[test]
fn epitaph_cumple_110_130_palabras() {
    let e0 = epitaph(None, 12, &[]);
    let e1 = epitaph(Some("Ana"), 3, &["muerte: Ana cae en el turno 3".to_string()]);
    let e2 = epitaph(
        Some("una hermana del gremio"),
        47,
        &[
            "muerte: Ana cae en el turno 3".to_string(),
            "deuda: la deuda del nombre que no llegó a pagar".to_string(),
        ],
    );
    for e in [&e0, &e1, &e2] {
        let w = word_count(e);
        assert!(w >= 110 && w <= 130, "epílogo con {} palabras: {}", w, e);
    }
    // en pasado: verbo principal en pretérito (como sale del JS)
    assert!(e0.contains("terminó") && e0.contains("Aguantó"));
}

#[test]
fn soak_400_turnos() {
    let mut prior: Vec<String> = Vec::new();
    let mut run = RunStats { lethality: 3, fails: 0, deaths: 0, streak: 0 };
    for i in 0..400u64 {
        let out = template_turn("soak", i, Some(&format!("acción {}", i)), None);
        let m = measure(&out, &prior);
        assert!(m.words > 20, "turno {} vacío", i);
        prior.push(out);
        if prior.len() > 12 {
            prior.remove(0);
        }
        let ok = i % 3 != 0;
        adapt(&mut run, ok);
    }
}
