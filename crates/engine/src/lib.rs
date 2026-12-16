//! lv-engine — núcleo determinista de LoreVinci.
//!
//! Port bit-idéntico del motor JS (`js/lib/rng.js`, `js/engine/dice.js`,
//! `js/antiRepeat.js`, `js/engine/arcs.js`, `js/net/adapters/template.js`,
//! `js/engine/death.js`). Sin dependencias, sin red, sin asignaciones
//! innecesarias: corre igual en una máquina de gama baja que en un servidor.

pub mod anti_repeat;
pub mod arcs;
pub mod canon;
pub mod death;
pub mod dice;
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
