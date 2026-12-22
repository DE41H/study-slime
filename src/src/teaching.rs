use diesel::prelude::*;

use crate::{
    database::Problem,
    library::{self, Note, Resource},
    schema::sessions,
};

const TEACHING: &str = include_str!("teaching.md");

pub fn instructions(connection: &mut SqliteConnection, session_id: i32) -> Result<String, Problem> {
    let (subject_id, placed_by_student) = sessions::table
        .find(session_id)
        .select((sessions::subject_id, sessions::placed_by_student))
        .first::<(Option<i32>, i32)>(connection)?;
    let place = match subject_id {
        Some(id) => format!(
            "This chat belongs to this subject:\n\n{}",
            describe_subject(connection, id)?
        ),
        None if placed_by_student == 1 => {
            "This is a general chat, and the student chose to keep it that way. Don't file it."
                .to_owned()
        }
        None => "This is a general chat. It belongs to no subject yet.".to_owned(),
    };
    Ok(format!(
        "{TEACHING}\n# The student's library now\n\n{place}\n\nAll subjects:\n{}",
        describe_subjects(connection)?
    ))
}

pub fn describe_subjects(connection: &mut SqliteConnection) -> Result<String, Problem> {
    let subjects = library::subjects(connection)?
        .iter()
        .map(|subject| format!("- subject {}: {}", subject.id, subject.name))
        .collect::<Vec<_>>();
    Ok(list(&subjects))
}

pub fn describe_subject(connection: &mut SqliteConnection, id: i32) -> Result<String, Problem> {
    let name = library::subject_name(connection, id)?;
    let notes = library::subject_notes(connection, id)?
        .iter()
        .map(describe_note)
        .collect::<Vec<_>>();
    let resources = library::subject_resources(connection, id)?
        .iter()
        .map(describe_resource)
        .collect::<Vec<_>>();
    Ok(format!(
        "Subject {id}: {name}\n\nNotes:\n{}\n\nResources:\n{}",
        list(&notes),
        list(&resources)
    ))
}

fn list(lines: &[String]) -> String {
    if lines.is_empty() {
        "- none yet".to_owned()
    } else {
        lines.join("\n")
    }
}

fn describe_note(note: &Note) -> String {
    let mut line = format!("- note {}: {} ({})", note.id, note.name, note.mastery);
    let links = note
        .text
        .split("[[")
        .skip(1)
        .filter_map(|rest| rest.split_once("]]"))
        .map(|(name, _)| name)
        .collect::<Vec<_>>();
    if !links.is_empty() {
        line.push_str(", links to ");
        line.push_str(&links.join(", "));
    }
    line
}

fn describe_resource(resource: &Resource) -> String {
    let reading = match resource.reading.as_str() {
        "read" => "searchable",
        "unreadable" => "has no readable text",
        _ => "not searchable yet",
    };
    format!("- resource {}: {} ({reading})", resource.id, resource.name)
}
