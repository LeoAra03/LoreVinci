use serde_json::{json, Value};

use lv_engine::game::model::{Mode, Run};

use crate::store::{App, Config};

pub fn get_config(a: &App) -> Result<Value, (u16, String)> {
    let c = a.cfg();
    Ok(json!({
        "model": c.model,
        "base_url": c.base_url,
        "has_key": !c.key.is_empty(),
    }))
}

pub fn post_config(a: &App, _: &str, body: &Value) -> Result<Value, (u16, String)> {
    let old = a.cfg();
    let c = Config {
        model: body["model"].as_str().unwrap_or(&old.model).to_string(),
        base_url: body["base_url"].as_str().unwrap_or(&old.base_url).to_string(),
        key: body["key"].as_str().unwrap_or(&old.key).to_string(),
    };
    a.set_cfg(c);
    get_config(a)
}

pub fn presets(_: &App, _: &str, _: &Value) -> Result<Value, (u16, String)> {
    Ok(json!(worldgen::presets::list()))
}

pub fn list(a: &App, _: &str, _: &Value) -> Result<Value, (u16, String)> {
    let items: Vec<Value> = a
        .list()
        .iter()
        .map(|r| {
            json!({
                "id": r.id, "title": r.title, "mode": r.mode, "world": r.world.title,
                "turn": r.turn, "updated": r.updated, "chapters": r.chapters.len(),
                "words": lv_engine::game::book::word_count(r), "living": r.living(),
            })
        })
        .collect();
    Ok(json!(items))
}

pub fn create(a: &App, _: &str, body: &Value) -> Result<Value, (u16, String)> {
    let mode = match body["mode"].as_str().unwrap_or("play") {
        "write" => Mode::Write,
        _ => Mode::Play,
    };
    let title = body["title"].as_str().unwrap_or("");
    let player = body["player"].as_str().unwrap_or("Tú");

    let run = if body["preset"].as_str().map(|p| !p.is_empty()).unwrap_or(false) {
        let id = body["preset"].as_str().unwrap_or("circo");
        worldgen::presets::build(id, Some(title).filter(|t| !t.is_empty()), player, mode)
    } else {
        Some(worldgen::presets::empty_world(
            title,
            body["premise"].as_str().unwrap_or("un lugar que no debería existir"),
            player,
            mode,
        ))
    };

    let mut run = run.ok_or((400, "preset desconocido".to_string()))?;
    if mode == Mode::Write {
        lv_engine::game::book::outline(&mut run, 8);
        lv_engine::game::book::make_chapters(&mut run);
    } else {
        run.log_entry("host", "El Presentador", &run.host_line.clone(), "host");
    }
    a.save(&run);
    Ok(json!({ "id": run.id }))
}

/// Importa un manuscrito existente (texto plano o Markdown) como proyecto de Estudio.
pub fn import(a: &App, _: &str, body: &Value) -> Result<Value, (u16, String)> {
    let text = body["text"].as_str().unwrap_or("").trim().to_string();
    if text.is_empty() {
        return Err((400, "manuscrito vacío".to_string()));
    }
    let title = body["title"].as_str().unwrap_or("").trim().to_string();
    let title = if title.is_empty() {
        "Manuscrito importado".to_string()
    } else {
        title
    };
    let player = body["player"].as_str().unwrap_or("Tú");
    let mut run = worldgen::presets::empty_world(&title, "manuscrito importado", player, Mode::Write);
    let chapters = lv_engine::game::book::import_manuscript(&mut run, &text);
    a.save(&run);
    Ok(json!({
        "id": run.id,
        "chapters": chapters,
        "words": lv_engine::game::book::word_count(&run),
    }))
}

pub fn get(a: &App, id: &str) -> Result<Value, (u16, String)> {
    let run = a.load(id).ok_or((404, "no existe".to_string()))?;
    Ok(full(&run))
}

fn full(run: &Run) -> Value {
    json!({
        "id": run.id, "title": run.title, "player": run.player, "mode": run.mode,
        "turn": run.turn, "here": run.here, "mood": run.mood, "fails": run.fails,
        "closed": run.closed,
        "world": {
            "title": run.world.title, "premise": run.world.premise,
            "genre": run.world.genre, "palette": run.world.palette,
            "laws": run.world.laws, "places": run.world.places,
            "clocks": run.world.clocks.iter().map(|c| json!({
                "key": c.key, "n": c.n, "max": c.max, "ratio": c.ratio()
            })).collect::<Vec<_>>(),
            "cast": run.world.cast.iter().map(|c| json!({
                "id": c.id, "name": c.name, "role": c.role, "onstage": c.onstage,
                "alive": c.alive, "ghost": c.ghost, "mood": c.emotion.label(),
                "trust": c.trust, "tension": c.tension, "portrait": c.portrait_seed(),
                "want": c.traits.want, "fear": c.traits.fear, "tic": c.traits.tic,
                "register": c.traits.register, "beliefs": c.beliefs.len(),
                "agenda": c.agenda.iter().enumerate().map(|(i, s)| json!({
                    "text": s.text, "done": i < c.step
                })).collect::<Vec<_>>(),
                "last": c.last_line,
            })).collect::<Vec<_>>(),
        },
        "facts": run.facts.iter().map(|f| json!({
            "id": f.id, "text": f.text, "weight": f.weight, "doubt": f.doubt
        })).collect::<Vec<_>>(),
        "log": run.log.iter().map(|e| json!({
            "role": e.role, "speaker": e.speaker, "text": e.text, "kind": e.kind
        })).collect::<Vec<_>>(),
        "outline": run.outline.iter().map(|b| json!({ "text": b.text, "done": b.done })).collect::<Vec<_>>(),
        "chapters": run.chapters.iter().map(|c| json!({
            "id": c.id, "title": c.title, "goal": c.goal, "status": c.status,
            "words": c.words(), "target": c.target, "paragraphs": c.paragraphs
        })).collect::<Vec<_>>(),
        "suggestions": lv_engine::game::scene::suggestions(run).into_iter()
            .map(|(t, r)| json!({ "text": t, "risk": r })).collect::<Vec<_>>(),
        "warnings": run.warnings,
        "words": lv_engine::game::book::word_count(run),
    })
}

pub fn delete(a: &App, id: &str) -> Result<Value, (u16, String)> {
    if a.delete(id) {
        Ok(json!({ "ok": true }))
    } else {
        Err((404, "no existe".into()))
    }
}

pub fn dice(a: &App, id: &str, body: &Value) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    let risk = body["risk"].as_str().unwrap_or("bold");
    let target = lv_engine::game::dice::target_for(&run, risk);
    let mut rng = run.rng("dice");
    let roll = lv_engine::game::dice::check(&mut rng, target);
    a.save(&run);
    Ok(json!({ "die": roll.die, "target": roll.dc, "band": roll.band, "line": roll.line() }))
}

pub fn npc(a: &App, id: &str, body: &Value) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    let npc = body["id"].as_str().unwrap_or("");
    if let Some(c) = run.world.mind_mut(npc) {
        c.onstage = !c.onstage;
    }
    a.save(&run);
    get(a, id)
}

pub fn advance(a: &App, id: &str) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    lv_engine::game::world::advance(&mut run);
    let ecos: Vec<String> = run
        .world
        .events
        .iter()
        .rev()
        .take(3)
        .map(|e| e.text.clone())
        .collect();
    a.save(&run);
    Ok(json!({ "ecos": ecos }))
}

pub fn outline(a: &App, id: &str, body: &Value) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    let n = body["n"].as_u64().unwrap_or(8) as usize;
    lv_engine::game::book::outline(&mut run, n);
    run.chapters.clear();
    lv_engine::game::book::make_chapters(&mut run);
    a.save(&run);
    get(a, id)
}

pub fn chapters(a: &App, id: &str) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    if run.chapters.is_empty() {
        lv_engine::game::book::make_chapters(&mut run);
    }
    a.save(&run);
    get(a, id)
}

pub fn chapter(a: &App, id: &str, body: &Value) -> Result<Value, (u16, String)> {
    let mut run = a.load(id).ok_or((404, "no existe".to_string()))?;
    let cid = body["id"].as_str().unwrap_or("").to_string();
    match body["op"].as_str().unwrap_or("draft") {
        "save" => {
            if let Some(c) = run.chapters.iter_mut().find(|c| c.id == cid) {
                c.paragraphs = body["paragraphs"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                c.status = "editado".into();
            }
        }
        "revise" => {
            lv_engine::game::book::revise(&mut run, &cid, body["op2"].as_str().unwrap_or("polish"));
        }
        _ => {
            lv_engine::game::book::draft(&mut run, &cid);
        }
    }
    a.save(&run);
    get(a, id)
}

pub fn export(a: &App, id: &str, fmt: &str) -> Option<(String, Vec<u8>)> {
    let run = a.load(id)?;
    crate::export::bytes(&run, fmt)
}

// ---------- SSE: turno ----------

pub fn turn(a: &App, id: &str, body: &Value, emit: &mut dyn FnMut(&str, &Value)) {
    turn_with(a, id, body, emit);
}

pub fn turn_with(a: &App, id: &str, body: &Value, emit: &mut dyn FnMut(&str, &Value)) {
    let Some(mut run) = a.load(id) else {
        emit("error", &json!({ "error": "no existe" }));
        return;
    };

    let action = body["action"].as_str().unwrap_or("").to_string();
    let risk = body["risk"].as_str().unwrap_or("bold");

    run.turn += 1;
    run.log_entry("player", &run.player.clone(), &action, "act");

    let roll = if body["roll"].as_bool().unwrap_or(false) {
        let target = lv_engine::game::dice::target_for(&run, risk);
        let mut rng = run.rng("dice");
        Some(lv_engine::game::dice::check(&mut rng, target))
    } else {
        None
    };

    let turn = lv_engine::game::scene::compose(&mut run, &action, roll);

    // ecos del mundo antes de narrar (offscreen)
    lv_engine::game::world::advance(&mut run);

    let mut prose = turn.prose.clone();
    emit("draft", &json!({ "prose": turn.prose.clone() }));

    let cfg = a.cfg();
    if !cfg.model.is_empty() && !cfg.base_url.is_empty() && !cfg.key.is_empty() {
        let msgs = crate::prompts::narrator(&run, &action, turn.roll.as_ref());
        match crate::llm::stream(&cfg, &msgs, &mut |tok| emit("token", &json!({ "t": tok }))) {
            Ok(full) if full.split_whitespace().count() > 25 => {
                prose = full;
                emit("replace", &json!({ "prose": prose.clone() }));
            }
            _ => {}
        }
    }

    run.log_entry("narrator", "", &prose, "prose");
    lv_engine::game::canon::extract(&mut run, &prose);

    for m in &turn.moves {
        run.log_entry("npc", &run.world.mind(&m.npc).map(|c| c.name.clone()).unwrap_or_default(), &m.line, "line");
    }

    let death = lv_engine::game::death::check(&mut run);
    if let Some(e) = &death {
        emit("death", &json!({ "epitaph": e }));
    }

    run.mood = turn.mood.clone();
    run.warnings = turn.warnings.clone();
    run.touch();
    a.save(&run);

    emit(
        "state",
        &json!({
            "prose": prose,
            "mood": run.mood,
            "warnings": run.warnings,
            "death": death,
            "turn": run.turn,
            "suggestions": lv_engine::game::scene::suggestions(&run).into_iter()
                .map(|(t, r)| json!({ "text": t, "risk": r })).collect::<Vec<_>>(),
            "clocks": run.world.clocks.iter().map(|c| json!({
                "key": c.key, "n": c.n, "max": c.max, "ratio": c.ratio()
            })).collect::<Vec<_>>(),
            "cast": run.world.cast.iter().map(|c| json!({
                "id": c.id, "name": c.name, "alive": c.alive, "ghost": c.ghost,
                "mood": c.emotion.label(), "portrait": c.portrait_seed()
            })).collect::<Vec<_>>(),
            "full": full(&run),
        }),
    );
}
