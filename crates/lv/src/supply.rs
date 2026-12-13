//! Herramientas de suministro (seed · provision · health).
//! El TLS lo delegamos en `curl` (presente en Linux, macOS y Windows 10+):
//! el binario sigue sin dependencias de compilación.

use crate::json::{self, Value};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const BASE_SYS: &str = "Eres el Narrador de LoreVinci. Escribes en segunda persona y presente.";
const OR_CHAT: &str = "https://openrouter.ai/api/v1/chat/completions";
const OR_MODEL: &str = "meta-llama/llama-3.3-70b-instruct:free";

fn curl(method: &str, url: &str, bearer: Option<&str>, body: Option<&str>) -> Result<(u16, String), String> {
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "--max-time", "90", "-X", method, "-w", "\n%{http_code}"]);
    cmd.arg("-H").arg("content-type: application/json");
    if let Some(k) = bearer {
        cmd.arg("-H").arg(format!("authorization: Bearer {k}"));
    }
    if body.is_some() {
        cmd.arg("--data-binary").arg("@-");
    }
    cmd.arg(url);
    cmd.stdin(if body.is_some() { Stdio::piped() } else { Stdio::null() });
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("no se pudo ejecutar curl: {e}"))?;
    if let (Some(b), Some(mut si)) = (body, child.stdin.take()) {
        si.write_all(b.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("curl falló: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (head, tail) = text.rsplit_once('\n').unwrap_or(("", "0"));
    let code = tail.trim().parse::<u16>().unwrap_or(0);
    Ok((code, head.to_string()))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn base36(mut n: u64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = Vec::new();
    while n > 0 {
        s.push(digits[(n % 36) as usize]);
        n /= 36;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

fn rand_hex() -> String {
    let mut n = now_ms() ^ (std::process::id() as u64) << 24;
    let mut s = String::new();
    for _ in 0..32 {
        n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s.push_str(&format!("{:x}", (n >> 33) & 0xf));
    }
    s
}

/// `lv seed <obra> <clave>` — regenera seeds/<obra>/0.json (la que carga la app).
pub fn seed(work: &str, key: &str) -> Result<(), String> {
    let prompt = fs::read_to_string("prompts/scene.boot.md")
        .map_err(|e| format!("prompts/scene.boot.md: {e}"))?;
    let exemplar = fs::read_to_string(format!("prompts/exemplars/{work}.md")).unwrap_or_default();

    let body = format!(
        "{{\"model\":\"{OR_MODEL}\",\"messages\":[\
{{\"role\":\"system\",\"content\":\"{}\"}},\
{{\"role\":\"system\",\"content\":\"{}\"}},\
{{\"role\":\"user\",\"content\":\"{}\"}}],\
\"temperature\":0.9,\"max_tokens\":700}}",
        json::escape(BASE_SYS),
        json::escape(&exemplar),
        json::escape(prompt.trim())
    );

    let (code, out) = curl("POST", OR_CHAT, Some(key), Some(&body))?;
    if code != 200 {
        return Err(format!("OpenRouter devolvió {code}"));
    }
    let v = json::parse(&out).map_err(|e| format!("respuesta inválida: {e}"))?;
    let scene = v
        .get(&["choices", "0", "message", "content"])
        .and_then(Value::as_str)
        .ok_or("sin contenido en la respuesta")?
        .trim()
        .to_string();

    let comp = (now_ms() % 6) as u8;
    let file = format!(
        "{{\n  \"lethality\": 3, \"comp\": {}, \"mood\": \"calma\",\n  \"scene\": \"{}\"\n}}\n",
        comp,
        json::escape(&scene)
    );
    fs::create_dir_all(format!("seeds/{work}")).map_err(|e| e.to_string())?;
    fs::write(format!("seeds/{work}/0.json"), file).map_err(|e| e.to_string())?;
    println!("semilla escrita: seeds/{work}/0.json");
    Ok(())
}

/// `lv health [--file keyring.json]` — probe de 1 token por clave; purga las muertas.
pub fn health(file: &str) -> Result<(), String> {
    let raw = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let v = json::parse(&raw).map_err(|e| e.to_string())?;
    let keys: Vec<String> = match &v {
        Value::Arr(items) => items
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        _ => return Err("keyring.json debe ser un array de claves".into()),
    };

    let probe_body = format!(
        "{{\"model\":\"{OR_MODEL}\",\"messages\":[{{\"role\":\"user\",\"content\":\"ok\"}}],\"max_tokens\":1}}"
    );
    let mut alive = Vec::new();
    for k in &keys {
        let ok = curl("POST", OR_CHAT, Some(k), Some(&probe_body))
            .map(|(code, _)| code == 200)
            .unwrap_or(false);
        println!("{} {}…", if ok { "viva " } else { "muerta" }, &k[..k.len().min(12)]);
        if ok {
            alive.push(k.clone());
        }
    }
    let mut out = String::from("[\n");
    for (i, k) in alive.iter().enumerate() {
        out.push_str(&format!("  \"{}\"{}\n", json::escape(k), if i + 1 < alive.len() { "," } else { "" }));
    }
    out.push_str("]\n");
    fs::write(file, out).map_err(|e| e.to_string())?;
    println!("quedan {}/{}", alive.len(), keys.len());
    Ok(())
}

/// `lv provision [N]` — cuentas de correo con ritmo humano; keys.pending.json.
pub fn provision(n: usize) -> Result<(), String> {
    let mut out = String::from("[\n");
    let mut saved = 0usize;
    for i in 0..n {
        match provision_one() {
            Ok((address, password)) => {
                if saved > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&format!(
                    "  {{\"address\": \"{}\", \"password\": \"{}\"}}",
                    json::escape(&address),
                    json::escape(&password)
                ));
                saved += 1;
                println!("[{}/{}] {}", i + 1, n, address);
            }
            Err(e) => println!("[{}/{}] fallo: {}", i + 1, n, e),
        }
        if i + 1 < n {
            let jitter = (now_ms() % 40_000) as u64;
            std::thread::sleep(std::time::Duration::from_millis(20_000 + jitter));
        }
    }
    out.push_str("\n]\n");
    fs::write("keys.pending.json", out).map_err(|e| e.to_string())?;
    println!("guardadas {saved} cuentas en keys.pending.json");
    Ok(())
}

fn provision_one() -> Result<(String, String), String> {
    let (code, body) = curl("GET", "https://api.mail.gw/domains", None, None)?;
    if code != 200 {
        return Err(format!("dominios: {code}"));
    }
    let v = json::parse(&body).map_err(|e| e.to_string())?;
    let dom = v
        .get(&["hydra:member", "0", "domain"])
        .and_then(Value::as_str)
        .ok_or("sin dominio")?
        .to_string();
    let address = format!("lv{}{}@{}", base36(now_ms()), &base36(now_ms() >> 8)[..4], dom);
    let password = rand_hex();
    let payload = format!(
        "{{\"address\":\"{}\",\"password\":\"{}\"}}",
        json::escape(&address),
        json::escape(&password)
    );
    let (code, _) = curl("POST", "https://api.mail.gw/accounts", None, Some(&payload))?;
    if code != 200 && code != 201 {
        return Err(format!("cuenta: {code}"));
    }
    Ok((address, password))
}
