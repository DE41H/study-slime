use diesel::{QueryResult, prelude::*};

use crate::{
    database::Problem,
    graph,
    library::{self, Note, Resource},
    passages,
    preparing::{self, Preparation},
    schema::{notes, resources, sessions},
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
        .map(|subject| {
            let notes = notes::table
                .filter(notes::subject_id.eq(subject.id))
                .count()
                .get_result::<i64>(connection)?;
            let resources = resources::table
                .filter(resources::subject_id.eq(subject.id))
                .count()
                .get_result::<i64>(connection)?;
            Ok(format!(
                "- subject {}: {} (notes: {notes}, resources: {resources})",
                subject.id, subject.name
            ))
        })
        .collect::<QueryResult<Vec<_>>>()?;
    Ok(list(&subjects))
}

pub fn describe_subject(connection: &mut SqliteConnection, id: i32) -> Result<String, Problem> {
    let name = library::subject_name(connection, id)?;
    let notes = library::subject_notes(connection, id)?
        .iter()
        .map(describe_note)
        .collect::<Vec<_>>();
    let searchable = passages::searchable_pages(connection)?;
    let resources = library::subject_resources(connection, id)?
        .iter()
        .map(|resource| {
            let pages = searchable.get(&resource.id).copied().unwrap_or_default();
            let preparation = preparing::find(connection, resource.id)?;
            Ok(describe_resource(resource, pages, preparation.as_ref()))
        })
        .collect::<QueryResult<Vec<_>>>()?;
    Ok(format!(
        "Subject {id}: {name}\n\nNotes:\n{}\n\nResources:\n{}",
        list(&notes),
        list(&resources)
    ))
}

pub fn list(lines: &[String]) -> String {
    if lines.is_empty() {
        "- none".to_owned()
    } else {
        lines.join("\n")
    }
}

fn describe_note(note: &Note) -> String {
    let mut line = format!("- note {}: {} ({})", note.id, note.name, note.mastery);
    let links = graph::links(&note.text);
    if !links.is_empty() {
        line.push_str(", links to ");
        line.push_str(&links.join(", "));
    }
    line
}

fn describe_resource(
    resource: &Resource,
    searchable: i32,
    preparation: Option<&Preparation>,
) -> String {
    let reading = match resource.pages {
        None => "still being opened, try again soon".to_owned(),
        Some(0) => "this kind of file can't be read".to_owned(),
        Some(pages) if searchable == pages => format!("pages: {pages}, all searchable"),
        Some(pages) => {
            format!("pages: {pages}, searchable: {searchable}, the rest are only pictures")
        }
    };
    let made = preparation.map_or_else(String::new, |preparation| {
        let overview = preparation
            .overview_id
            .map_or_else(String::new, |id| format!(", overview: note {id}"));
        let progress = match preparation.state.as_str() {
            "ready" => "notes made".to_owned(),
            "paused" if preparation.is_paused_by_student() => format!(
                "the student paused its notes after page {}",
                preparation.pages_done
            ),
            "paused" => format!("notes stopped after page {}", preparation.pages_done),
            _ => format!("notes being made, page {} so far", preparation.pages_done),
        };
        format!("; {progress}{overview}")
    });
    format!(
        "- resource {}: {} ({reading}{made})",
        resource.id, resource.name
    )
}
