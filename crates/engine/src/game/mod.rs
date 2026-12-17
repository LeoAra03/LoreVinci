//! Capa de juego de LoreVinci.
//!
//! Migración de `lv-core` (§4): modelo, mente, escena, mundo, canon, muerte y
//! libro viven aquí, sobre los primitivos deterministas del crate. A esto se
//! suman las piezas nuevas del encargo §5: `dice` (motor de dados con bandas
//! por margen, §5.2) y `turn` (bucle de turno y superficie del motor,
//! Anexo D + §5.7).
//!
//! La raíz del crate conserva la capa de paridad con el motor JS (fixtures),
//! intacta; esta capa de juego no la toca. Sin I/O: todo ocurre sobre
//! `&mut Run` y el `Rng` inyectado; los efectos viven en la capa de comandos.

pub mod anti_repeat;
pub mod book;
pub mod canon;
pub mod continuity;
pub mod death;
pub mod dice;
pub mod mind;
pub mod model;
pub mod prose;
pub mod rng;
pub mod scene;
pub mod text;
pub mod turn;
pub mod vn;
pub mod world;

pub use model::*;

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
