mod api;
mod export;
mod http;
mod llm;
mod prompts;
mod setup;
mod store;
mod web;

use std::process::Command;
use std::sync::Arc;

use store::App;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("gift");

    let port = args
        .iter()
        .position(|a| a == "--port")
        .and_then(|i| args.get(i + 1))
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(7777);

    let app = Arc::new(App::boot());

    match cmd {
        "serve" | "gift" => {
            let addr = format!("127.0.0.1:{port}");
            println!("\n  LoreVinci — El Circo Digital");
            println!("  http://{addr}\n");
            println!("  Estudio:  http://{addr}/studio");
            println!("  Función:  http://{addr}/play");
            println!("  Ctrl+C para bajar el telón.\n");
            if cmd == "gift" {
                open_browser(&format!("http://{addr}"));
            }
            if let Err(e) = http::serve(&addr, app) {
                eprintln!("No se pudo abrir el puerto: {e}");
            }
        }
        "doctor" => {
            let cfg = app.cfg();
            let st = setup::status();
            println!("datos:      {}", app.root.display());
            println!("modelo:     {}", if cfg.model.is_empty() { "(plantilla)" } else { &cfg.model });
            println!("base:       {}", cfg.base_url);
            println!("clave:      {}", if cfg.key.is_empty() { "sin clave" } else { "configurada" });
            println!("proyectos:  {}", app.list().len());
            println!("curl:       {}", if has_curl() { "ok" } else { "ausente (modo plantilla)" });
            println!("instalado:  {}", if st.installed { "sí" } else { "no" });
            println!("accesos:    {}", if st.shortcuts { "sí" } else { "no" });
        }
        "setup" => {
            let no_shortcut = args.iter().any(|a| a == "--no-shortcut");
            match setup::setup(no_shortcut) {
                Ok(notes) => {
                    println!("\n  LoreVinci instalado.\n");
                    for n in notes {
                        println!("  {n}");
                    }
                    println!("\n  Para desinstalar sin dejar rastro: lv uninstall");
                    println!("  Conservando los datos:              lv uninstall --keep-data\n");
                }
                Err(e) => {
                    eprintln!("no se pudo instalar: {e}");
                    std::process::exit(1);
                }
            }
        }
        "uninstall" => {
            let keep_data = args.iter().any(|a| a == "--keep-data");
            match setup::uninstall(keep_data) {
                Ok(notes) => {
                    println!("\n  LoreVinci desinstalado.\n");
                    for n in notes {
                        println!("  {n}");
                    }
                    println!();
                }
                Err(e) => {
                    eprintln!("no se pudo desinstalar: {e}");
                    std::process::exit(1);
                }
            }
        }
        "import" => {
            let file = args.get(1).cloned().unwrap_or_default();
            if file.is_empty() {
                eprintln!("uso: lv import <archivo.md|txt> [título]");
                std::process::exit(1);
            }
            let title = args.get(2).cloned().unwrap_or_else(|| {
                std::path::Path::new(&file)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Manuscrito".into())
            });
            let text = match std::fs::read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("no se pudo leer {file}: {e}");
                    std::process::exit(1);
                }
            };
            let mut run = worldgen::presets::empty_world(&title, "manuscrito importado", "Tú", lv_engine::game::model::Mode::Write);
            let n = lv_engine::game::book::import_manuscript(&mut run, &text);
            let words = lv_engine::game::book::word_count(&run);
            if app.save(&run) {
                println!("importado: {} — {n} capítulos, {words} palabras", run.id);
                println!("ábrelo con: cargo run --release -p lv -- gift  →  Estudio");
            } else {
                eprintln!("no se pudo guardar el proyecto");
                std::process::exit(1);
            }
        }
        "export" => {
            let id = args.get(1).cloned().unwrap_or_default();
            let fmt = args.get(2).cloned().unwrap_or_else(|| "md".into());
            match app.load(&id) {
                Some(run) => match export::bytes(&run, &fmt) {
                    Some((name, bytes)) => {
                        let path = app.root.join(name);
                        let _ = std::fs::write(&path, bytes);
                        println!("escrito: {}", path.display());
                    }
                    None => eprintln!("formato desconocido"),
                },
                None => eprintln!("no existe la obra {id}"),
            }
        }
        "version" => println!("lorevinci 4.0.0"),
        other => println!(
            "orden desconocida: {other} (serve|gift|doctor|setup|uninstall|import|export|version)"
        ),
    }
}

fn has_curl() -> bool {
    Command::new("curl").arg("--version").output().is_ok()
}

fn open_browser(url: &str) {
    let _ = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", url]).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
}
