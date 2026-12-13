//! Port exacto de `js/engine/arcs.js`.

pub const ACTS: [&str; 5] = [
    "acto I — el encargo",
    "acto II — el precio",
    "acto III — la grieta",
    "acto IV — la noche larga",
    "acto V — lo que queda",
];

pub fn act_for(turn: u64) -> usize {
    ((turn / 24) as usize).min(4)
}

pub fn is_act_close(turn: u64) -> bool {
    turn > 0 && turn % 24 == 0
}

pub fn label(turn: u64) -> &'static str {
    ACTS[act_for(turn)]
}
