//! Port funcional de `js/engine/memory.js`: cadencia L0–L3 y ventana literal.

pub const CADENCE_L1: u64 = 6;
pub const CADENCE_L2: u64 = 18;

#[derive(Debug, Clone)]
pub struct Message {
    pub k: String,
    pub role: String,
    pub text: String,
}

/// pushL0: mantiene solo los últimos 10 mensajes literales.
pub fn push_l0(window: &mut Vec<Message>, k: &str, role: &str, text: &str) {
    window.push(Message { k: k.to_string(), role: role.to_string(), text: text.to_string() });
    window.sort_by(|a, b| a.k.cmp(&b.k));
    let excess = window.len().saturating_sub(10);
    if excess > 0 {
        window.drain(0..excess);
    }
}

pub fn due_l1(turn: u64) -> bool {
    turn > 0 && turn % CADENCE_L1 == 0
}

pub fn due_l2(turn: u64) -> bool {
    turn > 0 && turn % CADENCE_L2 == 0
}
