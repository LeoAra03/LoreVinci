pub fn advance_all(world: &mut World, turn: u64) {
    if turn % 3 == 0 { world.clock("marea").tick(1); }
    if world.unattended_scenes() > 2 { world.clock("asedio").tick(1); }
    if world.clock("asedio").full() { world.force_breach(); }
    for id in world.offscreen() {
        if let Some(ev) = world.mind_mut(id).tick_offscreen(&mut world.rng) {
            if ev.impact >= 2 { world.open_echo(ev); }
        }
    }
}
