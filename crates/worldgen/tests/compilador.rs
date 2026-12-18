//! Pruebas del compilador de mundos (F4, Anexo K): los 20 tópicos
//! compilan sin red, son deterministas y quedan jugables.

use lv_engine::game::turn::{resolve, Intent, TurnInput};
use lv_engine::game::{canon, turn::EngineError};
use worldgen::{compilar, topic};

#[test]
fn veinte_topicos_compilan_y_son_jugables_en_tres_semillas_offline() {
    assert_eq!(topic::TOPICOS.len(), 20);
    for t in topic::TOPICOS {
        for seed in ["f4-a", "f4-b", "f4-c"] {
            let mut c = compilar(t.id, None, "Probadora", seed).unwrap_or_else(|e| {
                panic!("tópico {} con {seed} no compila: {:?}", t.id, e);
            });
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
            assert!(c.elenco.iter().all(|p| {
                c.facciones.iter().any(|f| f.id == p.faccion_id)
                    && p.agenda.iter().all(|a| !a.is_empty())
            }));
            assert!(c.relaciones.iter().all(|r| {
                c.elenco.iter().any(|p| p.id == r.a_id) && c.elenco.iter().any(|p| p.id == r.b_id)
            }));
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
                .all(|r| { r.destino_mar && r.puntos.last().is_some_and(|p| p.1 == 100) }));
            assert!(!c.run.world.laws.is_empty(), "leyes de {}", t.id);
            assert!(c.mapa_svg.starts_with("<svg") && c.mapa_svg.ends_with("</svg>"));
            assert!(!c.mapa_svg.contains("script"));
            assert_eq!(c.fuentes.estado, worldgen::research::Estado::SinFuentes);
            let input = TurnInput {
                intent: Intent::Exploration,
                raw: "seguir el cauce hasta el asentamiento".into(),
                target: None,
                declared_combo: None,
            };
            let result = resolve(&mut c.run, &input)
                .unwrap_or_else(|e| panic!("tópico {} con {seed} no es jugable: {e:?}", t.id));
            assert!(!result.beats.is_empty(), "{} debe producir escena", t.id);
        }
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
fn invariantes_cruzadas_se_mantienen_en_96_semillas() {
    use std::collections::HashSet;
    for index in 0..96 {
        let seed = format!("coherence-{index}");
        let world = compilar("isla-cartas", None, "Probadora", &seed)
            .unwrap_or_else(|error| panic!("semilla {seed}: {error:?}"));
        let ids: HashSet<&str> = world
            .lugares
            .iter()
            .map(|place| place.id.as_str())
            .collect();
        let coordinates: HashSet<(u32, u32)> = world
            .lugares
            .iter()
            .map(|place| (place.x, place.y))
            .collect();
        assert_eq!(
            ids.len(),
            world.lugares.len(),
            "IDs geográficos duplicados en {seed}"
        );
        assert_eq!(
            coordinates.len(),
            world.lugares.len(),
            "coordenadas duplicadas en {seed}"
        );
        assert!(world
            .lugares
            .iter()
            .all(|place| place.x <= 100 && place.y <= 100));
        assert!(
            world.rios.iter().all(|river| {
                river.destino_mar
                    && ids.contains(river.origen_id.as_str())
                    && river.puntos.first().is_some_and(|point| {
                        world.lugares.iter().any(|place| {
                            place.id == river.origen_id && (place.x, place.y) == *point
                        })
                    })
                    && river.puntos.last().is_some_and(|point| point.1 == 100)
            }),
            "trazado fluvial inconsistente en {seed}"
        );
        assert!(world
            .hitos
            .windows(2)
            .all(|pair| pair[0].anio <= pair[1].anio));
        assert!(world
            .hitos
            .iter()
            .all(|event| event.texto.contains("tras una disputa por")));
        assert!(world.elenco.iter().all(|person| world
            .facciones
            .iter()
            .any(|faction| faction.id == person.faccion_id)));
        assert!(world.relaciones.iter().all(|link| {
            world.elenco.iter().any(|person| person.id == link.a_id)
                && world.elenco.iter().any(|person| person.id == link.b_id)
        }));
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
