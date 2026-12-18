//! Pruebas de persistencia: el ciclo crear → guardar → recuperar es el DoD
//! de F1 aplicado a datos.

use std::fs;
use std::path::PathBuf;

use serde_json::json;
use store::{sha256_hex, Store};

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lorevinci-store-{tag}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn migracion_y_esquema() {
    let root = temp_root("migracion");
    let store = Store::open(&root).unwrap();
    assert_eq!(store.schema_version().unwrap(), 2);
    drop(store);
    // Reapertura: no reaplica migraciones.
    let store = Store::open(&root).unwrap();
    assert_eq!(store.schema_version().unwrap(), 2);
    drop(store);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cache_de_assets_persiste_y_valida_mimetype() {
    let root = temp_root("assets");
    let store = Store::open(&root).unwrap();
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    store
        .put_asset("scene:seed-1", "image/svg+xml", svg)
        .unwrap();
    assert_eq!(
        store.get_asset("scene:seed-1").unwrap(),
        Some(("image/svg+xml".into(), svg.to_vec()))
    );
    assert!(store.put_asset("bad", "text/html", b"<script>").is_err());
    assert!(store.put_asset("", "image/svg+xml", svg).is_err());
    drop(store);
    let reopened = Store::open(&root).unwrap();
    assert_eq!(
        reopened
            .get_asset("scene:seed-1")
            .unwrap()
            .map(|(_, data)| data),
        Some(svg.to_vec())
    );
    drop(reopened);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cache_de_assets_se_acota_a_64_recursos() {
    let root = temp_root("assets-limite");
    let store = Store::open(&root).unwrap();
    for index in 0..65 {
        let key = format!("img-{index:02}");
        store.put_asset(&key, "image/svg+xml", b"<svg/>").unwrap();
    }
    assert!(store.get_asset("img-00").unwrap().is_none());
    assert!(store.get_asset("img-64").unwrap().is_some());
    drop(store);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ciclo_de_proyecto() {
    let root = temp_root("ciclo");
    let store = Store::open(&root).unwrap();

    let obra = store
        .create_project("El Circo del Sur", "rol", "circo-1")
        .unwrap();
    assert_eq!(obra.kind, "rol");
    assert_eq!(obra.status, "draft");
    assert_eq!(obra.target_pages, 90);
    assert_eq!(obra.words_per_page, 250);

    assert_eq!(store.list_projects().unwrap().len(), 1);
    let renombrado = store
        .rename_project(&obra.id, "El Circo del Norte")
        .unwrap();
    assert_eq!(renombrado.title, "El Circo del Norte");
    assert_eq!(
        store.get_project(&obra.id).unwrap().title,
        "El Circo del Norte"
    );

    store.delete_project(&obra.id).unwrap();
    assert!(store.list_projects().unwrap().is_empty());
    assert!(store.get_project(&obra.id).is_err());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn guarda_y_recupera() {
    let root = temp_root("guarda");
    let store = Store::open(&root).unwrap();
    let obra = store.create_project("Prueba", "fic", "s-1").unwrap();

    let v1 = json!({ "id": obra.id, "seed": 42, "log": ["arranque"] });
    let sha = store.save_document(&obra.id, &v1, "creacion").unwrap();
    assert_eq!(sha.len(), 64);

    let back = store.load_document(&obra.id).unwrap();
    assert_eq!(back, v1);

    let v2 = json!({ "id": obra.id, "seed": 42, "log": ["arranque", "turno 1"] });
    store.save_document(&obra.id, &v2, "turno").unwrap();
    assert_eq!(store.load_document(&obra.id).unwrap(), v2);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn instantaneas_con_rotacion_de_cinco() {
    let root = temp_root("instantaneas");
    let store = Store::open(&root).unwrap();
    let obra = store.create_project("Copias", "rol", "s-2").unwrap();
    store
        .save_document(&obra.id, &json!({ "paso": 0 }), "base")
        .unwrap();

    for i in 1..=7 {
        store
            .save_document(&obra.id, &json!({ "paso": i }), "turno")
            .unwrap();
        store.snapshot(&obra.id, "auto").unwrap();
    }
    let snaps = store.list_snapshots(&obra.id).unwrap();
    assert_eq!(snaps.len(), 5, "rotación de cinco copias");

    // Restaurar devuelve la copia más reciente.
    let doc = store.restore_snapshot(&obra.id).unwrap();
    assert_eq!(doc, json!({ "paso": 7 }));
    assert_eq!(store.load_document(&obra.id).unwrap(), json!({ "paso": 7 }));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn exportar_importar_con_verificacion() {
    let root = temp_root("exportar");
    let store = Store::open(&root).unwrap();
    let obra = store.create_project("Exportable", "rol", "s-3").unwrap();
    let run = json!({ "id": obra.id, "mundo": {"nombre": "Circo"} });
    store.save_document(&obra.id, &run, "creacion").unwrap();

    let info = store.export_project(&obra.id).unwrap();
    assert!(info.filename.ends_with(".lorevinci.json"));
    assert_eq!(info.sha256, sha256_hex(&serde_json::to_vec(&run).unwrap()));
    let text = fs::read_to_string(root.join(&info.path)).unwrap();

    // Importar crea una copia independiente con el mismo contenido.
    let copia = store.import_project(&text).unwrap();
    assert_ne!(copia.id, obra.id);
    assert_eq!(store.load_document(&copia.id).unwrap(), run);

    // Un documento alterado sin actualizar la firma se rechaza.
    let mut paquete: serde_json::Value = serde_json::from_str(&text).unwrap();
    paquete["run"]["mundo"]["nombre"] = json!("Alterado");
    let projects_before_invalid = store.list_projects().unwrap().len();
    let rechazado = store.import_project(&paquete.to_string());
    assert!(rechazado.is_err());
    assert_eq!(
        store.list_projects().unwrap().len(),
        projects_before_invalid
    );
    let error = rechazado.unwrap_err();
    assert_eq!(error.code(), "corrupt");
    assert!(!error.recoverable());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn importacion_rechaza_archivos_sobredimensionados_sin_crear_obra() {
    let root = temp_root("import-limit");
    let store = Store::open(&root).unwrap();
    store.create_project("Existente", "rol", "s-1").unwrap();
    let before = store.list_projects().unwrap().len();
    let oversized = " ".repeat(store::MAX_IMPORT_BYTES + 1);
    let error = store.import_project(&oversized).unwrap_err();
    assert_eq!(error.code(), "conflict");
    assert_eq!(store.list_projects().unwrap().len(), before);
    drop(store);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ajustes_y_slugs() {
    let root = temp_root("ajustes");
    let store = Store::open(&root).unwrap();

    store.set_setting("tema", "circo", "app").unwrap();
    assert_eq!(store.get_setting("tema").unwrap().as_deref(), Some("circo"));
    store.set_setting("tema", "brasa", "app").unwrap();
    assert_eq!(store.get_setting("tema").unwrap().as_deref(), Some("brasa"));
    assert_eq!(store.get_setting("inexistente").unwrap(), None);

    // Slug único con títulos repetidos.
    let a = store.create_project("Misma Obra", "fic", "s-4").unwrap();
    let b = store.create_project("Misma Obra", "fic", "s-5").unwrap();
    assert_ne!(a.slug, b.slug);

    let _ = fs::remove_dir_all(&root);
}
