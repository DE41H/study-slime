#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod providers;
mod schema;
mod tools;

use std::{env, error::Error, fs, sync::Mutex};

use tauri::Manager;

fn serve_tools(mut arguments: env::Args) -> Result<(), Box<dyn Error>> {
    let database = arguments.next().ok_or("missing the database path")?.into();
    let exchange_id = arguments.next().ok_or("missing the exchange id")?.parse()?;
    Ok(providers::mcp::serve(&tools::Toolbox {
        database,
        exchange_id,
    })?)
}

fn run_app() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let directory = app.path().app_data_dir()?;
            fs::create_dir_all(&directory)?;
            let mut connection = database::open(&directory.join("study-slime.db"))?;
            database::update_tables(&mut connection)?;
            app.manage(Mutex::new(connection));
            Ok(())
        })
        .run(tauri::generate_context!())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args();
    if arguments.nth(1).as_deref() == Some("serve-tools") {
        serve_tools(arguments)
    } else {
        Ok(run_app()?)
    }
}
