//! lv-engine — núcleo determinista de LoreVinci.
//!
//! Port bit-idéntico del motor JS (`js/lib/rng.js`, `js/engine/dice.js`,
//! `js/antiRepeat.js`, `js/engine/arcs.js`, `js/net/adapters/template.js`,
//! `js/engine/death.js`). Sin I/O, sin red: corre igual en una máquina de
//! gama baja que en un servidor. Los módulos de la raíz son la capa de
//! paridad con las fixtures de JS (no se tocan); la capa de juego del
//! encargo §5 vive en `game` (modelo, mente, escena, dados por margen,
//! bucle de turno).

pub mod anti_repeat;
pub mod arcs;
pub mod canon;
pub mod death;
pub mod dice;
pub mod game;
pub mod memory;
pub mod rng;
pub mod template;
pub mod text;

pub use anti_repeat::{measure, needs_regen, Measure};
pub use arcs::{act_for, is_act_close, label as act_label};
pub use death::epitaph;
pub use dice::{adapt, difficulty_for, render as render_roll, roll, Bands, Roll, RunStats};
pub use rng::{d100, pick, rng_from, Rng};
pub use template::template_turn;
