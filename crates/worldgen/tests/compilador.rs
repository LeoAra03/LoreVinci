//! Pruebas del compilador de mundos (F4, Anexo K): los 20 tópicos
//! compilan sin red, son deterministas y quedan jugables.

use lv_engine::game::turn::{resolve, Intent, TurnInput};
use lv_engine::game::{canon, turn::EngineError};
use worldgen::{compilar, topic};

#[test]
fn veinte_topicos_compilan_sin_red() {
    assert_eq!(topic::TOPICOS.len(), 20);
    for t in topic::TOPICOS {
        let c = compilar(t.id, None, "Probadora", "semilla-f4").unwrap_or_else(|e| {
            panic!("tópico {} no compila: {:?}", t.id, e);
        });
        // Anexo K: siete facciones, seis conflictos y seis hitos causales.
        assert!(
            (5..=9).contains(&c.facciones.len()),
            "facciones de {}",
            t.id
        );
        assert_eq!(c.conflictos.len(), 6, "conflictos de {}", t.id);
        assert_eq!(c.hitos.len(), 6, "hitos de {}", t.id);
        assert_eq!(c.lugares.len(), 8, "lugares de {}", t.id);
        assert_eq!(c.rios.len(), 2, "ríos de {}", t.id);
        assert_eq!(c.elenco.len(), 8, "elenco de {}", t.id);
        assert_eq!(c.relaciones.len(), 8, "relaciones de {}", t.id);
        assert!(c.conflictos.iter().filter(|g| g.activo).count() >= 2);
        assert!(c
            .elenco
            .iter()
            .all(|p| !p.faccion_id.is_empty() && p.agenda.iter().all(|a| !a.is_empty())));
        // Canon sellado y jugable.
        assert!(!canon::law(&c.run).is_empty(), "canon de {}", t.id);
        assert_eq!(c.run.world.cast.len(), 8, "elenco de {}", t.id);
        assert_eq!(c.run.world.places.len(), 8, "lugares en mundo de {}", t.id);
        assert!(c
            .run
            .world
            .events
            .iter()
            .all(|e| (200..=800).contains(&e.at)));
        assert!(c
            .rios
            .iter()
            .all(|r| r.destino_mar && r.puntos.last().is_some_and(|p| p.1 == 100)));
        assert!(!c.run.world.laws.is_empty(), "leyes de {}", t.id);
        // Mapa SVG determinista y sin scripts.
        assert!(c.mapa_svg.starts_with("<svg") && c.mapa_svg.ends_with("</svg>"));
        assert!(!c.mapa_svg.contains("script"));
        // Sin corpus ni caché: la wiki responde `sin_fuentes` (Anexo L).
        assert_eq!(c.fuentes.estado, worldgen::research::Estado::SinFuentes);
    }
}

#[test]
fn determinismo_misma_semilla_mismo_sellado() {
    let a = compilar("ciudad-martes", None, "Probadora", "semilla-b").unwrap();
    let b = compilar("ciudad-martes", None, "Probadora", "semilla-b").unwrap();
    assert_eq!(a.sellado, b.sellado);
    assert_eq!(a.run.world.title, b.run.world.title);
    assert_eq!(a.run.world.laws, b.run.world.laws);
    assert_eq!(a.run.world.places, b.run.world.places);
    assert_eq!(a.mapa_svg, b.mapa_svg);
    let otro = compilar("ciudad-martes", None, "Probadora", "semilla-c").unwrap();
    assert_ne!(a.sellado, otro.sellado);
}

#[test]
fn jugable_tres_turnos() {
    let mut c = compilar("taberna-derrotas", None, "Probadora", "semilla-d").unwrap();
    for i in 0..3 {
        let input = TurnInput {
            intent: Intent::Exploration,
            raw: format!("mirar alrededor {i}"),
            target: None,
            declared_combo: None,
        };
        let salida = resolve(&mut c.run, &input).unwrap_or_else(|e: EngineError| {
            panic!("turno {i} no resuelve: {e:?}");
        });
        assert!(!salida.beats.is_empty(), "turno {i} sin beats");
    }
}

#[test]
fn tres_semillas_fijas_reproducen_pipeline_completo() {
    for seed in ["f4-a", "f4-b", "f4-c"] {
        let a = compilar("isla-cartas", None, "Probadora", seed).unwrap();
        let b = compilar("isla-cartas", None, "Probadora", seed).unwrap();
        assert_eq!(a.sellado, b.sellado, "sellado para {seed}");
        assert_eq!(
            serde_json::to_vec(&a.run).unwrap(),
            serde_json::to_vec(&b.run).unwrap(),
            "Run serializado para {seed}"
        );
        assert_eq!(a.mapa_svg, b.mapa_svg, "mapa para {seed}");
        assert_eq!(a.hitos, b.hitos, "historia para {seed}");
        assert_eq!(a.facciones, b.facciones, "facciones para {seed}");
        assert_eq!(a.elenco, b.elenco, "elenco para {seed}");
    }
}

#[test]
fn topico_libre_se_clasifica_y_compila_sin_red() {
    let a = worldgen::compilar_tema(
        "Una ciudad medieval de fuego y agua",
        None,
        "Probadora",
        "semilla-libre",
    )
    .unwrap();
    let b = worldgen::compilar_tema(
        "Una ciudad medieval de fuego y agua",
        None,
        "Probadora",
        "semilla-libre",
    )
    .unwrap();
    assert_eq!(a.sellado, b.sellado);
    assert_eq!(a.mapa_svg, b.mapa_svg);
    assert_eq!(a.epoca, "medieval");
    assert_eq!(a.dominios, vec!["agua".to_string(), "fuego".to_string()]);
    assert!(a.run.world.premise.contains("ciudad medieval"));
    assert_eq!(a.fuentes.estado, worldgen::research::Estado::SinFuentes);
}

#[test]
fn topico_desconocido_no_compila() {
    assert!(compilar("no-existe", None, "Probadora", "s").is_err());
    assert!(worldgen::compilar_tema("   ", None, "Probadora", "s").is_err());
    assert_eq!(
        worldgen::compilar_tema(&"x".repeat(241), None, "Probadora", "s").err(),
        Some(worldgen::Error::EntradaDemasiadoLarga)
    );
}
