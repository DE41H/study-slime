use std::path::PathBuf;

use diesel::SqliteConnection;
use rfd::AsyncFileDialog;
use serde_json::from_value;
use tauri::{
    AppHandle, Manager, State, Url, WebviewWindow,
    async_runtime::spawn_blocking,
    ipc::{InvokeBody, Request, Response},
};

use crate::{
    chat::{self, Answering, Asked},
    database::{self, Problem},
    download, import,
    library::{self, LARGEST_RESOURCE, Library, NewResource},
    media_type, passages,
    pictures::{self, Picture, Wanted},
    preparing,
    providers::{self, PROVIDERS, Router},
};

pub struct DatabasePath(pub PathBuf);

fn stopped(error: &tauri::Error) -> Problem {
    format!("Something went wrong inside StudySlime. Try again. ({error})").into()
}

async fn with_database<T: Send + 'static>(
    database: State<'_, DatabasePath>,
    work: impl FnOnce(&mut SqliteConnection) -> Result<T, Problem> + Send + 'static,
) -> Result<T, Problem> {
    let path = database.0.clone();
    spawn_blocking(move || work(&mut database::open(&path)?))
        .await
        .map_err(|error| stopped(&error))?
}

#[tauri::command]
pub async fn load(database: State<'_, DatabasePath>) -> Result<Library, Problem> {
    with_database(database, library::load).await
}

#[tauri::command]
pub async fn add_subject(database: State<'_, DatabasePath>, name: String) -> Result<i32, Problem> {
    with_database(database, move |connection| {
        library::add_subject(connection, &name)
    })
    .await
}

#[tauri::command]
pub async fn add_note(
    database: State<'_, DatabasePath>,
    subject_id: i32,
    name: String,
) -> Result<i32, Problem> {
    with_database(database, move |connection| {
        library::add_note(connection, subject_id, &name, "")
    })
    .await
}

#[tauri::command]
pub async fn edit_note(
    database: State<'_, DatabasePath>,
    note_id: i32,
    base: String,
    text: String,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        library::save_typed_note(connection, note_id, &base, &text)
    })
    .await
}

#[tauri::command]
pub async fn mark_known(database: State<'_, DatabasePath>, note_id: i32) -> Result<(), Problem> {
    with_database(database, move |connection| {
        library::set_mastery(connection, note_id, "known")
    })
    .await
}

fn header<'a>(request: &'a Request<'_>, name: &str) -> Result<&'a str, Problem> {
    request
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| format!("The file arrived without its {name}. Add it again.").into())
}

fn decoded(name: &str) -> Result<String, Problem> {
    Url::parse(&format!("file:?name={name}"))
        .ok()
        .and_then(|url| url.query_pairs().next().map(|(_, name)| name.into_owned()))
        .ok_or_else(|| "The file's name can't be read. Rename it and add it again.".into())
}

#[tauri::command]
pub async fn add_resource(
    database: State<'_, DatabasePath>,
    request: Request<'_>,
) -> Result<i32, Problem> {
    let subject_id = header(&request, "subject-id")?
        .parse()
        .map_err(|_| "That subject doesn't exist. Choose one from your subjects.")?;
    let name = decoded(header(&request, "name")?)?;
    let declared_type = header(&request, "media-type")?.to_owned();
    let content = match request.body() {
        InvokeBody::Raw(content) if content.len() > LARGEST_RESOURCE => {
            return Err(format!("{name} is larger than 50 MB. Choose a smaller file.").into());
        }
        InvokeBody::Raw(content) => content.clone(),
        InvokeBody::Json(content) => from_value(content.clone())
            .map_err(|_| format!("{name} didn't arrive in one piece. Add it again."))?,
    };
    with_database(database, move |connection| {
        library::add_resource(
            connection,
            &NewResource {
                subject_id,
                name: &name,
                media_type: &media_type::of_file(&name, &declared_type, &content),
                added_by: "you",
                content: &content,
            },
        )
    })
    .await
}

#[tauri::command]
pub async fn resource_content(
    database: State<'_, DatabasePath>,
    resource_id: i32,
) -> Result<Response, Problem> {
    with_database(database, move |connection| {
        library::resource_content(connection, resource_id)
    })
    .await
    .map(Response::new)
}

#[tauri::command]
pub async fn index_resource(
    database: State<'_, DatabasePath>,
    resource_id: i32,
    pages: Vec<String>,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        passages::index(connection, resource_id, &pages)
    })
    .await
}

#[tauri::command]
pub async fn remove_resource(
    database: State<'_, DatabasePath>,
    resource_id: i32,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        library::remove_resource(connection, resource_id)
    })
    .await
}

#[tauri::command]
pub async fn wanted_picture(database: State<'_, DatabasePath>) -> Result<Option<Wanted>, Problem> {
    with_database(database, |connection| Ok(pictures::wanted(connection)?)).await
}

#[tauri::command]
pub async fn save_picture(
    database: State<'_, DatabasePath>,
    wanted: Wanted,
    picture: Picture,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        Ok(pictures::save(connection, &wanted, &picture)?)
    })
    .await
}

#[tauri::command]
pub async fn make_notes(
    database: State<'_, DatabasePath>,
    resource_id: i32,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        preparing::start(connection, resource_id)
    })
    .await
}

#[tauri::command]
pub async fn pause_notes(
    database: State<'_, DatabasePath>,
    resource_id: i32,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        Ok(preparing::pause(connection, resource_id, None)?)
    })
    .await
}

#[tauri::command]
pub async fn prepare_next(
    app: AppHandle,
    database: State<'_, DatabasePath>,
) -> Result<Option<u64>, Problem> {
    let path = database.0.clone();
    let rest = spawn_blocking(move || preparing::prepare_next(path, &app.state::<Router>()))
        .await
        .map_err(|error| stopped(&error))??;
    Ok(rest.map(|rest| rest.as_secs().saturating_add(1)))
}

#[tauri::command]
pub async fn add_suggestion(
    database: State<'_, DatabasePath>,
    suggestion_id: i32,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        let suggestion = library::suggestion(connection, suggestion_id)?;
        let download = download::fetch(&suggestion.url)?;
        library::accept_suggestion(
            connection,
            suggestion_id,
            &NewResource {
                subject_id: suggestion.subject_id,
                name: &suggestion.name,
                media_type: &download.media_type,
                added_by: "agent",
                content: &download.content,
            },
        )
    })
    .await
}

#[tauri::command]
pub async fn choose_folder(window: WebviewWindow) -> Option<PathBuf> {
    AsyncFileDialog::new()
        .set_title("Choose a folder to import from")
        .set_parent(&window)
        .pick_folder()
        .await
        .map(|folder| folder.path().to_owned())
}

#[tauri::command]
pub async fn scan_folder(
    app: AppHandle,
    database: State<'_, DatabasePath>,
    folder: PathBuf,
) -> Result<import::Scan, Problem> {
    let path = database.0.clone();
    spawn_blocking(move || import::scan(path, &app.state::<Router>(), &folder))
        .await
        .map_err(|error| stopped(&error))?
}

#[tauri::command]
pub async fn import_files(
    database: State<'_, DatabasePath>,
    subjects: Vec<import::ChosenSubject>,
) -> Result<import::Imported, Problem> {
    with_database(database, move |connection| {
        Ok(import::add(connection, &subjects))
    })
    .await
}

#[tauri::command]
pub async fn ask(
    database: State<'_, DatabasePath>,
    session_id: Option<i32>,
    subject_id: Option<i32>,
    question: String,
) -> Result<Asked, Problem> {
    with_database(database, move |connection| {
        chat::ask(connection, session_id, subject_id, &question)
    })
    .await
}

#[tauri::command]
pub async fn answer(
    app: AppHandle,
    database: State<'_, DatabasePath>,
    exchange_id: i32,
) -> Result<(), Problem> {
    let path = database.0.clone();
    let answered = spawn_blocking(move || {
        chat::answer(
            path,
            &app.state::<Answering>(),
            &app.state::<Router>(),
            exchange_id,
        )
    })
    .await;
    match answered {
        Ok(result) => result,
        Err(error) => {
            with_database(database, move |connection| {
                Ok(chat::save_error(
                    connection,
                    exchange_id,
                    &stopped(&error).0,
                )?)
            })
            .await
        }
    }
}

#[tauri::command]
pub async fn retry(database: State<'_, DatabasePath>, exchange_id: i32) -> Result<(), Problem> {
    with_database(database, move |connection| {
        chat::retry(connection, exchange_id)
    })
    .await
}

#[tauri::command]
pub async fn move_session(
    database: State<'_, DatabasePath>,
    session_id: i32,
    subject_id: Option<i32>,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        chat::move_session(connection, session_id, subject_id)
    })
    .await
}

#[tauri::command]
pub async fn add_agent(
    database: State<'_, DatabasePath>,
    provider_id: String,
    api_key: Option<String>,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        let provider = PROVIDERS
            .iter()
            .find(|provider| provider.id == provider_id)
            .ok_or("StudySlime doesn't know that provider. Choose one from the list.")?;
        let key = api_key
            .as_deref()
            .map(str::trim)
            .filter(|key| provider.needs_key && !key.is_empty());
        if provider.needs_key && key.is_none() {
            return Err(format!("Enter your {} API key.", provider.name).into());
        }
        providers::connect(provider.id, key)?;
        let ending = key.map(|key| {
            let hidden = key.chars().count().saturating_sub(4);
            key.chars().skip(hidden).collect::<String>()
        });
        library::save_agent(connection, provider.id, ending.as_deref()).map_err(|error| {
            format!(
                "{} connected, but StudySlime couldn't save it to your list. Add it again. ({error})",
                provider.name
            )
            .into()
        })
    })
    .await
}

#[tauri::command]
pub async fn remove_agent(
    database: State<'_, DatabasePath>,
    provider_id: String,
) -> Result<(), Problem> {
    with_database(database, move |connection| {
        providers::disconnect(&provider_id)?;
        Ok(library::remove_agent(connection, &provider_id)?)
    })
    .await
}
