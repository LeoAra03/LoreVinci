//! Servidor estático SPA: HTTP/1.1 mínimo, hilo por conexión, cero dependencias.
//! Diseñado para máquinas de gama baja: memoria plana, sin cachés enormes,
//! sin bucles de trabajo. Sirve el árbol web con fallback a index.html.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

pub fn serve(root: PathBuf, host: &str, port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind((host, port))?;
    let root = root.canonicalize().unwrap_or(root);
    eprintln!("LoreVinci listo → http://{}:{}/  (raíz: {})", host, port, root.display());
    eprintln!("sin cuenta, sin claves: la primera partida corre en plantilla");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            let root = root.clone();
            thread::spawn(move || {
                let _ = handle(s, &root);
            });
        }
    }
    Ok(())
}

fn handle(stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut stream = stream;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    if request_line.is_empty() {
        return Ok(());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();

    // cabeceras hasta línea vacía (con tope)
    for _ in 0..100 {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
    }

    let response = if method != "GET" && method != "HEAD" {
        build(405, "text/plain; charset=utf-8", b"metodo no permitido".to_vec(), "no-cache")
    } else {
        match resolve(root, &target) {
            Resolve::File(p) => match fs::read(&p) {
                Ok(body) => build(200, mime(&p), body, cache(&p)),
                Err(_) => build(500, "text/plain; charset=utf-8", b"error de lectura".to_vec(), "no-cache"),
            },
            Resolve::NotFound => build(404, "text/plain; charset=utf-8", b"no encontrado".to_vec(), "no-cache"),
            Resolve::Forbidden => build(403, "text/plain; charset=utf-8", b"prohibido".to_vec(), "no-cache"),
        }
    };

    let head_only = method == "HEAD";
    stream.write_all(&render(&response, head_only))?;
    stream.flush()
}

struct Resp {
    status: u16,
    ctype: &'static str,
    body: Vec<u8>,
    cache: &'static str,
}

fn build(status: u16, ctype: &'static str, body: Vec<u8>, cache: &'static str) -> Resp {
    Resp { status, ctype, body, cache }
}

fn render(r: &Resp, head_only: bool) -> Vec<u8> {
    let reason = match r.status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let mut out = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        r.status, reason, r.ctype, r.body.len(), r.cache
    )
    .into_bytes();
    if !head_only {
        out.extend_from_slice(&r.body);
    }
    out
}

enum Resolve {
    File(PathBuf),
    NotFound,
    Forbidden,
}

/// Decodifica %XX y desvía cualquier intento de escapar de la raíz.
fn resolve(root: &Path, target: &str) -> Resolve {
    let path = target.split('?').next().unwrap_or("/");
    let decoded = percent_decode(path);
    if decoded.contains('\0') {
        return Resolve::Forbidden;
    }
    for seg in decoded.split('/') {
        if seg == ".." || seg.contains('\\') {
            return Resolve::Forbidden;
        }
    }
    let rel = decoded.trim_start_matches('/');
    let candidate = root.join(rel);
    if candidate.is_file() {
        return Resolve::File(candidate);
    }
    let index = candidate.join("index.html");
    if candidate.is_dir() && index.is_file() {
        return Resolve::File(index);
    }
    // fallback SPA: sin extensión → index.html; con extensión → 404 real
    let last = decoded.rsplit('/').next().unwrap_or("");
    if !last.contains('.') {
        let app = root.join("index.html");
        if app.is_file() {
            return Resolve::File(app);
        }
    }
    Resolve::NotFound
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &s[i + 1..i + 3];
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn mime(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "txt" | "md" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn cache(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "ico" | "woff2" => "public, max-age=86400",
        _ => "no-cache",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_basico() {
        assert_eq!(percent_decode("/a%20b/c"), "/a b/c");
        assert_eq!(percent_decode("/se%C3%B1al"), "/señal");
    }

    #[test]
    fn resolve_rechaza_traversal() {
        let root = std::env::temp_dir();
        assert!(matches!(resolve(&root, "/../etc/passwd"), Resolve::Forbidden));
        assert!(matches!(resolve(&root, "/a/../../b"), Resolve::Forbidden));
        assert!(matches!(resolve(&root, "/x%00y"), Resolve::Forbidden));
    }

    #[test]
    fn mime_conocidos() {
        assert!(mime(Path::new("a.html")).starts_with("text/html"));
        assert_eq!(mime(Path::new("a.webmanifest")), "application/manifest+json");
        assert_eq!(mime(Path::new("a.jpg")), "image/jpeg");
    }

    #[test]
    fn render_head_omite_cuerpo() {
        let r = build(200, "text/plain", b"hola".to_vec(), "no-cache");
        let full = render(&r, false);
        let head = render(&r, true);
        assert!(full.len() > head.len());
        assert_eq!(full.len() - head.len(), 4);
    }
}
