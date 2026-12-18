//! LoreVinci — shell de escritorio (Tauri 2).
//!
//! Ventana, menú nativo y una ruta vacía. El estado, la narración y el azar
//! viven en los crates del workspace (`engine`, `worldgen`, `narrator`);
//! aquí solo se exponen comandos IPC y ciclo de ventana. Regla de frontera:
//! el motor no conoce la UI, ni SQLite, ni la red.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use tauri::menu::{Menu, PredefinedMenuItem, Submenu};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // data/ se crea sola (mandato 3.0): la base vive en el directorio
            // de datos de la aplicación; el CLI conserva su data/ local.
            let dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("data"));
            let state = commands::AppState::new(&dir)
                .expect("no se pudo abrir la base de datos de LoreVinci");
            app.manage(state);

            let quit = PredefinedMenuItem::quit(app, Some("Salir"))?;
            let sep = PredefinedMenuItem::separator(app)?;
            let file = Submenu::with_items(app, "Archivo", true, &[&sep, &quit])?;
            app.set_menu(Menu::with_items(app, &[&file])?)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::project_create,
            commands::project_list,
            commands::project_open,
            commands::project_save,
            commands::project_close,
            commands::project_rename,
            commands::project_delete,
            commands::project_snapshot,
            commands::project_restore,
            commands::project_export,
            commands::project_import,
            commands::turn_resolve,
            commands::preset_list,
            commands::world_compile,
            commands::world_draft_create,
            commands::world_draft_list,
            commands::world_draft_close,
            commands::world_draft_reroll,
            commands::world_draft_pin,
            commands::world_draft_edit,
            commands::world_draft_discard,
            commands::world_seal,
            commands::studio_get,
            commands::studio_export,
            commands::studio_chapter_save,
            commands::studio_chapter_draft,
            commands::studio_chapter_revise,
            commands::studio_chapter_revise_selection,
            commands::visual_asset_get,
            commands::visual_asset_put,
            commands::setting_get,
            commands::setting_set
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo arrancar la aplicación");
}
