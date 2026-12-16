//! Paridad bit a bit contra el motor JS (`js/lib/rng.js`, `js/net/adapters/template.js`,
//! `js/antiRepeat.js`). Las fixtures se generaron con Node sobre el código JS real.

use lv_engine::measure;
use lv_engine::rng::{d100, rng_from};
use lv_engine::template::{template_turn, RollView as TV};

const D100_FIXTURES: &[(&str, u32)] = &[
    ("x", 60),
    ("s0", 55),
    ("s1", 46),
    ("s2", 94),
    ("s3", 100),
    ("s4", 28),
    ("s5", 59),
    ("s6", 20),
    ("s7", 85),
    ("s8", 52),
    ("s9", 24),
    ("s10", 88),
    ("s11", 87),
    ("s12", 94),
    ("s13", 28),
    ("s14", 42),
    ("s15", 98),
    ("s16", 85),
    ("s17", 30),
    ("s18", 26),
    ("s19", 62),
    ("s20", 62),
    ("s21", 86),
    ("s22", 9),
    ("s23", 81),
];

const RNG_F64_FIXTURES: &[f64] = &[
    0.8865935776848346,
    0.5006652397569269,
    0.13492729025892913,
    0.508557896129787,
    0.4604783449321985,
    0.7522783447057009,
    0.9096866669133306,
    0.47558527416549623,
];

const TPL1: &str = "El pasillo no cambia porque tú lo mires.\n\nEay polvo suspendido en la luz.\n\nHaces lo que has dicho — acción 5 — y el mundo responde con lentitud.\n\nUna sombra del gremio tocas la madera y está tibia, sin prisa.\n\nIria hablas bajo, para no despertar nada, sin prisa.\n\nEl cobrador retrocedes medio paso, sin prisa.\n\nEl reloj se detiene, y luego sigue.";

const TPL2: &str = "El archivo no cambia porque tú lo mires.\n\nHl suelo cruje con cada paso.\n\nLa tirada falla: 77 contra 48. El gesto sale torcido y algo se rompe.\n\nHaces lo que has dicho — Forzar la puerta — y el mundo responde con lentitud.\n\nUna sombra del gremio hablas bajo, para no despertar nada, sin prisa.\n\nEl cobrador tocas la madera y está tibia, sin prisa.\n\nUna voz te llama por un nombre que aún no has dicho.";

#[test]
fn d100_parity() {
    for (seed, expect) in D100_FIXTURES {
        assert_eq!(d100(seed), *expect, "d100({})", seed);
    }
}

#[test]
fn rng_f64_parity() {
    let mut r = rng_from("abc");
    for (i, expect) in RNG_F64_FIXTURES.iter().enumerate() {
        let got = r.next();
        assert_eq!(got.to_bits(), expect.to_bits(), "float #{}", i);
    }
}

#[test]
fn template_parity() {
    assert_eq!(template_turn("soak", 5, Some("acción 5"), None), TPL1);
    let roll = TV { ok: false, roll: 77, target: 48 };
    assert_eq!(
        template_turn("jjk-1", 7, Some("Forzar la puerta"), Some(&roll)),
        TPL2
    );
}

#[test]
fn measure_parity() {
    let m1 = measure("Como IA, esto sigue. ¿Continúo?", &[]);
    assert_eq!(m1.score, 2);
    assert_eq!(m1.words, 5);
    assert_eq!(m1.dup_openings, 0);
    assert_eq!(m1.dup_tri, 0);
    assert_eq!(m1.questions, 1);
    assert_eq!(m1.violations, vec!["corto: 5".to_string(), "meta".to_string()]);

    let t3 = "El pasillo huele.\nEl pasillo huele otra vez.\nEl pasillo huele aún.";
    let m2 = measure(t3, &[]);
    assert_eq!(m2.score, 2);
    assert_eq!(m2.words, 12);
    assert_eq!(m2.dup_openings, 2);
    assert_eq!(m2.dup_tri, 0);
    assert_eq!(m2.violations, vec!["aperturas duplicadas: 2".to_string(), "corto: 12".to_string()]);

    let long: String = (0..12)
        .map(|i| format!(
            "Beat número {} con suficiente texto como para contar palabras de verdad aquí.",
            i
        ))
        .collect::<Vec<_>>()
        .join("\n\n");
    let m3 = measure(&long, &[long.clone()]);
    assert_eq!(m3.score, 58);
    assert_eq!(m3.words, 156);
    assert_eq!(m3.dup_openings, 12);
    assert_eq!(m3.dup_tri, 46);
    assert_eq!(
        m3.violations,
        vec![
            "aperturas duplicadas: 12".to_string(),
            "trigramas reciclados: 46".to_string(),
            "corto: 156".to_string()
        ]
    );
}
