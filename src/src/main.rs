#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chat;
mod commands;
mod database;
mod download;
mod graph;
mod import;
mod library;
mod media_type;
mod merge;
mod passages;
mod pictures;
mod preparing;
mod providers;
mod schema;
mod teaching;
mod tools;

use std::{
    env,
    error::Error,
    fs::{self, File, TryLockError},
    process,
};

use rfd::MessageDialog;
use tauri::{Manager, RunEvent};

struct OnlyCopy(#[expect(dead_code)] File);

fn serve_tools(mut arguments: env::Args) -> Result<(), Box<dyn Error>> {
    let database = arguments.next().ok_or("missing the database path")?.into();
    let kind = arguments.next().ok_or("missing the kind of job")?;
    let id = arguments.next().ok_or("missing the id")?.parse()?;
    let job = match kind.as_str() {
        "chat" => tools::Job::Chat(id),
        "notes" => tools::Job::Preparing {
            resource_id: id,
            last_page: arguments.next().ok_or("missing the last page")?.parse()?,
        },
        _ => return Err("unknown kind of job".into()),
    };
    Ok(providers::mcp::serve(&tools::Toolbox { database, job })?)
}

fn run_app() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let directory = app.path().app_data_dir()?;
            fs::create_dir_all(&directory)?;
            let lock = File::create(directory.join("running.lock"))?;
            match lock.try_lock() {
                Ok(()) => app.manage(OnlyCopy(lock)),
                Err(TryLockError::WouldBlock) => {
                    MessageDialog::new()
                        .set_title("StudySlime")
                        .set_description("StudySlime is already open.")
                        .show();
                    process::exit(0);
                }
                Err(TryLockError::Error(error)) => return Err(error.into()),
            };
            providers::clear_workspaces(&directory)?;
            let path = directory.join("study-slime.db");
            let prepare = || {
                let mut connection = database::open(&path)?;
                database::update_tables(&mut connection)?;
                chat::fail_interrupted(&mut connection)?;
                pictures::clear(&mut connection)?;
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
            commands::wanted_picture,
            commands::save_picture,
            commands::make_notes,
            commands::pause_notes,
            commands::prepare_next,
            commands::add_suggestion,
            commands::choose_folder,
            commands::scan_folder,
            commands::import_files,
            commands::ask,
            commands::answer,
            commands::retry,
            commands::move_session,
            commands::add_agent,
            commands::remove_agent,
        ])
        .build(tauri::generate_context!())?
        .run(|_, event| {
            if matches!(event, RunEvent::Exit) {
                providers::stop_agents();
            }
        });
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args();
    if arguments.nth(1).as_deref() == Some("serve-tools") {
        serve_tools(arguments)
    } else {
        Ok(run_app()?)
    }
}
