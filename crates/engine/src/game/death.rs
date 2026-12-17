use crate::game::model::{Character, Emotion, Run};

const EPITAPHS: [&str; 5] = [
    "Se lo llevó la pista, con permiso de todos.",
    "Quedó su sitio marcado con tiza.",
    "El aplauso le llegó tarde.",
    "Nadie supo decir su nombre completo después.",
    "La carpa se lo tragó sin hacer ruido.",
];

pub fn check(run: &mut Run) -> Option<String> {
    if run.fails < 3 {
        return None;
    }
    let victim = run
        .world
        .cast
        .iter()
        .filter(|c| c.alive && c.onstage && !c.ghost)
        .min_by_key(|c| c.trust)
        .map(|c| c.id.clone());

    let id = match victim {
        Some(v) => v,
        None => return None,
    };
    run.fails = 0;
    Some(kill(run, &id, "la función"))
}

pub fn kill(run: &mut Run, id: &str, cause: &str) -> String {
    let idx = match run.world.cast.iter().position(|c| c.id == id) {
        Some(i) => i,
        None => return String::new(),
    };
    let name = run.world.cast[idx].name.clone();
    run.world.cast[idx].alive = false;
    run.world.cast[idx].ghost = true;
    run.world.cast[idx].onstage = true;
    run.world.cast[idx].emotion = Emotion::Grief;

    let epitaph = EPITAPHS[crate::game::rng::hash(&name) as usize % EPITAPHS.len()];
    let fact = format!("{name} murió por {cause}. {epitaph}");
    let _ = crate::game::canon::assert(run, &fact, 3, false);
    run.log_entry("mundo", &name, &format!("SALIDA POR LA TRAMPA. {epitaph}"), "death");
    run.world.push_event(&run.here.clone(), &format!("{name} cayó"), 3, "muerte");

    for c in run.world.cast.iter_mut() {
        if c.id != id {
            c.remember(&format!("{name} cayó en el turno {}.", run.turn));
        }
    }

    epitaph.to_string()
}

pub fn successor(run: &mut Run) -> Option<String> {
    let dead = run
        .world
        .cast
        .iter()
        .filter(|c| c.ghost && !c.alive)
        .max_by_key(|c| c.trust)
        .cloned()?;
    let mut rng = run.rng("sucesor");
    let name = format!("{} (segundo)", dead.name);
    let id = format!("{}-bis", dead.id);
    if run.world.mind(&id).is_some() {
        return None;
    }
    let mut c = Character {
        id,
        name: name.clone(),
        role: format!("{} heredero", dead.role),
        traits: dead.traits.clone(),
        onstage: true,
        alive: true,
        trust: 40,
        tension: 20,
        pitch: dead.pitch * 0.95,
        rate: dead.rate,
        ..Default::default()
    };
    c.traits.fear = dead.traits.fear.clone();
    c.traits.impulse = (dead.traits.impulse + 0.1).min(0.8);
    c.portrait = rng.next_u32() as u64;
    crate::game::mind::ensure_agenda(&mut c);
    c.remember(&format!("Hereda el sitio de {}.", dead.name));
    run.world.cast.push(c);
    run.log_entry("mundo", &name, "Entra por la puerta de servicio, con la misma cara.", "enter");
    Some(name)
}
