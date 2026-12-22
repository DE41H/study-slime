#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chat;
mod commands;
mod database;
mod download;
mod library;
mod passages;
mod providers;
mod schema;
mod teaching;
mod tools;

use std::{env, error::Error, fs};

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
            let path = directory.join("study-slime.db");
            let prepare = || {
                let mut connection = database::open(&path)?;
                database::update_tables(&mut connection)?;
                chat::fail_interrupted(&mut connection)?;
                Ok(())
            };
            prepare().map_err(|database::Problem(error)| error)?;
            app.manage(commands::DatabasePath(path));
            app.manage(chat::Answering::default());
            app.manage(providers::Router::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load,
            commands::add_subject,
            commands::add_note,
            commands::edit_note,
            commands::mark_known,
            commands::add_resource,
            commands::resource_content,
            commands::index_resource,
            commands::remove_resource,
            commands::ask,
            commands::answer,
            commands::retry,
            commands::move_session,
            commands::add_agent,
            commands::remove_agent,
        ])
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
