use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use lv_engine::game::model::Run;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub key: String,
}

pub struct App {
    pub root: PathBuf,
    cfg: Mutex<Config>,
}

impl App {
    pub fn boot() -> Self {
        let root = std::env::var("LV_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data"));
        let _ = fs::create_dir_all(root.join("projects"));
        let cfg = fs::read_to_string(root.join("config.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            root,
            cfg: Mutex::new(cfg),
        }
    }

    pub fn cfg(&self) -> Config {
        self.cfg.lock().unwrap().clone()
    }

    pub fn set_cfg(&self, c: Config) {
        if let Ok(s) = serde_json::to_string_pretty(&c) {
            let _ = fs::write(self.root.join("config.json"), s);
        }
        *self.cfg.lock().unwrap() = c;
    }

    fn path(&self, id: &str) -> PathBuf {
        self.root.join("projects").join(format!("{id}.json"))
    }

    pub fn save(&self, run: &Run) -> bool {
        let Ok(s) = serde_json::to_string_pretty(run) else {
            return false;
        };
        let p = self.path(&run.id);
        let tmp = p.with_extension("json.tmp");
        if fs::write(&tmp, s).is_err() {
            return false;
        }
        fs::rename(&tmp, &p).is_ok()
    }

    pub fn load(&self, id: &str) -> Option<Run> {
        if id.is_empty() || id.contains("..") {
            return None;
        }
        let s = fs::read_to_string(self.path(id)).ok()?;
        serde_json::from_str(&s).ok()
    }

    pub fn delete(&self, id: &str) -> bool {
        fs::remove_file(self.path(id)).is_ok()
    }

    pub fn list(&self) -> Vec<Run> {
        let mut out = Vec::new();
        if let Ok(dir) = fs::read_dir(self.root.join("projects")) {
            for e in dir.flatten() {
                if e.path().extension().and_then(|x| x.to_str()) == Some("json") {
                    if let Ok(s) = fs::read_to_string(e.path()) {
                        if let Ok(r) = serde_json::from_str::<Run>(&s) {
                            out.push(r);
                        }
                    }
                }
            }
        }
        out.sort_by_key(|r| -r.updated);
        out
    }

    pub fn exists(&self, id: &str) -> bool {
        Path::new(&self.path(id)).exists()
    }
}
