use crate::game::model::Run;
use crate::game::rng::Rng;

pub fn advance(run: &mut Run) {
    let mut rng = run.rng("world");
    if run.turn % 3 == 0 {
        run.world.clock("marea").tick(1);
    }
    if run.onstage().len() < 2 {
        run.world.clock("asedio").tick(1);
    }

    let place = run.here.clone();
    let offs = run.world.offscreen();
    for id in offs {
        if let Some(c) = run.world.mind_mut(&id) {
            if let Some(ev) = crate::game::mind::tick_offscreen(c, &mut rng) {
                let name = c.name.clone();
                let impact = if rng.chance(0.25) { 3 } else { 1 };
                run.world.push_event(&place, &ev, impact, &name);
            }
        }
    }

    if run.world.clock("asedio").full() {
        run.world.clock("asedio").n = 0;
        let place = run.here.clone();
        run.world
            .push_event(&place, "Algo empuja la lona desde fuera.", 3, "mundo");
    }
}

pub fn pressure(run: &Run) -> u32 {
    let clocks: u32 = run
        .world
        .clocks
        .iter()
        .map(|c| (c.ratio() * 10.0) as u32)
        .sum();
    clocks + (run.turn / 8) as u32 + run.fails as u32 * 4
}
