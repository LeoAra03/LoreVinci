//! Siete reglas testeadas de los bancos (Anexo B) y mínimos del contrato.

use narrator::banks;
use narrator::medidor;

#[test]
fn regla_1_los_doce_bancos_cumplen_su_minimo() {
    for (nombre, minimo) in banks::MINIMOS {
        let banco = banks::cargados()
            .into_iter()
            .find(|(n, _)| *n == nombre)
            .unwrap()
            .1;
        assert!(
            banco.len() >= minimo,
            "banco {nombre}: {} entradas, mínimo {minimo}",
            banco.len()
        );
    }
}

#[test]
fn regla_2_todas_las_entradas_tienen_de_6_a_22_palabras() {
    for (nombre, banco) in banks::cargados() {
        for frase in banco {
            let n = banks::palabras(frase);
            assert!(
                (6..=22).contains(&n),
                "banco {nombre}, frase con {n} palabras: {frase}"
            );
        }
    }
}

#[test]
fn regla_3_los_bancos_no_contienen_meta() {
    for (nombre, banco) in banks::cargados() {
        for frase in banco {
            assert!(
                !narrator::antirep::tiene_meta(frase),
                "banco {nombre} con meta: {frase}"
            );
        }
    }
}

#[test]
fn regla_4_los_ganchos_cierran_sin_pregunta() {
    for frase in banks::GANCHOS.iter() {
        assert!(!frase.contains('?'), "gancho con pregunta: {frase}");
    }
}

#[test]
fn regla_5_la_blacklist_tiene_140_entradas_y_detecta() {
    assert_eq!(banks::BLACKLIST_META.len(), 140);
    assert!(narrator::antirep::tiene_meta(
        "Como modelo de lenguaje, no puedo continuar con esto."
    ));
    assert!(!narrator::antirep::tiene_meta("El circo espera tu señal."));
}

#[test]
fn regla_6_el_medidor_penaliza_lo_que_debe() {
    let limpio = medidor::medir("El circo espera tu señal y la noche guarda silencio.", "");
    assert!(limpio.score >= 95, "S={}", limpio.score);

    let con_meta = medidor::medir(
        "Como IA, esto sigue. El circo espera tu señal y la noche guarda silencio.",
        "",
    );
    assert!(con_meta.meta >= 1 && con_meta.score <= limpio.score - 10);

    let con_larga = medidor::medir(
        "Esta frase se alarga sin control más y más hasta cruzar con creces el límite de las treinta y dos palabras que el contrato fija como máximo absoluto para cualquier frase del texto narrado.",
        "",
    );
    assert_eq!(con_larga.largas, 1);
    assert!(con_larga.score <= limpio.score - 4);
}

#[test]
fn regla_7_trigramas_detectan_reciclado() {
    let previo = "El pasillo huele a lona mojada y el foco roto gotea";
    let repetido = "El pasillo huele a lona mojada otra vez";
    let nuevo = "La taquilla marca una cifra nueva en el contador viejo";
    assert!(narrator::antirep::reciclado(repetido, previo) > 0.3);
    assert!(narrator::antirep::reciclado(nuevo, previo) <= 0.04);
}
