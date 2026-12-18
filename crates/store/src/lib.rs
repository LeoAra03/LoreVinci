//! Persistencia de LoreVinci.
//!
//! SQLite embebido (`rusqlite` con `bundled`, FTS5 incluido) con el esquema del
//! Anexo A, migraciones versionadas en `migrations/`, escritura atómica por
//! documento, copias de seguridad con rotación de cinco, exportación de
//! proyecto firmada con SHA-256 e importación con verificación.
//!
//! Reglas (encargo §9): escritura atómica, borrado suave, nada sale del
//! equipo salvo lo que el usuario exporte. El motor nunca ve este crate: solo
//! la capa de comandos lo usa. Los PRAGMA del Anexo A los aplica la capa de
//! conexión en cada apertura (ver `migrations/0001_init.sql`).

mod sha256;

pub use sha256::sha256_hex;

use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../../../migrations/0001_init.sql")),
    (2, include_str!("../../../migrations/0002_assets.sql")),
];
const MAX_SNAPSHOTS: usize = 5;
pub const MAX_IMPORT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug)]
pub enum StoreError {
    Sqlite(String),
    Io(String),
    Missing(String),
    Conflict(String),
    Corrupt(String),
}

impl StoreError {
    pub fn code(&self) -> &'static str {
        match self {
            StoreError::Sqlite(_) => "sqlite",
            StoreError::Io(_) => "io",
            StoreError::Missing(_) => "missing",
            StoreError::Conflict(_) => "conflict",
            StoreError::Corrupt(_) => "corrupt",
        }
    }

    pub fn recoverable(&self) -> bool {
        !matches!(self, StoreError::Corrupt(_))
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Sqlite(m) => write!(f, "error de base de datos: {m}"),
            StoreError::Io(m) => write!(f, "error de archivo: {m}"),
            StoreError::Missing(m) => write!(f, "no encontrado: {m}"),
            StoreError::Conflict(m) => write!(f, "conflicto: {m}"),
            StoreError::Corrupt(m) => write!(f, "documento dañado: {m}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Sqlite(e.to_string())
    }
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub kind: String,
    pub status: String,
    pub seed: String,
    pub pov: String,
    pub tense: String,
    pub target_pages: i64,
    pub words_per_page: i64,
    pub canon_sealed: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub path: String,
    pub sha256: String,
    pub reason: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportInfo {
    pub filename: String,
    pub path: String,
    pub sha256: String,
}

pub struct Store {
    conn: Mutex<Connection>,
    root: PathBuf,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Identificador de texto con orden lexicográfico cronológico.
pub fn new_id(prefix: &str) -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed) % 0xFF_FFFF;
    format!("{prefix}-{millis:013x}-{n:06x}")
}

fn slugify(title: &str) -> String {
    let mut out = String::new();
    for ch in title.to_lowercase().chars() {
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        if ch.is_alphanumeric() {
            out.push(ch);
        } else if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !out.ends_with('-') {
                out.push('-');
            }
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "proyecto".to_string()
    } else {
        trimmed
    }
}

/// Serialización canónica (claves ordenadas) para firmar documentos.
fn canonical_bytes(doc: &Value) -> Vec<u8> {
    serde_json::to_vec(doc).unwrap_or_default()
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

fn row_to_project(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectSummary> {
    Ok(ProjectSummary {
        id: row.get(0)?,
        title: row.get(1)?,
        slug: row.get(2)?,
        kind: row.get(3)?,
        status: row.get(4)?,
        seed: row.get(5)?,
        pov: row.get(6)?,
        tense: row.get(7)?,
        target_pages: row.get(8)?,
        words_per_page: row.get(9)?,
        canon_sealed: row.get::<_, i64>(10)? != 0,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}

const PROJECT_COLS: &str = "id, title, slug, kind, status, seed, pov, tense, \
     target_pages, words_per_page, canon_sealed, created_at, updated_at";

impl Store {
    /// Abre (o crea) la base en `root`, aplica pragmas y migraciones.
    pub fn open(root: &Path) -> Result<Store, StoreError> {
        fs::create_dir_all(root)?;
        fs::create_dir_all(root.join("projects"))?;
        fs::create_dir_all(root.join("exports"))?;
        let conn = Connection::open(root.join("lorevinci.sqlite3"))?;
        // Pragmas del Anexo A, en la capa de conexión (ver migrations/0001).
        let _ = conn.query_row("PRAGMA journal_mode = 'WAL'", [], |r| r.get::<_, String>(0))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let store = Store {
            conn: Mutex::new(conn),
            root: root.to_path_buf(),
        };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), StoreError> {
        let mut conn = self.lock()?;
        let current: i64 = match conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM meta_schema",
            [],
            |r| r.get(0),
        ) {
            Ok(v) => v,
            Err(_) => 0,
        };
        for (version, sql) in MIGRATIONS {
            if *version <= current {
                continue;
            }
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.commit()?;
        }
        Ok(())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, StoreError> {
        Ok(self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()))
    }

    pub fn schema_version(&self) -> Result<i64, StoreError> {
        let conn = self.lock()?;
        Ok(conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM meta_schema",
            [],
            |r| r.get(0),
        )?)
    }

    pub fn create_project(
        &self,
        title: &str,
        kind: &str,
        seed: &str,
    ) -> Result<ProjectSummary, StoreError> {
        if title.trim().is_empty() {
            return Err(StoreError::Conflict(
                "el título no puede estar vacío".into(),
            ));
        }
        if kind != "fic" && kind != "rol" {
            return Err(StoreError::Conflict("el tipo debe ser fic o rol".into()));
        }
        let conn = self.lock()?;
        let base = slugify(title);
        let mut slug = base.clone();
        let mut n = 1;
        loop {
            let taken: i64 = conn.query_row(
                "SELECT COUNT(*) FROM project WHERE slug = ?1 AND deleted_at IS NULL",
                params![slug],
                |r| r.get(0),
            )?;
            if taken == 0 {
                break;
            }
            n += 1;
            slug = format!("{base}-{n}");
        }
        let id = new_id("p");
        conn.execute(
            "INSERT INTO project (id, title, slug, kind, status, seed) \
             VALUES (?1, ?2, ?3, ?4, 'draft', ?5)",
            params![id, title.trim(), slug, kind, seed],
        )?;
        drop(conn);
        self.get_project(&id)
    }

    pub fn list_projects(&self) -> Result<Vec<ProjectSummary>, StoreError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(&format!(
            "SELECT {PROJECT_COLS} FROM project WHERE deleted_at IS NULL \
             ORDER BY updated_at DESC"
        ))?;
        let rows = stmt.query_map([], row_to_project)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn get_project(&self, id: &str) -> Result<ProjectSummary, StoreError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                &format!("SELECT {PROJECT_COLS} FROM project WHERE id = ?1 AND deleted_at IS NULL"),
                params![id],
                row_to_project,
            )
            .optional()?;
        row.ok_or_else(|| StoreError::Missing(format!("proyecto {id}")))
    }

    pub fn rename_project(&self, id: &str, title: &str) -> Result<ProjectSummary, StoreError> {
        if title.trim().is_empty() {
            return Err(StoreError::Conflict(
                "el título no puede estar vacío".into(),
            ));
        }
        self.get_project(id)?;
        let conn = self.lock()?;
        conn.execute(
            "UPDATE project SET title = ?2, updated_at = datetime('now') WHERE id = ?1",
            params![id, title.trim()],
        )?;
        drop(conn);
        self.get_project(id)
    }

    /// Borrado suave (Q-162): la obra sigue exportable en su carpeta.
    pub fn delete_project(&self, id: &str) -> Result<(), StoreError> {
        self.get_project(id)?;
        let conn = self.lock()?;
        conn.execute(
            "UPDATE project SET deleted_at = datetime('now') WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    fn project_dir(&self, id: &str) -> PathBuf {
        self.root.join("projects").join(id)
    }

    fn run_path(&self, id: &str) -> PathBuf {
        self.project_dir(id).join("run.json")
    }

    /// Escritura atómica del documento de obra y registro en session_log.
    /// Devuelve la firma SHA-256 de la serialización canónica.
    pub fn save_document(&self, id: &str, doc: &Value, reason: &str) -> Result<String, StoreError> {
        self.get_project(id)?;
        let bytes = canonical_bytes(doc);
        let sha = sha256_hex(&bytes);
        atomic_write(&self.run_path(id), &bytes)?;
        let conn = self.lock()?;
        conn.execute(
            "UPDATE project SET updated_at = datetime('now') WHERE id = ?1",
            params![id],
        )?;
        conn.execute(
            "INSERT INTO session_log (id, project_id, kind, payload) VALUES (?1, ?2, 'guardado', ?3)",
            params![new_id("log"), id, format!("{reason} sha256={sha}")],
        )?;
        Ok(sha)
    }

    pub fn load_document(&self, id: &str) -> Result<Value, StoreError> {
        self.get_project(id)?;
        let bytes = fs::read(self.run_path(id))
            .map_err(|_| StoreError::Missing(format!("documento del proyecto {id}")))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| StoreError::Corrupt(format!("run.json del proyecto {id}: {e}")))
    }

    /// Copia de seguridad con rotación de cinco (Q-156).
    pub fn snapshot(&self, id: &str, reason: &str) -> Result<SnapshotInfo, StoreError> {
        self.get_project(id)?;
        let doc = self.load_document(id)?;
        let bytes = canonical_bytes(&doc);
        let sha = sha256_hex(&bytes);
        let snap_id = new_id("snap");
        let rel = format!("projects/{id}/snapshots/{snap_id}.json");
        atomic_write(&self.root.join(&rel), &bytes)?;
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO snapshot (id, project_id, path, sha256, reason) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![snap_id, id, rel, sha, reason],
        )?;
        // Rotación: se conservan las cinco más recientes.
        let mut old: Vec<(String, String)> = {
            let mut stmt = conn.prepare(
                "SELECT id, path FROM snapshot WHERE project_id = ?1 \
                 ORDER BY id DESC",
            )?;
            let rows = stmt.query_map(params![id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        if old.len() > MAX_SNAPSHOTS {
            for (old_id, old_path) in old.split_off(MAX_SNAPSHOTS) {
                let _ = fs::remove_file(self.root.join(&old_path));
                conn.execute("DELETE FROM snapshot WHERE id = ?1", params![old_id])?;
            }
        }
        drop(conn);
        self.list_snapshots(id)?
            .into_iter()
            .find(|s| s.id == snap_id)
            .ok_or_else(|| StoreError::Io("la copia no quedó registrada".into()))
    }

    pub fn list_snapshots(&self, id: &str) -> Result<Vec<SnapshotInfo>, StoreError> {
        self.get_project(id)?;
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, path, sha256, reason, created_at FROM snapshot \
             WHERE project_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![id], |r| {
            Ok(SnapshotInfo {
                id: r.get(0)?,
                path: r.get(1)?,
                sha256: r.get(2)?,
                reason: r.get(3)?,
                created_at: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Restaura la copia más reciente sobre el documento de trabajo.
    pub fn restore_snapshot(&self, id: &str) -> Result<Value, StoreError> {
        let latest = self
            .list_snapshots(id)?
            .into_iter()
            .next()
            .ok_or_else(|| StoreError::Missing(format!("copias del proyecto {id}")))?;
        let bytes = fs::read(self.root.join(&latest.path))
            .map_err(|_| StoreError::Missing(format!("archivo de copia {}", latest.path)))?;
        let doc: Value = serde_json::from_slice(&bytes)
            .map_err(|e| StoreError::Corrupt(format!("copia {}: {e}", latest.path)))?;
        self.save_document(id, &doc, "restauracion")?;
        Ok(doc)
    }

    /// Exporta el proyecto completo como JSON firmado con SHA-256 (Q-157).
    pub fn export_project(&self, id: &str) -> Result<ExportInfo, StoreError> {
        let project = self.get_project(id)?;
        let run = self.load_document(id)?;
        let sha = sha256_hex(&canonical_bytes(&run));
        let package = serde_json::json!({
            "format": "lorevinci-project",
            "version": 1,
            "project": project,
            "run": run,
            "sha256": sha,
        });
        let filename = format!("{}.lorevinci.json", project.slug);
        let rel = format!("exports/{filename}");
        let bytes = serde_json::to_vec_pretty(&package).unwrap_or_default();
        atomic_write(&self.root.join(&rel), &bytes)?;
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO session_log (id, project_id, kind, payload) VALUES (?1, ?2, 'exportacion', ?3)",
            params![new_id("log"), id, format!("{filename} sha256={sha}")],
        )?;
        Ok(ExportInfo {
            filename,
            path: rel,
            sha256: sha,
        })
    }

    /// Importa un paquete exportado; la firma debe coincidir (Q-158).
    pub fn import_project(&self, json_text: &str) -> Result<ProjectSummary, StoreError> {
        if json_text.len() > MAX_IMPORT_BYTES {
            return Err(StoreError::Conflict(format!(
                "la copia de seguridad supera el límite de {} MiB",
                MAX_IMPORT_BYTES / (1024 * 1024)
            )));
        }
        let package: Value = serde_json::from_str(json_text)
            .map_err(|e| StoreError::Corrupt(format!("el archivo no es JSON válido: {e}")))?;
        if package.get("format").and_then(Value::as_str) != Some("lorevinci-project") {
            return Err(StoreError::Corrupt(
                "el archivo no es un proyecto de LoreVinci".into(),
            ));
        }
        let run = package
            .get("run")
            .cloned()
            .ok_or_else(|| StoreError::Corrupt("el paquete no contiene obra".into()))?;
        let sha = package
            .get("sha256")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if sha256_hex(&canonical_bytes(&run)) != sha {
            return Err(StoreError::Corrupt("la firma SHA-256 no coincide".into()));
        }
        let title = package
            .pointer("/project/title")
            .and_then(Value::as_str)
            .unwrap_or("Obra importada");
        let kind = package
            .pointer("/project/kind")
            .and_then(Value::as_str)
            .unwrap_or("rol");
        let seed = package
            .pointer("/project/seed")
            .and_then(Value::as_str)
            .unwrap_or("importado");
        let created = self.create_project(title, kind, seed)?;
        if let Err(error) = self.save_document(&created.id, &run, "importacion") {
            // No dejes una entrada visible con un documento ausente; el JSON fuente sigue intacto.
            let _ = self.delete_project(&created.id);
            return Err(error);
        }
        Ok(created)
    }

    /// Persiste un recurso derivado exclusivamente en el almacén local.
    pub fn put_asset(&self, key: &str, mime: &str, payload: &[u8]) -> Result<(), StoreError> {
        if key.trim().is_empty() || key.len() > 240 {
            return Err(StoreError::Conflict("clave de caché inválida".into()));
        }
        if !matches!(
            mime,
            "image/svg+xml" | "image/png" | "image/jpeg" | "image/webp"
        ) {
            return Err(StoreError::Conflict("tipo de recurso no permitido".into()));
        }
        if payload.is_empty() || payload.len() > 1024 * 1024 {
            return Err(StoreError::Conflict(
                "el recurso debe medir como máximo 1 MiB".into(),
            ));
        }
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO asset_cache(cache_key,mime,payload) VALUES (?1,?2,?3) \
             ON CONFLICT(cache_key) DO UPDATE SET mime=excluded.mime,payload=excluded.payload,created_at=strftime('%Y-%m-%d %H:%M:%f','now')",
            params![key, mime, payload],
        )?;
        // La caché no puede crecer sin límite; conserva los 64 recursos recientes.
        conn.execute(
            "DELETE FROM asset_cache WHERE cache_key IN (SELECT cache_key FROM asset_cache ORDER BY created_at DESC, rowid DESC LIMIT -1 OFFSET 64)",
            [],
        )?;
        Ok(())
    }

    /// Lee una copia de un recurso local; ausencia no es un error.
    pub fn get_asset(&self, key: &str) -> Result<Option<(String, Vec<u8>)>, StoreError> {
        let conn = self.lock()?;
        Ok(conn
            .query_row(
                "SELECT mime,payload FROM asset_cache WHERE cache_key=?1",
                params![key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT value FROM setting WHERE key = ?1",
                params![key],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        Ok(row)
    }

    pub fn set_setting(&self, key: &str, value: &str, scope: &str) -> Result<(), StoreError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO setting (key, value, scope) VALUES (?1, ?2, ?3) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, scope = excluded.scope",
            params![key, value, scope],
        )?;
        Ok(())
    }
}
