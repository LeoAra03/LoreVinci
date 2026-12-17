//! Los doce bancos de texto (Anexo B) y la blacklist de meta (Anexo H).
//!
//! Corpus estático en `assets/banks/*.toml`, cargado una vez. Mínimos del
//! contrato: 240/120/200/120/90/100/60/80/70/60/90/80 entradas (1.290 en
//! total). Cada entrada es una frase natural de 6 a 22 palabras (§5.8); el
//! test de bancos lo verifica.

use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Deserialize)]
struct BancoArchivo {
    entries: Vec<String>,
}

fn parsear(texto: &'static str) -> Vec<String> {
    toml::from_str::<BancoArchivo>(texto)
        .expect("banco TOML ilegible")
        .entries
}

macro_rules! banco {
    ($nombre:ident, $archivo:expr) => {
        pub static $nombre: LazyLock<Vec<String>> = LazyLock::new(|| parsear(include_str!($archivo)));
    };
}

banco!(APERTURAS, "../assets/banks/aperturas.toml");
banco!(AMBIENTE, "../assets/banks/ambiente.toml");
banco!(ACCIONES, "../assets/banks/acciones.toml");
banco!(REACCIONES, "../assets/banks/reacciones.toml");
banco!(DIALOGOS, "../assets/banks/dialogos.toml");
banco!(VOCES, "../assets/banks/voces.toml");
banco!(CONSECUENCIAS, "../assets/banks/consecuencias.toml");
banco!(COSTES, "../assets/banks/costes.toml");
banco!(DESASTRES, "../assets/banks/desastres.toml");
banco!(GESTAS, "../assets/banks/gestas.toml");
banco!(GANCHOS, "../assets/banks/ganchos.toml");
banco!(TRANSICIONES, "../assets/banks/transiciones.toml");

/// Blacklist de meta (Anexo H): 140 frases que nunca deben aparecer.
pub static BLACKLIST_META: LazyLock<Vec<String>> =
    LazyLock::new(|| parsear(include_str!("../assets/banks/meta_blacklist.toml")));

/// Los doce bancos con su mínimo contractual, en orden.
pub const MINIMOS: [(&'static str, usize); 12] = [
    ("aperturas", 240),
    ("acciones", 120),
    ("ambiente", 200),
    ("reacciones", 120),
    ("dialogos", 100),
    ("voces", 90),
    ("consecuencias", 80),
    ("costes", 70),
    ("desastres", 60),
    ("gestas", 60),
    ("ganchos", 90),
    ("transiciones", 80),
];

/// Todas las cargas, para los tests de mínimo.
pub fn cargados() -> [(&'static str, &'static [String]); 12] {
    [
        ("aperturas", &APERTURAS),
        ("acciones", &ACCIONES),
        ("ambiente", &AMBIENTE),
        ("reacciones", &REACCIONES),
        ("dialogos", &DIALOGOS),
        ("voces", &VOCES),
        ("consecuencias", &CONSECUENCIAS),
        ("costes", &COSTES),
        ("desastres", &DESASTRES),
        ("gestas", &GESTAS),
        ("ganchos", &GANCHOS),
        ("transiciones", &TRANSICIONES),
    ]
}

/// Palabras de una frase (separación por espacios).
pub fn palabras(frase: &str) -> usize {
    frase.split_whitespace().count()
}
