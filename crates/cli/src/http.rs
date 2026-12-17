use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use serde_json::{json, Value};

use crate::store::App;

pub struct Req {
    pub method: String,
    pub path: String,
    pub query: String,
    pub body: Vec<u8>,
}

pub type SseFn = fn(&App, &str, &Value, &mut dyn FnMut(&str, &Value));

enum Route {
    Static(&'static str, &'static str),
    Json(fn(&App, &str, &Value) -> Result<Value, (u16, String)>),
    Sse(SseFn),
    Download(fn(&App, &str) -> Option<(String, Vec<u8>)>),
}

pub fn serve(addr: &str, app: Arc<App>) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let app = app.clone();
                thread::spawn(move || {
                    let _ = handle(stream, &app);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn read_req(stream: &TcpStream) -> std::io::Result<Req> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut len = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 {
            break;
        }
        if h == "\r\n" || h == "\n" {
            break;
        }
        if let Some(v) = h.to_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }

    let mut body = vec![0u8; len.min(8 * 1024 * 1024)];
    if len > 0 {
        reader.read_exact(&mut body)?;
    }

    Ok(Req {
        method,
        path,
        query,
        body,
    })
}

fn route(req: &Req) -> Route {
    let p = req.path.trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    let segs: Vec<&str> = p.trim_start_matches('/').split('/').collect();

    match (req.method.as_str(), segs.as_slice()) {
        ("GET", ["api", "health"]) => Route::Json(|_, _, _| Ok(json!({ "ok": true }))),
        ("GET", ["api", "config"]) => Route::Json(|a, _, _| crate::api::get_config(a)),
        ("POST", ["api", "config"]) => Route::Json(crate::api::post_config),
        ("GET", ["api", "presets"]) => Route::Json(crate::api::presets),
        ("GET", ["api", "projects"]) => Route::Json(crate::api::list),
        ("POST", ["api", "projects"]) => Route::Json(crate::api::create),
        ("POST", ["api", "import"]) => Route::Json(crate::api::import),
        ("GET", ["api", "projects", _]) => Route::Json(|a, id, _| crate::api::get(a, id)),
        ("DELETE", ["api", "projects", _]) => Route::Json(|a, id, _| crate::api::delete(a, id)),
        ("POST", ["api", "projects", _, "turn"]) => Route::Sse(|a, id, body, emit| {
            crate::api::turn(a, id, body, emit);
        }),
        ("POST", ["api", "projects", _, "dice"]) => Route::Json(|a, id, b| crate::api::dice(a, id, b)),
        ("POST", ["api", "projects", _, "advance"]) => Route::Json(|a, id, _| crate::api::advance(a, id)),
        ("POST", ["api", "projects", _, "npc"]) => Route::Json(|a, id, b| crate::api::npc(a, id, b)),
        ("POST", ["api", "projects", _, "outline"]) => Route::Json(|a, id, b| crate::api::outline(a, id, b)),
        ("POST", ["api", "projects", _, "chapters"]) => Route::Json(|a, id, _| crate::api::chapters(a, id)),
        ("POST", ["api", "projects", _, "chapter"]) => Route::Json(|a, id, b| crate::api::chapter(a, id, b)),
        ("GET", ["api", "projects", _, "export"]) => Route::Download(|a, id| crate::api::export(a, id, "md")),
        ("GET", _) => match p {
            "/" | "/studio" | "/play" | "/codex" | "/guide" | "/import" => {
                Route::Static("text/html; charset=utf-8", crate::web::INDEX)
            }
            "/app.css" => Route::Static("text/css; charset=utf-8", crate::web::CSS),
            "/app.js" => Route::Static("text/javascript; charset=utf-8", crate::web::JS),
            _ => Route::Static("text/plain; charset=utf-8", "404"),
        },
        _ => Route::Static("text/plain; charset=utf-8", "404"),
    }
}

fn handle(mut stream: TcpStream, app: &App) -> std::io::Result<()> {
    let req = match read_req(&stream) {
        Ok(r) => r,
        Err(_) => return Ok(()),
    };

    match route(&req) {
        Route::Static(ctype, body) => {
            let code = if body == "404" { 404 } else { 200 };
            write_head(&mut stream, code, ctype, body.len())?;
            stream.write_all(body.as_bytes())
        }
        Route::Json(f) => {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let id = req
                .path
                .trim_start_matches('/')
                .split('/')
                .nth(2)
                .unwrap_or("")
                .to_string();
            match f(app, &id, &body) {
                Ok(v) => {
                    let s = v.to_string();
                    write_head(&mut stream, 200, "application/json", s.len())?;
                    stream.write_all(s.as_bytes())
                }
                Err((code, msg)) => {
                    let s = json!({ "error": msg }).to_string();
                    write_head(&mut stream, code, "application/json", s.len())?;
                    stream.write_all(s.as_bytes())
                }
            }
        }
        Route::Download(_f) => {
            let id = req.path.split('/').nth(3).unwrap_or("").to_string();
            let fmt = query_get(&req.query, "fmt").unwrap_or_else(|| "md".into());
            let (_, run_id) = (id.clone(), id);
            match crate::api::export(app, &run_id, &fmt) {
                Some((name, bytes)) => {
                    let head = format!(
                        "HTTP/1.1 200 X\r\nContent-Type: application/octet-stream\r\n\
                         Content-Disposition: attachment; filename=\"{name}\"\r\n\
                         x-filename: {name}\r\nContent-Length: {}\r\n\
                         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
                        bytes.len()
                    );
                    stream.write_all(head.as_bytes())?;
                    stream.write_all(&bytes)
                }
                None => {
                    write_head(&mut stream, 404, "text/plain", 7)?;
                    stream.write_all(b"missing")
                }
            }
        }
        Route::Sse(f) => {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            write_head(&mut stream, 200, "text/event-stream", 0)?;
            let mut emit = |ev: &str, data: &Value| {
                let _ = stream.write_all(format!("event: {ev}\ndata: {data}\n\n").as_bytes());
                let _ = stream.flush();
            };
            f(app, &req.path.split('/').nth(2).unwrap_or("").to_string(), &body, &mut emit);
            let _ = stream.write_all(b"event: done\ndata: {}\n\n");
            let _ = stream.flush();
            Ok(())
        }
    }
}

fn query_get(q: &str, key: &str) -> Option<String> {
    q.split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_string())
}

fn write_head(stream: &mut TcpStream, code: u16, ctype: &str, len: usize) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {code} X\r\nContent-Type: {ctype}\r\nContent-Length: {len}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(head.as_bytes())?;
    stream.flush()
}
