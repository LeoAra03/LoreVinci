//! LoreVinci — shell de escritorio (Tauri 2).
//!
//! Ventana, menú nativo y una ruta vacía. El estado, la narración y el azar
//! viven en los crates del workspace (`engine`, `worldgen`, `narrator`);
//! aquí solo se exponen comandos IPC y ciclo de ventana. Regla de frontera:
//! el motor no conoce la UI, ni SQLite, ni la red.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::menu::{Menu, PredefinedMenuItem, Submenu};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let quit = PredefinedMenuItem::quit(app, Some("Salir"))?;
            let sep = PredefinedMenuItem::separator(app)?;
            let file = Submenu::with_items(app, "Archivo", true, &[&sep, &quit])?;
            app.set_menu(Menu::with_items(app, &[&file])?)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo arrancar la aplicación");
}
