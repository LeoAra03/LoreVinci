//! Comandos IPC de LoreVinci (Anexo E).
//!
//! Cada comando devuelve la envolvente del Anexo E: `{ ok: true, data }` o
//! `{ ok: false, code, message, recoverable }`. Sin bloqueos largos en el hilo
//! de UI: aquí solo hay trabajo de base de datos y archivo, acotado. El motor
//! (lv-core) crea y serializa las obras; este módulo orquesta motor y store
//! (regla de frontera: todo efecto lateral ocurre en la capa de comandos).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use serde_json::{json, Value};
use tauri::{Manager, State};

use lv_engine::game::model::{Mode, Run};
use store::{Store, StoreError};

pub struct AppState {
    pub store: Store,
    pub open_runs: Mutex<HashMap<String, Value>>,
}

impl AppState {
    pub fn new(root: &Path) -> Result<AppState, StoreError> {
        Ok(AppState {
            store: Store::open(root)?,
            open_runs: Mutex::new(HashMap::new()),
        })
    }
}

pub fn ok(data: Value) -> Value {
    json!({ "ok": true, "data": data })
}

pub fn err(code: &str, message: &str, recoverable: bool) -> Value {
    json!({ "ok": false, "code": code, "message": message, "recoverable": recoverable })
}

fn err_from(e: &StoreError) -> Value {
    err(e.code(), &e.to_string(), e.recoverable())
}

fn set_window_title(app: &tauri::AppHandle, title: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(title);
    }
}

fn build_run(
    title: &str,
    kind: &str,
    preset: Option<&str>,
    player: &str,
    premise: Option<&str>,
) -> Result<Run, String> {
    let mode = if kind == "fic" { Mode::Write } else { Mode::Play };
    let player = if player.trim().is_empty() { "Tú" } else { player };
    let mut run = match preset {
        Some(p) if !p.is_empty() => store_preset(p, title, player, mode)?,
        _ => worldgen::presets::empty_world(
            title,
            premise.unwrap_or("un lugar que no debería existir"),
            player,
            mode,
        ),
    };
    if matches!(mode, Mode::Write) {
        lv_engine::game::book::outline(&mut run, 8);
        lv_engine::game::book::make_chapters(&mut run);
    } else {
        let linea = run.host_line.clone();
        run.log_entry("host", "El Presentador", &linea, "host");
    }
    Ok(run)
}

fn store_preset(p: &str, title: &str, player: &str, mode: Mode) -> Result<Run, String> {
    worldgen::presets::build(p, Some(title).filter(|t| !t.is_empty()), player, mode)
        .ok_or_else(|| format!("preset desconocido: {p}"))
}

// ---------- proyectos ----------

#[tauri::command]
pub fn project_create(
    state: State<'_, AppState>,
    title: String,
    kind: String,
    preset: Option<String>,
    player: Option<String>,
    premise: Option<String>,
) -> Value {
    let run = match build_run(
        &title,
        &kind,
        preset.as_deref(),
        player.as_deref().unwrap_or("Tú"),
        premise.as_deref(),
    ) {
        Ok(r) => r,
        Err(m) => return err("preset_desconocido", &m, true),
    };
    let seed = run.seed.to_string();
    let project = match state.store.create_project(&title, &kind, &seed) {
        Ok(p) => p,
        Err(e) => return err_from(&e),
    };
    let doc = match serde_json::to_value(&run) {
        Ok(d) => d,
        Err(e) => return err("serializacion", &e.to_string(), false),
    };
    if let Err(e) = state.store.save_document(&project.id, &doc, "creacion") {
        return err_from(&e);
    }
    ok(json!({ "project": project }))
}

#[tauri::command]
pub fn project_list(state: State<'_, AppState>) -> Value {
    match state.store.list_projects() {
        Ok(list) => ok(json!({ "projects": list })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_open(state: State<'_, AppState>, app: tauri::AppHandle, id: String) -> Value {
    let project = match state.store.get_project(&id) {
        Ok(p) => p,
        Err(e) => return err_from(&e),
    };
    let run = match state.store.load_document(&id) {
        Ok(d) => d,
        Err(e) => return err_from(&e),
    };
    if let Ok(mut open) = state.open_runs.lock() {
        open.insert(id.clone(), run.clone());
    }
    set_window_title(&app, &format!("LoreVinci — {}", project.title));
    ok(json!({ "project": project, "run": run }))
}

#[tauri::command]
pub fn project_save(state: State<'_, AppState>, id: String) -> Value {
    let doc = match state.open_runs.lock() {
        Ok(open) => open.get(&id).cloned(),
        Err(_) => None,
    };
    let Some(doc) = doc else {
        return err("no_abierto", "la obra no está abierta en esta ventana", true);
    };
    match state.store.save_document(&id, &doc, "manual") {
        Ok(sha) => ok(json!({ "sha256": sha })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_close(state: State<'_, AppState>, app: tauri::AppHandle, id: String) -> Value {
    let doc = match state.open_runs.lock() {
        Ok(mut open) => open.remove(&id),
        Err(_) => None,
    };
    if let Some(doc) = doc {
        if let Err(e) = state.store.save_document(&id, &doc, "cierre") {
            return err_from(&e);
        }
    }
    set_window_title(&app, "LoreVinci");
    ok(json!({}))
}

#[tauri::command]
pub fn project_rename(state: State<'_, AppState>, id: String, title: String) -> Value {
    match state.store.rename_project(&id, &title) {
        Ok(p) => ok(json!({ "project": p })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_delete(state: State<'_, AppState>, id: String) -> Value {
    match state.store.delete_project(&id) {
        Ok(()) => ok(json!({})),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_snapshot(state: State<'_, AppState>, id: String, reason: Option<String>) -> Value {
    match state
        .store
        .snapshot(&id, reason.as_deref().unwrap_or("manual"))
    {
        Ok(info) => ok(json!({ "snapshot": info })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_restore(state: State<'_, AppState>, id: String) -> Value {
    match state.store.restore_snapshot(&id) {
        Ok(doc) => {
            if let Ok(mut open) = state.open_runs.lock() {
                open.insert(id, doc.clone());
            }
            ok(json!({ "run": doc }))
        }
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_export(state: State<'_, AppState>, id: String) -> Value {
    match state.store.export_project(&id) {
        Ok(info) => ok(json!({ "export": info })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn project_import(state: State<'_, AppState>, text: String) -> Value {
    match state.store.import_project(&text) {
        Ok(p) => ok(json!({ "project": p })),
        Err(e) => err_from(&e),
    }
}

// ---------- miscelánea ----------

#[tauri::command]
pub fn preset_list() -> Value {
    ok(json!({ "presets": worldgen::presets::list() }))
}

#[tauri::command]
pub fn setting_get(state: State<'_, AppState>, key: String) -> Value {
    match state.store.get_setting(&key) {
        Ok(value) => ok(json!({ "value": value })),
        Err(e) => err_from(&e),
    }
}

#[tauri::command]
pub fn setting_set(state: State<'_, AppState>, key: String, value: String) -> Value {
    match state.store.set_setting(&key, &value, "app") {
        Ok(()) => ok(json!({})),
        Err(e) => err_from(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lorevinci-cmd-{tag}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn crear_abrir_guardar_recuperar() {
        // DoD de F1 sobre datos: una obra real del motor se crea, se guarda y
        // se recupera idéntica a través de la capa de comandos.
        let root = temp_root("dod");
        let state = AppState::new(&root).unwrap();

        let run = build_run("Obra de prueba", "rol", Some("circo"), "Jugadora", None).unwrap();
        let doc = serde_json::to_value(&run).unwrap();

        let project = state
            .store
            .create_project("Obra de prueba", "rol", &run.seed.to_string())
            .unwrap();
        state
            .store
            .save_document(&project.id, &doc, "creacion")
            .unwrap();

        // Recuperar en una "nueva sesión": se vuelve a abrir el store.
        drop(state);
        let state = AppState::new(&root).unwrap();
        let back = state.store.load_document(&project.id).unwrap();
        let run2: Run = serde_json::from_value(back).unwrap();
        assert_eq!(serde_json::to_value(&run2).unwrap(), doc);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn la_envolvente_sigue_el_contrato() {
        assert_eq!(ok(json!({ "x": 1 })), json!({ "ok": true, "data": { "x": 1 } }));
        assert_eq!(
            err("missing", "no encontrado", true),
            json!({ "ok": false, "code": "missing", "message": "no encontrado", "recoverable": true })
        );
    }
}
