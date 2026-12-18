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

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{Manager, State};

use lv_engine::game::model::{Mode, Run};
use lv_engine::game::turn::{Intent, TurnInput};
use store::{Store, StoreError};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorldDraftJournal {
    id: String,
    topic: String,
    title: Option<String>,
    seed: String,
    actions: Vec<WorldDraftAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "camelCase")]
enum WorldDraftAction {
    Reroll {
        section: String,
        item_id: String,
    },
    Pin {
        section: String,
        item_id: String,
        pinned: bool,
    },
    Edit {
        section: String,
        item_id: String,
        value: String,
    },
    Discard {
        section: String,
        item_id: String,
    },
}

pub struct AppState {
    pub store: Store,
    pub open_runs: Mutex<HashMap<String, Value>>,
    pub world_drafts: Mutex<HashMap<String, worldgen::Borrador>>,
    // Avoid losing turns when two invoke calls resolve from the same snapshot.
    turn_gate: Mutex<()>,
    world_draft_journals: Mutex<HashMap<String, WorldDraftJournal>>,
    world_draft_restore_error: Option<String>,
}

impl AppState {
    pub fn new(root: &Path) -> Result<AppState, StoreError> {
        let store = Store::open(root)?;
        let (journals, mut restore_error) = match store.get_setting("world_drafts.v1")? {
            Some(serialized) => match serde_json::from_str::<HashMap<String, WorldDraftJournal>>(&serialized) {
                Ok(journals) => (journals, None),
                Err(_) => (HashMap::new(), Some("No se pudo leer el índice de borradores guardados. Los datos originales siguen en la base local.".to_string())),
            },
            None => (HashMap::new(), None),
        };
        let mut world_drafts = HashMap::new();
        for (id, journal) in &journals {
            let restored =
                worldgen::borrador_tema(&journal.topic, journal.title.as_deref(), &journal.seed)
                    .and_then(|mut draft| {
                        for action in &journal.actions {
                            apply_world_draft_action(&mut draft, action)
                                .map_err(|_| worldgen::Error::TopicoDesconocido)?;
                        }
                        Ok(draft)
                    });
            match restored {
                Ok(draft) => {
                    world_drafts.insert(id.clone(), draft);
                }
                Err(_) => {
                    restore_error.get_or_insert_with(|| format!("No se pudo restaurar el borrador {id}. Su registro permanece en la base local."));
                }
            }
        }
        Ok(AppState {
            store,
            open_runs: Mutex::new(HashMap::new()),
            world_drafts: Mutex::new(world_drafts),
            turn_gate: Mutex::new(()),
            world_draft_journals: Mutex::new(journals),
            world_draft_restore_error: restore_error,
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
    let mode = if kind == "fic" {
        Mode::Write
    } else {
        Mode::Play
    };
    let player = if player.trim().is_empty() {
        "Tú"
    } else {
        player
    };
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
        Err(m) => {
            return err("preset_desconocido", &m, true);
        }
    };
    let seed = run.seed.to_string();
    let project = match state.store.create_project(&title, &kind, &seed) {
        Ok(p) => p,
        Err(e) => {
            return err_from(&e);
        }
    };
    let doc = match serde_json::to_value(&run) {
        Ok(d) => d,
        Err(e) => {
            return err("serializacion", &e.to_string(), false);
        }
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
        Err(e) => {
            return err_from(&e);
        }
    };
    let run = match state.store.load_document(&id) {
        Ok(d) => d,
        Err(e) => {
            return err_from(&e);
        }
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
        return err(
            "no_abierto",
            "la obra no está abierta en esta ventana",
            true,
        );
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

fn validate_import_payload(text: &str) -> Result<(), String> {
    if text.len() > store::MAX_IMPORT_BYTES {
        return Err("la copia de seguridad supera el límite de 16 MiB".into());
    }
    let package: Value = serde_json::from_str(text)
        .map_err(|error| format!("la copia de seguridad no es JSON válido: {error}"))?;
    if package.get("format").and_then(Value::as_str) != Some("lorevinci-project") {
        return Err("el archivo no es una copia de seguridad de LoreVinci".into());
    }
    let project = package
        .get("project")
        .and_then(Value::as_object)
        .ok_or_else(|| "la copia de seguridad no contiene metadatos de proyecto".to_string())?;
    for field in ["title", "kind", "seed"] {
        if !project
            .get(field)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty())
        {
            return Err(format!("los metadatos de proyecto no incluyen {field}"));
        }
    }
    let document = package
        .get("run")
        .cloned()
        .ok_or_else(|| "la copia de seguridad no contiene una obra".to_string())?;
    let run_object = document
        .as_object()
        .ok_or_else(|| "la obra de la copia no es un objeto válido".to_string())?;
    for field in ["id", "title", "mode"] {
        if !run_object
            .get(field)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty())
        {
            return Err(format!("la obra no incluye el campo obligatorio {field}"));
        }
    }
    if !run_object.get("world").is_some_and(Value::is_object) {
        return Err("la obra no incluye un mundo válido".into());
    }
    let run: Run = serde_json::from_value(document)
        .map_err(|error| format!("la estructura de la obra no es válida: {error}"))?;
    let declared_kind = project.get("kind").and_then(Value::as_str).unwrap_or("rol");
    let actual_kind = if run.mode == Mode::Write {
        "fic"
    } else {
        "rol"
    };
    if declared_kind != actual_kind {
        return Err("el tipo de proyecto no coincide con la obra incluida".into());
    }
    Ok(())
}

#[tauri::command]
pub fn project_import(state: State<'_, AppState>, text: String) -> Value {
    if let Err(message) = validate_import_payload(&text) {
        return err("copia_invalida", &message, true);
    }
    match state.store.import_project(&text) {
        Ok(p) => ok(json!({ "project": p })),
        Err(e) => err_from(&e),
    }
}

// ---------- estudio de escritura (F5, sin LLM) ----------

fn studio_run(state: &AppState, project_id: &str) -> Result<Run, Value> {
    let document = match state.open_runs.lock() {
        Ok(open) => open.get(project_id).cloned(),
        Err(_) => return Err(err("estado_bloqueado", "no se pudo abrir la obra", true)),
    };
    let document = match document {
        Some(document) => document,
        None => match state.store.load_document(project_id) {
            Ok(document) => document,
            Err(error) => return Err(err_from(&error)),
        },
    };
    serde_json::from_value(document)
        .map_err(|error| err("obra_invalida", &error.to_string(), false))
}

fn append_continuation(mut existing: Vec<String>, mut continuation: Vec<String>) -> Vec<String> {
    existing.append(&mut continuation);
    existing
}

fn save_studio_run(
    state: &AppState,
    project_id: &str,
    run: &Run,
    reason: &str,
) -> Result<Value, Value> {
    let document = serde_json::to_value(run)
        .map_err(|error| err("serializacion", &error.to_string(), false))?;
    state
        .store
        .save_document(project_id, &document, reason)
        .map_err(|error| err_from(&error))?;
    match state.open_runs.lock() {
        Ok(mut open) => {
            open.insert(project_id.to_string(), document);
        }
        Err(_) => {
            return Err(err(
                "estado_bloqueado",
                "el texto se guardó, pero la sesión debe reabrirse",
                true,
            ))
        }
    }
    Ok(json!({ "run": run }))
}

#[tauri::command]
pub fn studio_get(state: State<'_, AppState>, project_id: String) -> Value {
    match studio_run(&state, &project_id) {
        Ok(run) if run.mode == Mode::Write => ok(json!({ "run": run })),
        Ok(_) => err(
            "no_es_estudio",
            "esta obra no es un proyecto de escritura",
            true,
        ),
        Err(error) => error,
    }
}

fn resolve_local_turn(
    state: &AppState,
    project_id: &str,
    intent: &str,
    raw: &str,
    target: Option<String>,
    declared_combo: Option<String>,
) -> Result<Value, Value> {
    let _turn_guards = state
        .turn_gate
        .lock()
        .map_err(|_| err("estado_bloqueado", "no se pudo resolver el turno", true))?;
    let raw = raw.trim();
    if raw.is_empty() || raw.chars().count() > 500 {
        return Err(err(
            "accion_invalida",
            "describe una acción de 1 a 500 caracteres",
            true,
        ));
    }
    let intent = match intent {
        "dialogue" => Intent::Dialogue,
        "combat" => Intent::Combat,
        "exploration" => Intent::Exploration,
        "skill" => Intent::Skill,
        "social" => Intent::Social,
        "management" => Intent::Management,
        _ => {
            return Err(err(
                "intencion_invalida",
                "elige una intención disponible",
                true,
            ))
        }
    };
    let mut run = studio_run(state, project_id)?;
    if run.mode != Mode::Play {
        return Err(err(
            "no_es_partida",
            "solo las obras de rol admiten turnos",
            true,
        ));
    }
    let input = TurnInput {
        intent,
        raw: raw.to_string(),
        target,
        declared_combo,
    };
    let output = lv_engine::game::turn::resolve(&mut run, &input)
        .map_err(|error| err("turno_no_resuelto", &error.to_string(), true))?;
    save_studio_run(state, project_id, &run, "turno_local")?;
    Ok(json!({ "run": run, "turn": output }))
}

#[tauri::command]
pub fn turn_resolve(
    state: State<'_, AppState>,
    project_id: String,
    intent: String,
    raw: String,
    target: Option<String>,
    declared_combo: Option<String>,
) -> Value {
    match resolve_local_turn(&state, &project_id, &intent, &raw, target, declared_combo) {
        Ok(result) => ok(result),
        Err(error) => error,
    }
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = u32::from(chunk[0]);
        let b = chunk.get(1).copied().map(u32::from).unwrap_or(0);
        let c = chunk.get(2).copied().map(u32::from).unwrap_or(0);
        let value = (a << 16) | (b << 8) | c;
        output.push(TABLE[((value >> 18) & 63) as usize] as char);
        output.push(TABLE[((value >> 12) & 63) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

#[tauri::command]
pub fn studio_export(state: State<'_, AppState>, project_id: String, format: String) -> Value {
    let run = match studio_run(&state, &project_id) {
        Ok(run) => run,
        Err(error) => return error,
    };
    if run.mode != Mode::Write {
        return err(
            "no_es_estudio",
            "la exportación editorial requiere una obra de Estudio",
            true,
        );
    }
    match export::bytes(&run, &format) {
        Ok((filename, bytes)) => {
            let mime = match format.as_str() {
                "epub" => "application/epub+zip",
                "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                "pdf" => "application/pdf",
                "html" => "text/html;charset=utf-8",
                _ => "text/markdown;charset=utf-8",
            };
            ok(json!({ "filename": filename, "mime": mime, "base64": base64(&bytes) }))
        }
        Err(error) => err("exportacion_invalida", &error.0, true),
    }
}

#[tauri::command]
pub fn studio_chapter_save(
    state: State<'_, AppState>,
    project_id: String,
    chapter_id: String,
    title: String,
    goal: String,
    paragraphs: Vec<String>,
) -> Value {
    if title.trim().is_empty()
        || title.chars().count() > 160
        || goal.chars().count() > 1000
        || paragraphs.len() > 2000
        || paragraphs.iter().any(|p| p.chars().count() > 20_000)
    {
        return err(
            "capitulo_invalido",
            "revisa título, objetivo y longitud de párrafos",
            true,
        );
    }
    let mut run = match studio_run(&state, &project_id) {
        Ok(run) => run,
        Err(error) => return error,
    };
    let chapter = match run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    {
        Some(chapter) => chapter,
        None => return err("capitulo_no_encontrado", "el capítulo ya no existe", true),
    };
    chapter.title = title.trim().to_string();
    chapter.goal = goal;
    chapter.paragraphs = paragraphs;
    chapter.status = "borrador".to_string();
    run.touch();
    match save_studio_run(&state, &project_id, &run, "studio_chapter_save") {
        Ok(data) => ok(data),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn studio_chapter_draft(
    state: State<'_, AppState>,
    project_id: String,
    chapter_id: String,
    title: String,
    goal: String,
    paragraphs: Vec<String>,
) -> Value {
    if title.trim().is_empty()
        || title.chars().count() > 160
        || goal.chars().count() > 1000
        || paragraphs.len() > 2000
        || paragraphs.iter().any(|p| p.chars().count() > 20_000)
    {
        return err(
            "capitulo_invalido",
            "revisa título, objetivo y longitud de párrafos",
            true,
        );
    }
    let mut run = match studio_run(&state, &project_id) {
        Ok(run) => run,
        Err(error) => return error,
    };
    let chapter = match run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    {
        Some(chapter) => chapter,
        None => return err("capitulo_no_encontrado", "el capítulo ya no existe", true),
    };
    chapter.title = title.trim().to_string();
    chapter.goal = goal;
    chapter.paragraphs = paragraphs;
    let previous = chapter.paragraphs.clone();
    let Some(_) = lv_engine::game::book::draft(&mut run, &chapter_id) else {
        return err(
            "capitulo_no_encontrado",
            "no se pudo preparar el borrador",
            true,
        );
    };
    if let Some(chapter) = run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    {
        let continuation = std::mem::take(&mut chapter.paragraphs);
        chapter.paragraphs = append_continuation(previous, continuation);
        chapter.status = "borrador".to_string();
    }
    run.touch();
    let text = run
        .chapters
        .iter()
        .find(|chapter| chapter.id == chapter_id)
        .map(|chapter| chapter.paragraphs.join("\n\n"))
        .unwrap_or_default();
    match save_studio_run(&state, &project_id, &run, "studio_chapter_draft") {
        Ok(_) => ok(json!({ "run": run, "text": text })),
        Err(error) => error,
    }
}

fn revise_selected_text(
    run_id: &str,
    chapter_id: &str,
    operation: &str,
    text: &str,
    selected: &str,
    occurrence: usize,
) -> Result<String, String> {
    if selected.is_empty() {
        return Err("selecciona texto antes de revisar".into());
    }
    if !matches!(operation, "tighten" | "expand" | "reframe" | "polish") {
        return Err("operación de revisión desconocida".into());
    }
    let (start, _) = text
        .match_indices(selected)
        .nth(occurrence)
        .ok_or_else(|| {
            "la selección cambió; conserva el texto y vuelve a seleccionar".to_string()
        })?;
    let end = start + selected.len();
    let mut rng = lv_engine::game::rng::Rng::from_str(&format!(
        "studio-selection:{run_id}:{chapter_id}:{operation}:{occurrence}:{selected}"
    ));
    let replacement = match operation {
        "tighten" => lv_engine::game::prose::tighten(selected),
        "expand" => lv_engine::game::prose::expand(selected, &mut rng),
        "reframe" => lv_engine::game::prose::reframe(selected, &mut rng),
        "polish" => {
            lv_engine::game::prose::polish(&lv_engine::game::text::sentences(selected), &mut rng)
        }
        _ => return Err("operación de revisión desconocida".into()),
    };
    let mut revised = text.to_string();
    revised.replace_range(start..end, &replacement);
    Ok(revised)
}

#[tauri::command]
pub fn studio_chapter_revise_selection(
    state: State<'_, AppState>,
    project_id: String,
    chapter_id: String,
    operation: String,
    title: String,
    goal: String,
    paragraphs: Vec<String>,
    selected: String,
    occurrence: usize,
) -> Value {
    if title.trim().is_empty()
        || title.chars().count() > 160
        || goal.chars().count() > 1000
        || paragraphs.len() > 2000
        || paragraphs.iter().any(|p| p.chars().count() > 20_000)
        || selected.chars().count() > 20_000
    {
        return err(
            "capitulo_invalido",
            "revisa selección, título, objetivo y párrafos",
            true,
        );
    }
    let mut run = match studio_run(&state, &project_id) {
        Ok(run) => run,
        Err(error) => return error,
    };
    let Some(chapter) = run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    else {
        return err("capitulo_no_encontrado", "el capítulo ya no existe", true);
    };
    chapter.title = title.trim().to_string();
    chapter.goal = goal;
    let original = paragraphs.join("\n\n");
    let revised = match revise_selected_text(
        &run.id,
        &chapter_id,
        &operation,
        &original,
        &selected,
        occurrence,
    ) {
        Ok(text) => text,
        Err(message) => return err("seleccion_invalida", &message, true),
    };
    if let Some(chapter) = run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    {
        chapter.paragraphs = revised
            .split("\n\n")
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        chapter.status = format!("revisado:{operation}:selection");
    }
    run.touch();
    match save_studio_run(&state, &project_id, &run, "studio_selection_revise") {
        Ok(_) => ok(json!({ "run": run, "text": revised })),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn studio_chapter_revise(
    state: State<'_, AppState>,
    project_id: String,
    chapter_id: String,
    operation: String,
    title: String,
    goal: String,
    paragraphs: Vec<String>,
) -> Value {
    if title.trim().is_empty()
        || title.chars().count() > 160
        || goal.chars().count() > 1000
        || paragraphs.len() > 2000
        || paragraphs.iter().any(|p| p.chars().count() > 20_000)
    {
        return err(
            "capitulo_invalido",
            "revisa título, objetivo y longitud de párrafos",
            true,
        );
    }
    if !matches!(
        operation.as_str(),
        "tighten" | "expand" | "reframe" | "polish"
    ) {
        return err(
            "operacion_invalida",
            "elige pulir, reducir, expandir o reescribir",
            true,
        );
    }
    let mut run = match studio_run(&state, &project_id) {
        Ok(run) => run,
        Err(error) => return error,
    };
    let Some(chapter) = run
        .chapters
        .iter_mut()
        .find(|chapter| chapter.id == chapter_id)
    else {
        return err("capitulo_no_encontrado", "el capítulo ya no existe", true);
    };
    chapter.title = title.trim().to_string();
    chapter.goal = goal;
    chapter.paragraphs = paragraphs;
    let Some(text) = lv_engine::game::book::revise(&mut run, &chapter_id, &operation) else {
        return err(
            "capitulo_vacio",
            "escribe o genera texto antes de revisarlo",
            true,
        );
    };
    match save_studio_run(&state, &project_id, &run, "studio_chapter_revise") {
        Ok(_) => ok(json!({ "run": run, "text": text })),
        Err(error) => error,
    }
}

// ---------- miscelánea ----------

#[tauri::command]
pub fn preset_list() -> Value {
    ok(json!({ "presets": worldgen::presets::list() }))
}

/// Compila y persiste un mundo desde tópico libre, sin consultar la red.
#[tauri::command]
pub fn world_compile(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    topic: String,
    title: Option<String>,
    player: Option<String>,
    seed: String,
) -> Value {
    let player = player
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| "Tú".to_string());
    let compiled = match worldgen::compilar_tema(&topic, title.as_deref(), &player, &seed) {
        Ok(world) => world,
        Err(worldgen::Error::EntradaDemasiadoLarga) => {
            return err(
                "topico_largo",
                "el tópico debe tener 240 caracteres o menos",
                true,
            );
        }
        Err(_) => {
            return err("topico_vacio", "escribe un tópico antes de compilar", true);
        }
    };
    let project =
        match state
            .store
            .create_project(&compiled.run.title, "rol", &compiled.run.seed.to_string())
        {
            Ok(project) => project,
            Err(e) => {
                return err_from(&e);
            }
        };
    let run = match serde_json::to_value(&compiled.run) {
        Ok(run) => run,
        Err(e) => {
            return err("serializacion", &e.to_string(), false);
        }
    };
    if let Err(e) = state
        .store
        .save_document(&project.id, &run, "world_compile")
    {
        let _ = state.store.delete_project(&project.id);
        return err_from(&e);
    }
    if let Ok(mut open) = state.open_runs.lock() {
        open.insert(project.id.clone(), run.clone());
    }
    set_window_title(&app, &format!("LoreVinci — {}", project.title));
    let factions: Vec<Value> = compiled
        .facciones
        .iter()
        .map(|f| {
            json!({
                "id": f.id, "name": f.nombre, "type": f.tipo, "goal": f.objetivo,
                "method": f.metodo, "resource": f.recurso, "rift": f.grieta, "power": f.poder
            })
        })
        .collect();
    let cast: Vec<Value> = compiled
        .elenco
        .iter()
        .map(|c| {
            json!({
                "id": c.id, "name": c.nombre, "archetype": c.arquetipo, "faction_id": c.faccion_id,
                "register": c.registro, "tic": c.tic, "desire": c.deseo, "fear": c.temor,
                "secret": c.secreto, "agenda": c.agenda
            })
        })
        .collect();
    let history: Vec<Value> = compiled
        .hitos
        .iter()
        .map(|h| {
            json!({
                "id": h.id, "year": h.anio, "text": h.texto, "active_grudge": h.agravio_activo,
                "deadline_turns": h.plazo_turnos
            })
        })
        .collect();
    let places: Vec<Value> = compiled
        .lugares
        .iter()
        .map(|l| {
            json!({
                "id": l.id, "name": l.nombre, "kind": l.tipo, "biome": l.bioma,
                "resource": l.recurso, "elevation": l.elevacion, "x": l.x, "y": l.y
            })
        })
        .collect();
    let conflicts: Vec<Value> = compiled
        .conflictos
        .iter()
        .map(|c| {
            json!({
                "axis": c.eje, "a": c.a, "b": c.b, "trigger": c.detonante,
                "escalation": c.escalamiento, "deadline_turns": c.plazo_turnos, "active": c.activo
            })
        })
        .collect();
    let rivers: Vec<Value> = compiled
        .rios
        .iter()
        .map(|r| {
            json!({
                "id": r.id, "name": r.nombre, "source_id": r.origen_id,
                "reaches_sea": r.destino_mar, "points": r.puntos
            })
        })
        .collect();
    let relations: Vec<Value> = compiled
        .relaciones
        .iter()
        .map(|r| {
            json!({
                "a_id": r.a_id, "b_id": r.b_id, "type": r.tipo,
                "description": r.descripcion, "strength": r.fuerza
            })
        })
        .collect();
    ok(json!({
        "project": project, "run": run,
        "world": {
            "genre": compiled.genero, "epoch": compiled.epoca, "domains": compiled.dominios,
            "places": places, "rivers": rivers, "history": history,
            "factions": factions, "cast": cast, "conflicts": conflicts, "relations": relations,
            "map_svg": compiled.mapa_svg, "seal_hash": format!("{:016x}", compiled.sellado),
            "sources": format!("{:?}", compiled.fuentes.estado)
        }
    }))
}

fn world_section(name: &str) -> Result<worldgen::Seccion, Value> {
    match name {
        "places" | "lugares" => Ok(worldgen::Seccion::Lugares),
        "cast" | "elenco" => Ok(worldgen::Seccion::Elenco),
        "factions" | "facciones" => Ok(worldgen::Seccion::Facciones),
        "laws" | "leyes" => Ok(worldgen::Seccion::Leyes),
        "history" | "hitos" => Ok(worldgen::Seccion::Hitos),
        _ => Err(err(
            "seccion_invalida",
            "sección de borrador desconocida",
            true,
        )),
    }
}

fn apply_world_draft_action(
    draft: &mut worldgen::Borrador,
    action: &WorldDraftAction,
) -> Result<(), String> {
    let (section_name, item_id) = match action {
        WorldDraftAction::Reroll { section, item_id }
        | WorldDraftAction::Pin {
            section, item_id, ..
        }
        | WorldDraftAction::Edit {
            section, item_id, ..
        }
        | WorldDraftAction::Discard { section, item_id } => (section, item_id),
    };
    let section =
        world_section(section_name).map_err(|_| "sección de borrador inválida".to_string())?;
    match action {
        WorldDraftAction::Reroll { .. } => draft.reroldar(section, item_id),
        WorldDraftAction::Pin { pinned, .. } => {
            if *pinned {
                draft.fijar(section, item_id)
            } else {
                draft.desfijar(section, item_id)
            }
        }
        WorldDraftAction::Edit { value, .. } => draft.editar(section, item_id, value),
        WorldDraftAction::Discard { .. } => draft.descartar(section, item_id),
    }
    .map_err(|error| format!("la operación del borrador no pudo restaurarse: {error:?}"))
}

fn persist_world_draft_journals(
    state: &AppState,
    journals: &HashMap<String, WorldDraftJournal>,
) -> Result<(), StoreError> {
    if let Some(message) = &state.world_draft_restore_error {
        return Err(StoreError::Corrupt(message.clone()));
    }
    let serialized = serde_json::to_string(journals).map_err(|error| {
        StoreError::Corrupt(format!("registro de borradores inválido: {error}"))
    })?;
    state
        .store
        .set_setting("world_drafts.v1", &serialized, "app")
}

fn mutate_world_draft(
    state: &AppState,
    draft_id: &str,
    action: WorldDraftAction,
) -> Result<Value, Value> {
    let mut drafts = state
        .world_drafts
        .lock()
        .map_err(|_| err("estado_bloqueado", "no se pudo abrir el borrador", true))?;
    let current = drafts.get(draft_id).cloned().ok_or_else(|| {
        err(
            "borrador_no_encontrado",
            "el borrador no existe o no se pudo restaurar",
            true,
        )
    })?;
    let mut journals = state.world_draft_journals.lock().map_err(|_| {
        err(
            "estado_bloqueado",
            "no se pudo guardar el historial del borrador",
            true,
        )
    })?;
    let mut journal = journals.get(draft_id).cloned().ok_or_else(|| {
        err(
            "borrador_no_encontrado",
            "no se encontró el registro persistente del borrador",
            true,
        )
    })?;
    if journal.actions.len() >= 512 {
        return Err(err(
            "limite_operaciones",
            "este borrador alcanzó el límite de 512 cambios; séllalo antes de continuar",
            true,
        ));
    }
    let mut updated = current;
    apply_world_draft_action(&mut updated, &action)
        .map_err(|message| err("operacion_invalida", &message, true))?;
    journal.actions.push(action);
    let mut next_journals = journals.clone();
    next_journals.insert(draft_id.to_string(), journal.clone());
    persist_world_draft_journals(state, &next_journals).map_err(|error| err_from(&error))?;
    drafts.insert(draft_id.to_string(), updated.clone());
    journals.insert(draft_id.to_string(), journal);
    Ok(world_draft_value(draft_id, &updated))
}

fn world_draft_value(id: &str, draft: &worldgen::Borrador) -> Value {
    let places: Vec<Value> = draft
        .lugares
        .iter()
        .map(|place| {
            json!({
                "id": place.id, "name": place.nombre, "kind": place.tipo, "biome": place.bioma,
                "resource": place.recurso, "elevation": place.elevacion,
                "pinned": draft.fijados.contains(&place.id)
            })
        })
        .collect();
    let cast: Vec<Value> = draft
        .elenco
        .iter()
        .map(|person| {
            json!({
                "id": person.id, "name": person.nombre, "archetype": person.arquetipo,
                "faction_id": person.faccion_id, "register": person.registro, "tic": person.tic,
                "desire": person.deseo, "fear": person.temor, "secret": person.secreto,
                "agenda": person.agenda, "pinned": draft.fijados.contains(&person.id)
            })
        })
        .collect();
    let factions: Vec<Value> = draft
        .facciones
        .iter()
        .map(|faction| {
            json!({
                "id": faction.id, "name": faction.nombre, "type": faction.tipo,
                "goal": faction.objetivo, "method": faction.metodo, "resource": faction.recurso,
                "rift": faction.grieta, "pinned": draft.fijados.contains(&faction.id)
            })
        })
        .collect();
    let laws: Vec<Value> = draft
        .leyes
        .iter()
        .map(|law| {
            json!({
                "id": law.id, "text": law.texto, "pinned": draft.fijados.contains(&law.id)
            })
        })
        .collect();
    let history: Vec<Value> = draft
        .hitos
        .iter()
        .map(|event| {
            json!({
                "id": event.id, "year": event.anio, "text": event.texto,
                "active_grudge": event.agravio_activo, "deadline_turns": event.plazo_turnos,
                "pinned": draft.fijados.contains(&event.id)
            })
        })
        .collect();
    let rivers = worldgen::geography::rios(&draft.lugares);
    let map = worldgen::geography::mapa_svg_con_rios(&draft.lugares, &rivers, &draft.titulo);
    json!({
        "draft_id": id, "seed": draft.semilla, "title": draft.titulo, "premise": draft.premisa,
        "genre": draft.genero, "epoch": draft.epoca, "domains": draft.dominios,
        "places": places, "cast": cast, "factions": factions, "laws": laws,
        "history": history, "map_svg": map
    })
}

#[tauri::command]
pub fn world_draft_create(
    state: State<'_, AppState>,
    topic: String,
    title: Option<String>,
    seed: String,
) -> Value {
    let draft = match worldgen::borrador_tema(&topic, title.as_deref(), &seed) {
        Ok(draft) => draft,
        Err(worldgen::Error::EntradaDemasiadoLarga) => {
            return err(
                "topico_largo",
                "el tópico debe tener 240 caracteres o menos",
                true,
            )
        }
        Err(_) => return err("topico_vacio", "escribe un tópico antes de compilar", true),
    };
    let id = store::new_id("w");
    let journal = WorldDraftJournal {
        id: id.clone(),
        topic,
        title,
        seed,
        actions: Vec::new(),
    };
    let data = world_draft_value(&id, &draft);
    let mut drafts = match state.world_drafts.lock() {
        Ok(drafts) => drafts,
        Err(_) => return err("estado_bloqueado", "no se pudo abrir el borrador", true),
    };
    if drafts.len() >= 8 {
        return err(
            "limite_borradores",
            "cierra o sella un borrador antes de crear otro",
            true,
        );
    }
    let mut journals = match state.world_draft_journals.lock() {
        Ok(journals) => journals,
        Err(_) => return err("estado_bloqueado", "no se pudo guardar el borrador", true),
    };
    let mut next = journals.clone();
    next.insert(id.clone(), journal.clone());
    if let Err(error) = persist_world_draft_journals(&state, &next) {
        return err_from(&error);
    }
    journals.insert(id.clone(), journal);
    drafts.insert(id, draft);
    ok(data)
}

#[tauri::command]
pub fn world_draft_list(state: State<'_, AppState>) -> Value {
    let drafts = match state.world_drafts.lock() {
        Ok(drafts) => drafts,
        Err(_) => {
            return err(
                "estado_bloqueado",
                "no se pudieron cargar los borradores",
                true,
            )
        }
    };
    let mut ids: Vec<&String> = drafts.keys().collect();
    ids.sort_by(|left, right| right.cmp(left));
    let values: Vec<Value> = ids
        .iter()
        .filter_map(|id| drafts.get(*id).map(|draft| world_draft_value(id, draft)))
        .collect();
    ok(json!({ "drafts": values, "warning": state.world_draft_restore_error.as_deref() }))
}

#[tauri::command]
pub fn world_draft_close(state: State<'_, AppState>, draft_id: String) -> Value {
    let mut drafts = match state.world_drafts.lock() {
        Ok(drafts) => drafts,
        Err(_) => return err("estado_bloqueado", "no se pudo cerrar el borrador", true),
    };
    let mut journals = match state.world_draft_journals.lock() {
        Ok(journals) => journals,
        Err(_) => return err("estado_bloqueado", "no se pudo cerrar el borrador", true),
    };
    if !drafts.contains_key(&draft_id) {
        return err("borrador_no_encontrado", "el borrador ya se cerró", true);
    }
    let mut next = journals.clone();
    next.remove(&draft_id);
    if let Err(error) = persist_world_draft_journals(&state, &next) {
        return err_from(&error);
    }
    drafts.remove(&draft_id);
    journals.remove(&draft_id);
    ok(json!({}))
}

#[tauri::command]
pub fn world_draft_reroll(
    state: State<'_, AppState>,
    draft_id: String,
    section: String,
    item_id: String,
) -> Value {
    match mutate_world_draft(
        &state,
        &draft_id,
        WorldDraftAction::Reroll { section, item_id },
    ) {
        Ok(value) => ok(value),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn world_draft_pin(
    state: State<'_, AppState>,
    draft_id: String,
    section: String,
    item_id: String,
    pinned: bool,
) -> Value {
    match mutate_world_draft(
        &state,
        &draft_id,
        WorldDraftAction::Pin {
            section,
            item_id,
            pinned,
        },
    ) {
        Ok(value) => ok(value),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn world_draft_edit(
    state: State<'_, AppState>,
    draft_id: String,
    section: String,
    item_id: String,
    value: String,
) -> Value {
    if value.trim().is_empty() || value.chars().count() > 240 {
        return err(
            "edicion_invalida",
            "el texto debe tener entre 1 y 240 caracteres",
            true,
        );
    }
    match mutate_world_draft(
        &state,
        &draft_id,
        WorldDraftAction::Edit {
            section,
            item_id,
            value,
        },
    ) {
        Ok(value) => ok(value),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn world_draft_discard(
    state: State<'_, AppState>,
    draft_id: String,
    section: String,
    item_id: String,
) -> Value {
    match mutate_world_draft(
        &state,
        &draft_id,
        WorldDraftAction::Discard { section, item_id },
    ) {
        Ok(value) => ok(value),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn world_seal(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    draft_id: String,
    player: Option<String>,
) -> Value {
    let draft = match state.world_drafts.lock() {
        Ok(drafts) => match drafts.get(&draft_id).cloned() {
            Some(draft) => draft,
            None => {
                return err(
                    "borrador_no_encontrado",
                    "el borrador expiró o ya se selló",
                    true,
                )
            }
        },
        Err(_) => return err("estado_bloqueado", "no se pudo abrir el borrador", true),
    };
    let player = player
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| "Tú".to_string());
    let compiled = draft.sellar(&player);
    let project =
        match state
            .store
            .create_project(&compiled.run.title, "rol", &compiled.run.seed.to_string())
        {
            Ok(project) => project,
            Err(e) => return err_from(&e),
        };
    let run = match serde_json::to_value(&compiled.run) {
        Ok(run) => run,
        Err(e) => {
            let _ = state.store.delete_project(&project.id);
            return err("serializacion", &e.to_string(), false);
        }
    };
    if let Err(e) = state.store.save_document(&project.id, &run, "world_seal") {
        let _ = state.store.delete_project(&project.id);
        return err_from(&e);
    }
    if let Ok(mut open) = state.open_runs.lock() {
        open.insert(project.id.clone(), run.clone());
    }
    let mut warning = None;
    if let (Ok(mut drafts), Ok(mut journals)) =
        (state.world_drafts.lock(), state.world_draft_journals.lock())
    {
        let mut next = journals.clone();
        next.remove(&draft_id);
        match persist_world_draft_journals(&state, &next) {
            Ok(()) => {
                drafts.remove(&draft_id);
                journals.remove(&draft_id);
            }
            Err(error) => {
                warning = Some(format!(
                    "El mundo se guardó, pero el borrador no pudo retirarse: {error}"
                ))
            }
        }
    } else {
        warning = Some(
            "El mundo se guardó, pero no se pudo actualizar el índice de borradores.".to_string(),
        );
    }
    set_window_title(&app, &format!("LoreVinci — {}", project.title));
    ok(
        json!({ "project": project, "run": run, "seal_hash": format!("{:016x}", compiled.sellado), "warning": warning }),
    )
}

fn store_visual_svg(state: &AppState, key: &str, content: &str) -> Result<(), String> {
    if content.len() > 1024 * 1024 {
        return Err("el SVG supera 1 MiB".into());
    }
    let normalized = content.to_ascii_lowercase();
    if !normalized.contains("<svg")
        || normalized.contains("<script")
        || normalized.contains("<foreignobject")
        || normalized.contains("javascript:")
        || normalized.contains("onload=")
    {
        return Err("el SVG no pasó la validación local".into());
    }
    state
        .store
        .put_asset(key, "image/svg+xml", content.as_bytes())
        .map_err(|error| error.to_string())
}

fn load_visual_asset(state: &AppState, key: &str) -> Result<Option<(String, Vec<u8>)>, String> {
    state
        .store
        .get_asset(key)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn visual_asset_get(state: State<'_, AppState>, key: String) -> Value {
    if key.trim().is_empty() || key.len() > 240 {
        return err(
            "clave_asset_invalida",
            "la clave de caché es inválida",
            true,
        );
    }
    match load_visual_asset(&state, &key) {
        Ok(Some((mime, payload))) => ok(json!({ "mime": mime, "base64": base64(&payload) })),
        Ok(None) => err("asset_no_encontrado", "recurso ausente de caché", true),
        Err(message) => err("cache_asset", &message, true),
    }
}

#[tauri::command]
pub fn visual_asset_put(
    state: State<'_, AppState>,
    key: String,
    mime: String,
    content: String,
) -> Value {
    if mime != "image/svg+xml" {
        return err("asset_invalido", "solo se permiten SVG locales", true);
    }
    match store_visual_svg(&state, &key, &content) {
        Ok(()) => ok(json!({})),
        Err(message) => err("asset_invalido", &message, true),
    }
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
    fn importacion_rechaza_estructura_y_tipo_de_obra_incongruentes() {
        let run = build_run("Novela", "fic", None, "Autora", Some("una premisa")).unwrap();
        let mut package = json!({
            "format": "lorevinci-project",
            "project": { "title": "Novela", "kind": "fic", "seed": "seed-1" },
            "run": run,
        });
        assert!(validate_import_payload(&package.to_string()).is_ok());
        package["project"]["kind"] = json!("rol");
        assert!(validate_import_payload(&package.to_string()).is_err());
        package["project"]["kind"] = json!("fic");
        package["run"] = json!({ "id": "malformed" });
        assert!(validate_import_payload(&package.to_string()).is_err());
        assert!(validate_import_payload(&" ".repeat(store::MAX_IMPORT_BYTES + 1)).is_err());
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
    fn turno_local_se_guarda_y_sobrevive_a_reapertura_del_store() {
        let root = temp_root("local-turn");
        let state = AppState::new(&root).unwrap();
        let run = build_run("Obra de rol", "rol", Some("circo"), "Jugadora", None).unwrap();
        let project = state
            .store
            .create_project("Obra de rol", "rol", &run.seed.to_string())
            .unwrap();
        state
            .store
            .save_document(&project.id, &serde_json::to_value(&run).unwrap(), "test")
            .unwrap();
        assert!(resolve_local_turn(&state, &project.id, "invalid", "acción", None, None).is_err());
        let output = resolve_local_turn(
            &state,
            &project.id,
            "exploration",
            "seguir el sendero hasta la plaza",
            None,
            None,
        )
        .unwrap();
        assert_eq!(output["run"]["turn"], 1);
        drop(state);
        let reopened = AppState::new(&root).unwrap();
        let stored: Run =
            serde_json::from_value(reopened.store.load_document(&project.id).unwrap()).unwrap();
        assert_eq!(stored.turn, 1);
        drop(reopened);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn continuar_borrador_conserva_todos_los_parrafos_anteriores() {
        let original = vec!["texto escrito por la persona".to_string()];
        let generated = vec!["continuación local".to_string()];
        assert_eq!(
            append_continuation(original, generated),
            vec!["texto escrito por la persona", "continuación local"]
        );
    }

    #[test]
    fn borrador_worldgen_y_ediciones_se_restauran_tras_reabrir_sqlite() {
        let root = temp_root("world-draft-journal");
        let state = AppState::new(&root).unwrap();
        let id = "world-draft-test".to_string();
        let topic = "una ciudad junto a un río de memorias".to_string();
        let seed = "seed-restart".to_string();
        let mut draft = worldgen::borrador_tema(&topic, None, &seed).unwrap();
        let action = WorldDraftAction::Edit {
            section: "places".into(),
            item_id: "l0".into(),
            value: "Puerto de Prueba".into(),
        };
        apply_world_draft_action(&mut draft, &action).unwrap();
        let journal = WorldDraftJournal {
            id: id.clone(),
            topic,
            title: None,
            seed,
            actions: vec![action],
        };
        let mut journals = HashMap::new();
        journals.insert(id.clone(), journal.clone());
        persist_world_draft_journals(&state, &journals).unwrap();
        let expected = world_draft_value(&id, &draft);
        drop(state);

        let reopened = AppState::new(&root).unwrap();
        let restored = reopened.world_drafts.lock().unwrap();
        assert_eq!(world_draft_value(&id, &restored[&id]), expected);
        drop(restored);
        drop(reopened);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn flujo_visual_valida_guarda_y_recupera_desde_sqlite() {
        let root = temp_root("visual-cache");
        let state = AppState::new(&root).unwrap();
        let key = "lorevinci.scene.background.v1:run-a:chapter-a";
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="2" height="2"/></svg>"#;
        store_visual_svg(&state, key, svg).unwrap();
        assert!(store_visual_svg(&state, "bad", "<svg><script>alert(1)</script></svg>").is_err());
        assert_eq!(
            load_visual_asset(&state, key).unwrap(),
            Some(("image/svg+xml".into(), svg.as_bytes().to_vec()))
        );
        drop(state);
        let reopened = AppState::new(&root).unwrap();
        assert_eq!(
            load_visual_asset(&reopened, key)
                .unwrap()
                .map(|(_, bytes)| bytes),
            Some(svg.as_bytes().to_vec())
        );
        drop(reopened);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn base64_serializa_archivos_de_manera_estandar() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
    }

    #[test]
    fn revisar_seleccion_es_determinista_y_conserva_los_lados() {
        let source = "Inicio intacto. Marca elegida. Final intacto.";
        let first =
            revise_selected_text("run", "c1", "tighten", source, "Marca elegida.", 0).unwrap();
        let second =
            revise_selected_text("run", "c1", "tighten", source, "Marca elegida.", 0).unwrap();
        assert_eq!(first, second);
        assert!(first.starts_with("Inicio intacto. "));
        assert!(first.ends_with(" Final intacto."));
        assert!(revise_selected_text("run", "c1", "tighten", source, "ausente", 0).is_err());
    }

    #[test]
    fn la_envolvente_sigue_el_contrato() {
        assert_eq!(
            ok(json!({ "x": 1 })),
            json!({ "ok": true, "data": { "x": 1 } })
        );
        assert_eq!(
            err("missing", "no encontrado", true),
            json!({ "ok": false, "code": "missing", "message": "no encontrado", "recoverable": true })
        );
    }
}
