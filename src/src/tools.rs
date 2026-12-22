use std::path::PathBuf;

use diesel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    chat,
    database::{self, Problem},
    download,
    library::{self, NewResource},
    passages,
    schema::{exchanges, sessions},
    teaching,
};

pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
}

pub struct Toolbox {
    pub database: PathBuf,
    pub exchange_id: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ViewLibrary {
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchResources {
    query: String,
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadResource {
    resource_id: i32,
    page: i32,
    part: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OneNote {
    note_id: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddNote {
    subject_id: i32,
    name: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditNote {
    note_id: i32,
    old_text: String,
    new_text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileChat {
    subject_id: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddResource {
    subject_id: i32,
    name: String,
    url: String,
}

fn object(properties: &Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": properties, "required": required })
}

pub fn all() -> Vec<Tool> {
    let id = json!({ "type": "integer" });
    let text = json!({ "type": "string" });
    vec![
        Tool {
            name: "view_library",
            description: "List the student's subjects with their ids. With subject_id, list that subject's notes (id, known or learning, links) and resources (id, whether searchable).",
            parameters: object(&json!({ "subject_id": id }), &[]),
        },
        Tool {
            name: "search_resources",
            description: "Search the text of the student's resources by keywords. Returns the best passages with their resource and page. Leave out subject_id to search every subject.",
            parameters: object(&json!({ "query": text, "subject_id": id }), &["query"]),
        },
        Tool {
            name: "read_resource",
            description: "Read one page of a resource, counting from 1. Long pages come in parts: give part to read the next one.",
            parameters: object(
                &json!({ "resource_id": id, "page": id, "part": id }),
                &["resource_id", "page"],
            ),
        },
        Tool {
            name: "read_note",
            description: "Read the full text of a note.",
            parameters: object(&json!({ "note_id": id }), &["note_id"]),
        },
        Tool {
            name: "add_note",
            description: "Add a Markdown note about one concept to a subject. Link related notes in the text with [[Note name]]. Fails if the subject already has a note with that name.",
            parameters: object(
                &json!({ "subject_id": id, "name": text, "text": text }),
                &["subject_id", "name", "text"],
            ),
        },
        Tool {
            name: "edit_note",
            description: "Replace old_text with new_text in a note. old_text must match exactly one place, copied from read_note. Leave old_text empty to add new_text at the end.",
            parameters: object(
                &json!({ "note_id": id, "old_text": text, "new_text": text }),
                &["note_id", "old_text", "new_text"],
            ),
        },
        Tool {
            name: "mark_known",
            description: "Mark a note's concept as known, after the student has shown they understand it by answering questions well.",
            parameters: object(&json!({ "note_id": id }), &["note_id"]),
        },
        Tool {
            name: "file_chat",
            description: "File this general chat into the existing subject it is about.",
            parameters: object(&json!({ "subject_id": id }), &["subject_id"]),
        },
        Tool {
            name: "add_resource",
            description: "Download a public https page or file, up to 50 MB, into a subject's resources. Its text can be searched from the student's next message.",
            parameters: object(
                &json!({ "subject_id": id, "name": text, "url": text }),
                &["subject_id", "name", "url"],
            ),
        },
    ]
}

fn parse<'a, T: Deserialize<'a>>(name: &str, arguments: &'a Value) -> Result<T, Problem> {
    T::deserialize(arguments).map_err(|error| {
        format!("The arguments for {name} are wrong: {error}. Correct them and call it again.")
            .into()
    })
}

impl Toolbox {
    pub fn call(&self, name: &str, arguments: &Value) -> Result<String, String> {
        self.run(name, arguments).map_err(|Problem(error)| error)
    }

    fn run(&self, name: &str, arguments: &Value) -> Result<String, Problem> {
        let connection = &mut database::open(&self.database)?;
        chat::ensure_waiting(connection, self.exchange_id)?;
        match name {
            "view_library" => view_library(connection, &parse(name, arguments)?),
            "search_resources" => search_resources(connection, &parse(name, arguments)?),
            "read_resource" => read_resource(connection, &parse(name, arguments)?),
            "read_note" => read_note(connection, &parse(name, arguments)?),
            "add_note" => self.add_note(connection, &parse(name, arguments)?),
            "edit_note" => self.edit_note(connection, &parse(name, arguments)?),
            "mark_known" => mark_known(connection, &parse(name, arguments)?),
            "file_chat" => self.file_chat(connection, &parse(name, arguments)?),
            "add_resource" => self.add_resource(connection, &parse(name, arguments)?),
            _ => Err(format!("There is no tool called {name}.").into()),
        }
    }

    fn add_note(
        &self,
        connection: &mut SqliteConnection,
        arguments: &AddNote,
    ) -> Result<String, Problem> {
        if arguments.text.trim().is_empty() {
            return Err("The note has no text. Write it and call add_note again.".into());
        }
        connection.immediate_transaction(|connection| {
            let note_id = library::add_note(
                connection,
                arguments.subject_id,
                &arguments.name,
                &arguments.text,
            )?;
            self.show_note(connection, note_id)?;
            Ok(format!("Added note {note_id}."))
        })
    }

    fn edit_note(
        &self,
        connection: &mut SqliteConnection,
        arguments: &EditNote,
    ) -> Result<String, Problem> {
        connection.immediate_transaction(|connection| {
            let note = library::note(connection, arguments.note_id)?;
            let text = edited(&note.text, &arguments.old_text, &arguments.new_text)?;
            library::edit_note(connection, note.id, &text)?;
            self.show_note(connection, note.id)?;
            Ok(format!("Changed note {}.", note.id))
        })
    }

    fn show_note(&self, connection: &mut SqliteConnection, note_id: i32) -> Result<(), Problem> {
        diesel::update(exchanges::table.find(self.exchange_id))
            .set(exchanges::note_id.eq(note_id))
            .execute(connection)?;
        Ok(())
    }

    fn file_chat(
        &self,
        connection: &mut SqliteConnection,
        arguments: &FileChat,
    ) -> Result<String, Problem> {
        connection.immediate_transaction(|connection| {
            let subject = library::subject_name(connection, arguments.subject_id)?;
            let session_id = exchanges::table
                .find(self.exchange_id)
                .select(exchanges::session_id)
                .first::<i32>(connection)?;
            let filed = diesel::update(sessions::table.find(session_id))
                .filter(sessions::subject_id.is_null())
                .filter(sessions::placed_by_student.eq(0))
                .set(sessions::subject_id.eq(arguments.subject_id))
                .execute(connection)?;
            if filed == 0 {
                return Err(
                    "This chat already has its place, so leave it there and carry on.".into(),
                );
            }
            diesel::update(exchanges::table.find(self.exchange_id))
                .set(exchanges::added_to_subject_id.eq(arguments.subject_id))
                .execute(connection)?;
            Ok(format!("Filed this chat into {subject}."))
        })
    }

    fn add_resource(
        &self,
        connection: &mut SqliteConnection,
        arguments: &AddResource,
    ) -> Result<String, Problem> {
        library::subject_name(connection, arguments.subject_id)?;
        let download = download::fetch(&arguments.url)?;
        chat::ensure_waiting(connection, self.exchange_id)?;
        let resource_id = library::add_resource(
            connection,
            &NewResource {
                subject_id: arguments.subject_id,
                name: &arguments.name,
                media_type: &download.media_type,
                added_by: "agent",
                content: &download.content,
            },
        )?;
        Ok(format!(
            "Added resource {resource_id}. Its text can't be searched yet, only from the student's next message."
        ))
    }
}

fn view_library(
    connection: &mut SqliteConnection,
    arguments: &ViewLibrary,
) -> Result<String, Problem> {
    match arguments.subject_id {
        Some(id) => teaching::describe_subject(connection, id),
        None => teaching::describe_subjects(connection),
    }
}

fn search_resources(
    connection: &mut SqliteConnection,
    arguments: &SearchResources,
) -> Result<String, Problem> {
    if let Some(id) = arguments.subject_id {
        library::subject_name(connection, id)?;
    }
    let found = passages::search(connection, &arguments.query, arguments.subject_id)?;
    if found.is_empty() {
        return Ok(
            "Nothing matches. Try other keywords, or see what is searchable with view_library."
                .to_owned(),
        );
    }
    Ok(found
        .iter()
        .map(|passage| {
            format!(
                "{} (resource {}), page {}:\n{}",
                passage.resource_name, passage.resource_id, passage.page, passage.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n---\n\n"))
}

fn read_resource(
    connection: &mut SqliteConnection,
    arguments: &ReadResource,
) -> Result<String, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    if resource.reading != "read" {
        return Err(format!("{} has no text to read yet.", resource.name).into());
    }
    let part = arguments.part.unwrap_or(1).max(1);
    let page = passages::read(connection, resource.id, arguments.page, part)?;
    if page.text.is_empty() {
        return Err(format!(
            "There is no text at page {}, part {part}. That page has {} parts, and the last page with text is {}.",
            arguments.page, page.parts, page.last
        )
        .into());
    }
    Ok(format!(
        "{}, page {} of {}, part {part} of {}:\n{}",
        resource.name, arguments.page, page.last, page.parts, page.text
    ))
}

fn read_note(connection: &mut SqliteConnection, arguments: &OneNote) -> Result<String, Problem> {
    let note = library::note(connection, arguments.note_id)?;
    Ok(format!("{} ({})\n\n{}", note.name, note.mastery, note.text))
}

fn mark_known(connection: &mut SqliteConnection, arguments: &OneNote) -> Result<String, Problem> {
    library::mark_known(connection, arguments.note_id)?;
    Ok(format!("Marked note {} as known.", arguments.note_id))
}

fn edited(text: &str, old: &str, new: &str) -> Result<String, Problem> {
    if old.is_empty() {
        if new.trim().is_empty() {
            return Err("There is nothing to add. Give new_text.".into());
        }
        if text.trim().is_empty() {
            return Ok(new.to_owned());
        }
        return Ok(format!("{}\n\n{new}", text.trim_end()));
    }
    if old.trim() == text.trim() {
        return Err("Change part of the note, not all of it. Use a shorter old_text.".into());
    }
    match text.matches(old).count() {
        1 => Ok(text.replacen(old, new, 1)),
        0 => Err("old_text isn't in the note. Copy it exactly from read_note.".into()),
        count => Err(format!(
            "old_text appears {count} times. Include more of the text around it so it matches once."
        )
        .into()),
    }
}
