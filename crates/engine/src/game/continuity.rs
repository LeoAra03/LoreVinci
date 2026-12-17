use crate::game::model::Run;

pub fn check(run: &Run, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let low = text.to_lowercase();

    for c in &run.world.cast {
        if c.ghost && !c.alive && low.contains(&c.name.to_lowercase()) && !low.contains("recuerdo")
        {
            out.push(format!("{} está muerto; habla solo como memoria.", c.name));
        }
    }

    for c in &run.world.clocks {
        if c.full() && !low.contains(&c.key) {
            out.push(format!("El reloj «{}» está lleno y no se nota.", c.key));
        }
    }

    let m = crate::game::anti_repeat::measure(text);
    if m.meta > 0 {
        out.push("Hay muletillas de modelo en el texto.".into());
    }
    if m.max_open_repeat > 2 {
        out.push("Demasiadas frases empiezan igual.".into());
    }

    out
}
