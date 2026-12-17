use crate::game::model::{Beat, Chapter, Mode, Run};
use crate::game::rng::Rng;

const ACTS: [&str; 3] = ["Entrada", "Función", "Salida"];

pub fn outline(run: &mut Run, chapters: usize) -> usize {
    let mut rng = run.rng("outline");
    let n = chapters.clamp(3, 24);
    run.outline.clear();
    for i in 0..n {
        let act = ACTS[(i * 3 / n).min(2)];
        let goal = match i * 3 / n {
            0 => format!(
                "Presentar {} y el precio de entrar",
                run.world.places.get(rng.range(run.world.places.len() as u32) as usize)
                    .cloned()
                    .unwrap_or_else(|| "la carpa".into())
            ),
            1 => format!("Tensar: {}", run.world.premise),
            _ => "Cobrar la deuda y dejar salida o trampa".to_string(),
        };
        run.outline.push(Beat {
            text: format!("[{act}] {goal}"),
            done: false,
        });
    }
    run.outline.len()
}

pub fn make_chapters(run: &mut Run) -> usize {
    if run.outline.is_empty() {
        outline(run, 8);
    }
    let outline = run.outline.clone();
    for (i, b) in outline.iter().enumerate() {
        run.chapters.push(Chapter {
            id: format!("c{}", i + 1),
            title: b.text.clone(),
            goal: b.text.clone(),
            status: "hueco".into(),
            target: 900,
            ..Default::default()
        });
    }
    run.chapters.len()
}

pub fn draft(run: &mut Run, chapter_id: &str) -> Option<String> {
    let idx = run.chapters.iter().position(|c| c.id == chapter_id)?;
    let mut rng = run.rng(&format!("draft:{chapter_id}"));
    let goal = run.chapters[idx].goal.clone();
    let place = run.world.places.get(rng.range(run.world.places.len().max(1) as u32) as usize)
        .cloned()
        .unwrap_or_else(|| "la carpa".into());

    let mut paras: Vec<String> = Vec::new();
    paras.push(format!(
        "La noche en que empezó todo, {} estaba en {}.",
        run.player, place
    ));

    let cast: Vec<String> = run.world.cast.iter().filter(|c| c.alive).map(|c| c.name.clone()).collect();
    for _ in 0..4 {
        let mut beats: Vec<String> = Vec::new();
        beats.push(rng.pick(&[
            "El aire olía a azúcar quemada.",
            "Las bombillas hacían ese ruido que hacen antes de fundirse.",
            "El suelo de ajedrez devolvía las pisadas con retraso.",
            "Alguien reía dos filas más allá y nadie se giraba.",
        ]).to_string());
        if let Some(who) = cast.get(rng.range(cast.len().max(1) as u32) as usize) {
            beats.push(format!(
                "{} dijo «{}» sin levantar la vista.",
                who,
                rng.pick(&[
                    "Esto ya lo hemos hecho",
                    "No te acostumbres",
                    "Falta gente",
                    "Págalo antes de salir",
                    "Aquí no se duerme",
                ])
            ));
        }
        beats.push(format!("Y {} seguía sin resolverse.", goal));
        paras.push(crate::game::prose::polish(&beats, &mut rng));
    }

    paras.push(format!(
        "Cuando terminó, nadie aplaudió. Eso, en el circo, es una respuesta."
    ));

    let text = paras.join("\n\n");
    let text = if run.chapters[idx].target < 400 {
        crate::game::prose::tighten(&text)
    } else {
        text
    };

    run.chapters[idx].paragraphs = text
        .split("\n\n")
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    run.chapters[idx].status = "borrador".into();
    if let Some(b) = run.outline.get_mut(idx) {
        b.done = true;
    }
    run.touch();
    Some(text)
}

pub fn revise(run: &mut Run, chapter_id: &str, op: &str) -> Option<String> {
    let idx = run.chapters.iter().position(|c| c.id == chapter_id)?;
    let src = run.chapters[idx].paragraphs.join("\n\n");
    if src.trim().is_empty() {
        return None;
    }
    let mut rng = run.rng(&format!("rev:{chapter_id}:{op}"));
    let out = match op {
        "tighten" => crate::game::prose::tighten(&src),
        "expand" => crate::game::prose::expand(&src, &mut rng),
        "reframe" => crate::game::prose::reframe(&src, &mut rng),
        _ => crate::game::prose::polish(&crate::game::text::sentences(&src), &mut rng),
    };
    run.chapters[idx].paragraphs = out
        .split("\n\n")
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    run.chapters[idx].status = format!("revisado:{op}");
    run.touch();
    Some(out)
}

fn is_chapter_line(t: &str) -> bool {
    if t.len() > 80 {
        return false;
    }
    let low = t.to_lowercase();
    low.starts_with("capítulo")
        || low.starts_with("capitulo")
        || low.starts_with("chapter")
        || low.starts_with("prólogo")
        || low.starts_with("prologo")
        || low.starts_with("epílogo")
        || low.starts_with("epilogo")
}

/// Importa un manuscrito existente (texto plano o Markdown).
///
/// Divide por encabezados (`#`, `##`, «Capítulo N», «Prólogo», «Epílogo»).
/// Sin encabezados, agrupa los párrafos en capítulos de unos 900 palabras.
/// Los saltos de línea simples dentro de un párrafo se unen con espacios;
/// si el texto no tiene líneas en blanco, cada línea es un párrafo.
pub fn import_manuscript(run: &mut Run, text: &str) -> usize {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let line_mode = !normalized.split('\n').any(|l| l.trim().is_empty());

    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    let mut title = String::new();
    let mut paras: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut saw_heading = false;

    for line in normalized.split('\n') {
        let t = line.trim();
        if !t.is_empty() && (t.starts_with('#') || is_chapter_line(t)) {
            let done = buf.trim().to_string();
            if !done.is_empty() {
                paras.push(done);
            }
            buf.clear();
            if !title.is_empty() || !paras.is_empty() {
                sections.push((title.clone(), std::mem::take(&mut paras)));
            }
            title = t.trim_start_matches('#').trim().to_string();
            saw_heading = true;
            continue;
        }
        if t.is_empty() {
            let done = buf.trim().to_string();
            if !done.is_empty() {
                paras.push(done);
            }
            buf.clear();
        } else if line_mode {
            paras.push(t.to_string());
        } else {
            if !buf.is_empty() {
                buf.push(' ');
            }
            buf.push_str(t);
        }
    }
    let done = buf.trim().to_string();
    if !done.is_empty() {
        paras.push(done);
    }
    if !title.is_empty() || !paras.is_empty() {
        sections.push((title, paras));
    }

    if !saw_heading {
        let all: Vec<String> = sections
            .into_iter()
            .flat_map(|(_, p)| p)
            .collect();
        let mut sections: Vec<(String, Vec<String>)> = Vec::new();
        let mut cur: Vec<String> = Vec::new();
        let mut w = 0usize;
        let mut n = 0usize;
        for p in all {
            w += crate::game::text::words(&p);
            cur.push(p);
            if w >= 900 {
                n += 1;
                sections.push((format!("Capítulo {n}"), std::mem::take(&mut cur)));
                w = 0;
            }
        }
        if !cur.is_empty() {
            n += 1;
            sections.push((format!("Capítulo {n}"), cur));
        }
        return push_imported(run, sections);
    }

    push_imported(run, sections)
}

fn push_imported(run: &mut Run, sections: Vec<(String, Vec<String>)>) -> usize {
    let base = run.chapters.len();
    for (i, (t, paras)) in sections.into_iter().enumerate() {
        let title = if t.is_empty() {
            format!("Capítulo {}", base + i + 1)
        } else {
            t
        };
        let words: usize = paras.iter().map(|p| crate::game::text::words(p)).sum();
        run.chapters.push(Chapter {
            id: format!("c{}", run.chapters.len() + 1),
            title,
            goal: String::new(),
            paragraphs: paras,
            status: "importado".into(),
            target: words.max(300) as u32,
            ..Default::default()
        });
    }
    run.touch();
    run.chapters.len() - base
}

pub fn manuscript(run: &Run) -> String {
    let mut out = format!("# {}\n\n", run.title);
    for c in &run.chapters {
        out.push_str(&format!("## {}\n\n", c.title));
        for p in &c.paragraphs {
            out.push_str(p);
            out.push_str("\n\n");
        }
    }
    out
}

pub fn word_count(run: &Run) -> usize {
    run.chapters.iter().map(|c| c.words()).sum()
}

pub fn ensure_mode(run: &mut Run) {
    if run.mode == Mode::Play {
        run.mode = Mode::Play;
    }
}
