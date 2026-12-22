mod described;
mod reading;
mod writing;

use std::path::PathBuf;

use diesel::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    chat,
    database::{self, Problem},
    library, preparing,
    schema::exchanges,
};

pub use described::Tool;

const LOOKING_TOOLS: [&str; 4] = [
    "outline_resource",
    "read_resource",
    "survey_pages",
    "view_pages",
];
const RECORDED_CHARACTERS: usize = 300;

pub struct Output {
    pub text: String,
    pub images: Vec<String>,
}

impl From<String> for Output {
    fn from(text: String) -> Self {
        Self {
            text,
            images: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Job {
    Chat(i32),
    Preparing { resource_id: i32, last_page: i32 },
    Sorting,
}

pub struct Toolbox {
    pub database: PathBuf,
    pub job: Job,
}

fn parse<'a, T: Deserialize<'a>>(name: &str, arguments: &'a Value) -> Result<T, Problem> {
    T::deserialize(arguments).map_err(|error| {
        format!("The arguments for {name} are wrong: {error}. Correct them and call it again.")
            .into()
    })
}

impl Toolbox {
    pub fn tools(&self, reads_pictures: bool) -> Vec<Tool> {
        match self.job {
            Job::Chat(_) => described::all(),
            Job::Preparing { .. } => described::for_preparing(),
            Job::Sorting => Vec::new(),
        }
        .into_iter()
        .filter(|tool| reads_pictures || !tool.gives_pictures)
        .collect()
    }

    pub fn saved_changes(&self) -> Result<String, Problem> {
        let connection = &mut database::open(&self.database)?;
        Ok(match self.job {
            Job::Chat(exchange_id) => exchanges::table
                .find(exchange_id)
                .select(exchanges::changes)
                .first(connection)?,
            Job::Preparing { resource_id, .. } => {
                preparing::saved_changes(connection, resource_id)?
            }
            Job::Sorting => String::new(),
        })
    }

    pub fn is_finished(&self) -> Result<bool, Problem> {
        let Job::Preparing {
            resource_id,
            last_page,
        } = self.job
        else {
            return Ok(true);
        };
        Ok(preparing::is_done(
            &mut database::open(&self.database)?,
            resource_id,
            last_page,
        )?)
    }

    pub fn check_running(&self) -> Result<(), Problem> {
        self.ensure_running(&mut database::open(&self.database)?)
    }

    pub fn call(&self, name: &str, arguments: &Value) -> Result<Output, String> {
        self.run(name, arguments).map_err(|Problem(error)| error)
    }

    fn run(&self, name: &str, arguments: &Value) -> Result<Output, Problem> {
        if !self.tools(true).iter().any(|tool| tool.name == name) {
            return Err(format!("There is no tool called {name}.").into());
        }
        let connection = &mut database::open(&self.database)?;
        let about = |key| {
            arguments
                .get(key)
                .and_then(Value::as_i64)
                .and_then(|id| i32::try_from(id).ok())
        };
        self.ensure_running(connection)?;
        if let Job::Preparing { resource_id, .. } = self.job {
            let resource = library::resource(connection, resource_id)?;
            if about("resource_id").is_some_and(|id| id != resource_id)
                || about("subject_id").is_some_and(|id| id != resource.subject_id)
            {
                return Err(format!(
                    "Only work on resource {resource_id}, in subject {}.",
                    resource.subject_id
                )
                .into());
            }
        } else if let Some(resource_id) = about("resource_id")
            && LOOKING_TOOLS.contains(&name)
        {
            preparing::start_if_new(connection, resource_id)?;
        }
        match name {
            "view_pages" => {
                return reading::view_pages(connection, &self.database, &parse(name, arguments)?);
            }
            "survey_pages" => {
                return reading::survey_pages(connection, &self.database, &parse(name, arguments)?);
            }
            _ => {}
        }
        if let Some(text) = read(connection, name, arguments)? {
            return Ok(text.into());
        }
        connection.immediate_transaction(|connection| {
            self.ensure_running(connection)?;
            let result = match self.job {
                Job::Chat(exchange_id) => {
                    let result = write(connection, exchange_id, name, arguments)?;
                    chat::record_change(
                        connection,
                        exchange_id,
                        &change(name, arguments, &result),
                    )?;
                    result
                }
                Job::Preparing {
                    resource_id,
                    last_page,
                } => write_prepared(connection, resource_id, last_page, name, arguments)?,
                Job::Sorting => return Err("There are no tools for this message.".into()),
            };
            Ok(result.into())
        })
    }

    fn ensure_running(&self, connection: &mut SqliteConnection) -> Result<(), Problem> {
        match self.job {
            Job::Chat(exchange_id) => chat::ensure_waiting(connection, exchange_id),
            Job::Preparing { resource_id, .. } => preparing::ensure_wanted(connection, resource_id),
            Job::Sorting => Ok(()),
        }
    }
}

fn write_prepared(
    connection: &mut SqliteConnection,
    resource_id: i32,
    last_page: i32,
    name: &str,
    arguments: &Value,
) -> Result<String, Problem> {
    let job = Job::Preparing {
        resource_id,
        last_page,
    };
    let result = match name {
        "save_page_text" => writing::save_page_text(connection, &parse(name, arguments)?),
        "add_notes" => writing::add_notes(connection, job, &parse(name, arguments)?),
        "edit_note" => writing::edit_note(connection, job, &parse(name, arguments)?),
        "finish_pages" => {
            return writing::finish_pages(
                connection,
                resource_id,
                last_page,
                &parse(name, arguments)?,
            );
        }
        _ => Err(format!("There is no tool called {name}.").into()),
    }?;
    preparing::record_change(connection, resource_id, &change(name, arguments, &result))?;
    Ok(result)
}

fn read(
    connection: &mut SqliteConnection,
    name: &str,
    arguments: &Value,
) -> Result<Option<String>, Problem> {
    match name {
        "view_library" => reading::view_library(connection, &parse(name, arguments)?),
        "check_graph" => reading::check_graph(connection, &parse(name, arguments)?),
        "search_resources" => reading::search_resources(connection, &parse(name, arguments)?),
        "outline_resource" => reading::outline_resource(connection, &parse(name, arguments)?),
        "read_resource" => reading::read_resource(connection, &parse(name, arguments)?),
        "search_notes" => reading::search_notes(connection, &parse(name, arguments)?),
        "read_notes" => reading::read_notes(connection, &parse(name, arguments)?),
        "search_chats" => reading::search_chats(connection, &parse(name, arguments)?),
        _ => return Ok(None),
    }
    .map(Some)
}

fn write(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    name: &str,
    arguments: &Value,
) -> Result<String, Problem> {
    let job = Job::Chat(exchange_id);
    match name {
        "save_page_text" => writing::save_page_text(connection, &parse(name, arguments)?),
        "make_notes" => writing::make_notes(connection, &parse(name, arguments)?),
        "add_subject" => writing::add_subject(connection, &parse(name, arguments)?),
        "add_notes" => writing::add_notes(connection, job, &parse(name, arguments)?),
        "edit_note" => writing::edit_note(connection, job, &parse(name, arguments)?),
        "label_note" => writing::label_note(connection, &parse(name, arguments)?),
        "link_notes" => writing::link_notes(connection, &parse(name, arguments)?),
        "set_mastery" => writing::set_mastery(connection, &parse(name, arguments)?),
        "label_resource" => writing::label_resource(connection, &parse(name, arguments)?),
        "file_chat" => writing::file_chat(connection, exchange_id, &parse(name, arguments)?),
        "suggest_resource" => {
            writing::suggest_resource(connection, exchange_id, &parse(name, arguments)?)
        }
        _ => Err(format!("There is no tool called {name}.").into()),
    }
}

fn change(name: &str, arguments: &Value, result: &str) -> String {
    let arguments: String = arguments
        .to_string()
        .chars()
        .take(RECORDED_CHARACTERS)
        .collect();
    format!("- {name} {arguments}: {result}\n")
}
