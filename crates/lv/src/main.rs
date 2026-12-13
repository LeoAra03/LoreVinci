//! lv — LoreVinci en Rust. Un solo binario, cero dependencias.
//!
//! `lv serve`     · servidor estático SPA (reemplaza a vite/npm run dev)
//! `lv build`     · copia el árbol web a dist/
//! `lv doctor`    · diagnóstico de ficheros
//! `lv budget`    · presupuesto de bundle
//! `lv test`      · pruebas del núcleo del motor en proceso
//! `lv seed`      · regenera la semilla de una obra (curl)
//! `lv provision` · crea cuentas de correo (curl)
//! `lv health`    · purga claves muertas (curl)

mod json;
mod ops;
mod server;
mod supply;

use std::path::PathBuf;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    let cmd = args.first().map(String::as_str).unwrap_or("serve");
    match cmd {
        "serve" => {
            let port = flag(args, "--port")
                .and_then(|v| v.parse().ok())
                .or_else(|| std::env::var("PORT").ok().and_then(|v| v.parse().ok()))
                .unwrap_or(8080);
            let host = flag(args, "--host").unwrap_or_else(|| "0.0.0.0".to_string());
            let root = PathBuf::from(flag(args, "--root").unwrap_or_else(|| ".".to_string()));
            server::serve(root, &host, port).map_err(|e| format!("servidor: {e}"))
        }
        "build" => {
            let root = PathBuf::from(flag(args, "--root").unwrap_or_else(|| ".".to_string()));
            let out = PathBuf::from(flag(args, "--out").unwrap_or_else(|| "dist".to_string()));
            ops::build(&root, &out).map_err(|e| format!("build: {e}"))
        }
        "doctor" => {
            let root = PathBuf::from(flag(args, "--root").unwrap_or_else(|| ".".to_string()));
            ops::doctor(&root)
        }
        "budget" => {
            let out = PathBuf::from(flag(args, "--out").unwrap_or_else(|| "dist".to_string()));
            ops::budget(&out)
        }
        "test" => ops::self_test(),
        "seed" => {
            let work = args.get(1).ok_or("uso: lv seed <obra> <clave>")?;
            let key = args.get(2).ok_or("uso: lv seed <obra> <clave>")?;
            supply::seed(work, key)
        }
        "provision" => {
            let n: usize = args
                .get(1)
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);
            supply::provision(n)
        }
        "health" => {
            let file = flag(args, "--file").unwrap_or_else(|| "keyring.json".to_string());
            supply::health(&file)
        }
        "--version" | "-V" | "version" => {
            println!("lv {VERSION}");
            Ok(())
        }
        _ => {
            println!("lv {VERSION} — LoreVinci en Rust\n");
            println!("uso: lv <comando> [opciones]\n");
            println!("  serve [--port N] [--host H] [--root DIR]   servidor estático (defecto: 0.0.0.0:8080)");
            println!("  build [--root DIR] [--out DIR]             copia el árbol web a dist/");
            println!("  doctor                                     diagnóstico de ficheros");
            println!("  budget [--out DIR]                         presupuesto de bundle");
            println!("  test                                       pruebas del motor en proceso");
            println!("  seed <obra> <clave>                        regenera semilla (OpenRouter)");
            println!("  provision [N]                              crea cuentas de correo");
            println!("  health [--file keyring.json]               purga claves muertas");
            Ok(())
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}
