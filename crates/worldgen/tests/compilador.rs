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
        // Anexo K: diez facciones, seis conflictos (6×6), seis hitos.
        assert_eq!(c.facciones.len(), 10, "facciones de {}", t.id);
        assert_eq!(c.conflictos.len(), 6, "conflictos de {}", t.id);
        assert_eq!(c.hitos.len(), 6, "hitos de {}", t.id);
        assert_eq!(c.lugares.len(), 5, "lugares de {}", t.id);
        // Canon sellado y jugable.
        assert!(!canon::law(&c.run).is_empty(), "canon de {}", t.id);
        assert_eq!(c.run.world.cast.len(), 4, "elenco de {}", t.id);
        assert_eq!(c.run.world.places.len(), 5, "lugares en mundo de {}", t.id);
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
fn topico_desconocido_no_compila() {
    assert!(compilar("no-existe", None, "Probadora", "s").is_err());
}
