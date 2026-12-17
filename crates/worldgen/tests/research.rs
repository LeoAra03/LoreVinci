//! Pruebas de la wiki local (Anexo L): caché de 30 días y `sin_fuentes`
//! cuando no hay corpus ni caché vigente. Sin red, siempre.

use worldgen::research::{self, Cache, Estado, TTL_30_DIAS};

#[test]
fn sin_corpus_sin_fuentes() {
    let cache = Cache::nueva();
    let f = research::wiki("mercado de recuerdos", &cache, 10_000);
    assert_eq!(f.estado, Estado::SinFuentes);
    assert!(f.entradas.is_empty());
}

#[test]
fn cache_de_treinta_dias() {
    let mut cache = Cache::nueva();
    cache.guardar("mercado de recuerdos", 10_000, vec!["una entrada".into()]);
    let f = research::wiki("mercado de recuerdos", &cache, 10_000 + TTL_30_DIAS / 2);
    assert!(matches!(f.estado, Estado::Cacheada { .. }));
    assert_eq!(f.entradas.len(), 1);
    // Pasados los 30 días, vuelve a `sin_fuentes`.
    let f = research::wiki("mercado de recuerdos", &cache, 10_000 + TTL_30_DIAS + 1);
    assert_eq!(f.estado, Estado::SinFuentes);
}
