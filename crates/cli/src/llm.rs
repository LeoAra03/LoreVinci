use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::json;

use crate::store::Config;

pub fn stream(cfg: &Config, msgs: &[(String, String)], on: &mut dyn FnMut(&str)) -> Result<String, String> {
    let url = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
    let body = json!({
        "model": cfg.model,
        "stream": true,
        "temperature": 0.9,
        "messages": msgs.iter().map(|(r, c)| json!({ "role": r, "content": c })).collect::<Vec<_>>(),
    });

    let mut child = Command::new("curl")
        .args([
            "-sS", "-N", "--max-time", "180",
            "-H", "Content-Type: application/json",
            "-H", &format!("Authorization: Bearer {}", cfg.key),
            "-X", "POST", &url,
            "--data-binary", "@-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
    }

    let stdout = child.stdout.take().ok_or("sin salida")?;
    let mut out = String::new();

    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        let Some(data) = line.strip_prefix("data: ") else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else {
            continue;
        };
        if let Some(t) = v["choices"][0]["delta"]["content"].as_str() {
            out.push_str(t);
            on(t);
        }
    }

    let _ = child.wait();
    if out.trim().is_empty() {
        Err("respuesta vacía".into())
    } else {
        Ok(out)
    }
}

pub fn complete(cfg: &Config, msgs: &[(String, String)]) -> Result<String, String> {
    stream(cfg, msgs, &mut |_| {})
}
