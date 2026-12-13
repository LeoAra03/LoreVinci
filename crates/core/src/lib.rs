pub mod anti_repeat;
pub mod book;
pub mod canon;
pub mod continuity;
pub mod death;
pub mod dice;
pub mod mind;
pub mod model;
pub mod presets;
pub mod prose;
pub mod rng;
pub mod scene;
pub mod text;
pub mod vn;
pub mod world;

pub use model::*;

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
