//! build / doctor / budget — la cadena de puertas sin Node.

use std::fs;
use std::path::{Path, PathBuf};

const COPY_DIRS: [&str; 5] = ["css", "js", "prompts", "seeds", "icons"];
const COPY_FILES: [&str; 3] = ["index.html", "sw.js", "manifest.webmanifest"];
const BUDGET_LIMIT: usize = 350 * 1024;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

pub fn build(root: &Path, out: &Path) -> std::io::Result<()> {
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out)?;
    for d in COPY_DIRS {
        let src = root.join(d);
        if src.is_dir() {
            copy_tree(&src, &out.join(d))?;
        }
    }
    for f in COPY_FILES {
        let src = root.join(f);
        if src.is_file() {
            fs::copy(&src, out.join(f))?;
        }
    }
    let mut files = Vec::new();
    walk(out, &mut files);
    let raw: usize = files.iter().filter_map(|f| fs::metadata(f).ok()).map(|m| m.len() as usize).sum();
    let gz = gzip_bound(raw);
    println!(
        "build: {} archivos · {:.1} KB · ~{:.1} KB gzip (cota)",
        files.len(),
        raw as f64 / 1024.0,
        gz as f64 / 1024.0
    );
    Ok(())
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let s = e.path();
        let d = dst.join(e.file_name());
        if s.is_dir() {
            copy_tree(&s, &d)?;
        } else {
            fs::copy(&s, &d)?;
        }
    }
    Ok(())
}

/// Cota superior del tamaño gzip (bloques DEFLATE sin comprimir): siempre
/// ≥ gzip real, por lo que la puerta es conservadora.
pub fn gzip_bound(n: usize) -> usize {
    let blocks = if n == 0 { 1 } else { (n + 65534) / 65535 };
    n + 5 * blocks + 18
}

pub fn doctor(root: &Path) -> Result<(), String> {
    let mut bad = 0usize;
    let mut check = |name: &str, ok: bool| {
        println!("{} {}", if ok { "ok  " } else { "FAIL" }, name);
        if !ok {
            bad += 1;
        }
    };

    check("sw.js existe", root.join("sw.js").is_file());
    check("manifest existe", root.join("manifest.webmanifest").is_file());
    let html = fs::read_to_string(root.join("index.html")).unwrap_or_default();
    check("index.html sin fuentes bloqueantes", !html.contains("fonts.googleapis"));
    check("roleplay.system.md presente", root.join("prompts/roleplay.system.md").is_file());
    check("semillas index", root.join("seeds/_index.json").is_file());

    if bad > 0 {
        Err(format!("{bad} comprobaciones fallidas"))
    } else {
        Ok(())
    }
}

pub fn budget(out: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    walk(out, &mut files);
    let mut raw = 0usize;
    for f in &files {
        if let Some(ext) = f.extension().and_then(|e| e.to_str()) {
            if matches!(ext, "js" | "css" | "html") {
                raw += fs::metadata(f).map(|m| m.len() as usize).unwrap_or(0);
            }
        }
    }
    let gz = gzip_bound(raw);
    println!(
        "bundle: {} B raw · ~{:.1} KB gzip (cota) / límite {} KB",
        raw,
        gz as f64 / 1024.0,
        BUDGET_LIMIT / 1024
    );
    if gz > BUDGET_LIMIT {
        return Err("PRESUPUESTO EXCEDIDO".to_string());
    }
    Ok(())
}

/// Pruebas del núcleo en proceso: salida rápida para `lv test`.
pub fn self_test() -> Result<(), String> {
    use lv_engine::*;

    let mut fails = 0usize;
    let mut t = |name: &str, ok: bool| {
        println!("{} {}", if ok { "ok  " } else { "FAIL" }, name);
        if !ok {
            fails += 1;
        }
    };

    t("d100 determinista", d100("x") == 60 && d100("x") == d100("x"));
    t("bandas", lv_engine::Bands::label(1) == "pifia" && lv_engine::Bands::label(100) == "crítico");
    t("objetivo baja con letalidad", difficulty_for(5) < difficulty_for(1));
    let mut run = lv_engine::RunStats { lethality: 3, fails: 0, deaths: 0, streak: 0 };
    for _ in 0..3 {
        adapt(&mut run, false);
    }
    t("tres fallos matan", run.deaths == 1);
    let tpl = template_turn("soak", 5, Some("acción 5"), None);
    t("plantilla con beats y gancho", tpl.matches("\n\n").count() >= 5 && tpl.len() > 200);
    let m = measure("Como IA, esto sigue. ¿Continúo?", &[]);
    t("antirepetición detecta meta", m.violations.iter().any(|v| v == "meta"));
    let e = epitaph(None, 12, &[]);
    let w = e.split_whitespace().count();
    t("epílogo 110–130 palabras", (110..=130).contains(&w));

    if fails > 0 {
        Err(format!("{fails} pruebas fallidas"))
    } else {
        println!("motor: todo en orden");
        Ok(())
    }
}
