#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod schema;

use std::sync::Mutex;

use tauri::Manager;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let connection = database::open(&app.path().app_data_dir()?)?;
            app.manage(Mutex::new(connection));
            Ok(())
        })
        .run(tauri::generate_context!())
}
