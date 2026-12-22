use diesel::prelude::*;
use serde::Deserialize;
use tauri::Url;

use super::Job;
use crate::{
    database::Problem,
    graph, library, passages, preparing,
    schema::{exchanges, sessions},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavePageText {
    resource_id: i32,
    pages: Vec<PageText>,
    replace: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageText {
    page: i32,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MakeNotes {
    resource_ids: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishPages {
    last_page: i32,
    summary: String,
    topics: Vec<Topic>,
    existing_note_ids: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Topic {
    page: i32,
    topic: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddSubject {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddNotes {
    subject_id: i32,
    notes: Vec<NewNote>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewNote {
    name: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditNote {
    note_id: i32,
    old_text: String,
    new_text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelNote {
    note_id: i32,
    name: Option<String>,
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkNotes {
    links: Vec<Links>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Links {
    from_note_id: i32,
    to_note_ids: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mastery {
    Known,
    Learning,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetMastery {
    note_ids: Vec<i32>,
    mastery: Mastery,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelResource {
    resource_id: i32,
    name: Option<String>,
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileChat {
    subject_id: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuggestResource {
    subject_id: i32,
    name: String,
    url: String,
}

fn all_or_some(done: Vec<String>, problems: Vec<String>) -> Result<String, Problem> {
    if done.is_empty() {
        Err(problems.join("\n").into())
    } else {
        Ok([done, problems].concat().join("\n"))
    }
}

pub fn save_page_text(
    connection: &mut SqliteConnection,
    arguments: &SavePageText,
) -> Result<String, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let last = resource
        .pages
        .ok_or_else(|| format!("{} is still being opened. Try again soon.", resource.name))?;
    let mut saved = Vec::new();
    let mut problems = Vec::new();
    for PageText { page, text } in &arguments.pages {
        if *page < 1 || *page > last {
            problems.push(format!("Page {page} not saved: there are {last} pages."));
        } else if text.trim().is_empty() {
            problems.push(format!("Page {page} not saved: it has no text."));
        } else if arguments.replace != Some(true)
            && passages::has_text(connection, resource.id, *page)?
        {
            problems.push(format!(
                "Page {page} not saved: it already has text. Set replace to true if that text is wrong."
            ));
        } else {
            passages::save_page(connection, resource.id, *page, text)?;
            saved.push(*page);
        }
    }
    let saved = if saved.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "Saved the text of pages: {}.",
            passages::ranges(&saved)
        )]
    };
    all_or_some(saved, problems)
}

pub fn make_notes(
    connection: &mut SqliteConnection,
    arguments: &MakeNotes,
) -> Result<String, Problem> {
    let mut started = Vec::new();
    let mut problems = Vec::new();
    for id in &arguments.resource_ids {
        let start = if preparing::is_paused_by_student(connection, *id)? {
            Err("the student paused its notes. Only they can carry on, with Make notes on the resource's page.".into())
        } else {
            preparing::start(connection, *id)
        };
        match start {
            Ok(()) => started.push(id.to_string()),
            Err(Problem(problem)) => problems.push(format!("Resource {id}: {problem}")),
        }
    }
    let started = if started.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "StudySlime makes the notes still missing for resources {} in the background, after this reply.",
            started.join(", ")
        )]
    };
    all_or_some(started, problems)
}

pub fn finish_pages(
    connection: &mut SqliteConnection,
    resource_id: i32,
    last_page: i32,
    arguments: &FinishPages,
) -> Result<String, Problem> {
    if preparing::is_done(connection, resource_id, last_page)? {
        return Err("Those pages are already finished. You are done.".into());
    }
    if arguments.last_page != last_page {
        return Err(format!("Your pages end at page {last_page}.").into());
    }
    let first_page = preparing::first_unfinished(connection, resource_id)?;
    let pictures = passages::without_text(connection, resource_id, first_page, last_page)?;
    if !pictures.is_empty() {
        return Err(format!(
            "These pages have no text yet: {}. Save it with save_page_text first, or [blank page] if there is nothing on them.",
            passages::ranges(&pictures)
        )
        .into());
    }
    if arguments.summary.trim().is_empty() || arguments.topics.is_empty() {
        return Err("Give a summary and at least one topic.".into());
    }
    let subject_id = library::resource(connection, resource_id)?.subject_id;
    for id in &arguments.existing_note_ids {
        if library::note(connection, *id)?.subject_id != subject_id {
            return Err(format!("Note {id} is in another subject.").into());
        }
        preparing::link(connection, *id, resource_id)?;
    }
    let topics = arguments
        .topics
        .iter()
        .map(|Topic { page, topic }| format!("- Page {page}: {topic}"))
        .collect::<Vec<_>>();
    let text = format!(
        "## Pages: {}\n\n{}\n\n{}",
        passages::ranges(&(first_page..=last_page).collect::<Vec<_>>()),
        arguments.summary.trim(),
        topics.join("\n")
    );
    preparing::finish(connection, resource_id, last_page, &text)?;
    Ok("Finished. You are done.".to_owned())
}

pub fn add_subject(
    connection: &mut SqliteConnection,
    arguments: &AddSubject,
) -> Result<String, Problem> {
    let id = library::add_subject(connection, &arguments.name)?;
    Ok(format!("Added subject {id}."))
}

pub fn add_notes(
    connection: &mut SqliteConnection,
    job: Job,
    arguments: &AddNotes,
) -> Result<String, Problem> {
    library::subject_name(connection, arguments.subject_id)?;
    let mut added = Vec::new();
    let mut problems = Vec::new();
    for NewNote { name, text } in &arguments.notes {
        let existing = library::subject_notes(connection, arguments.subject_id)?
            .into_iter()
            .find(|note| graph::is_named(note, name));
        if let Some(note) = existing {
            problems.push(format!(
                "Not added: note {} is already called {name}. Extend it with edit_note.",
                note.id
            ));
        } else if text.trim().is_empty() {
            problems.push(format!("Not added: {name} has no text."));
        } else {
            match library::add_note(connection, arguments.subject_id, name, text) {
                Ok(id) => {
                    credit(connection, job, id)?;
                    added.push(format!("Added note {id}: {name}."));
                }
                Err(Problem(problem)) => problems.push(format!("Not added: {name}. {problem}")),
            }
        }
    }
    all_or_some(added, problems)
}

pub fn edit_note(
    connection: &mut SqliteConnection,
    job: Job,
    arguments: &EditNote,
) -> Result<String, Problem> {
    let note = library::note(connection, arguments.note_id)?;
    if let Job::Preparing { resource_id, .. } = job {
        if !arguments.old_text.is_empty() {
            return Err("Only add to the end of this note. Leave old_text empty.".into());
        }
        if note.subject_id != library::resource(connection, resource_id)?.subject_id {
            return Err(format!("Note {} is in another subject. Leave it alone.", note.id).into());
        }
    }
    let text = edited(&note.text, &arguments.old_text, &arguments.new_text)?;
    library::edit_note(connection, note.id, &text)?;
    credit(connection, job, note.id)?;
    Ok(format!("Changed note {}.", note.id))
}

fn credit(connection: &mut SqliteConnection, job: Job, note_id: i32) -> Result<(), Problem> {
    match job {
        Job::Chat(exchange_id) => {
            diesel::update(exchanges::table.find(exchange_id))
                .set(exchanges::note_id.eq(note_id))
                .execute(connection)?;
        }
        Job::Preparing { resource_id, .. } => preparing::link(connection, note_id, resource_id)?,
        Job::Sorting => {}
    }
    Ok(())
}

pub fn label_note(
    connection: &mut SqliteConnection,
    arguments: &LabelNote,
) -> Result<String, Problem> {
    let notes = library::notes(connection)?;
    let note = library::note(connection, arguments.note_id)?;
    let name = arguments.name.as_deref().unwrap_or(&note.name).trim();
    let subject_id = arguments.subject_id.unwrap_or(note.subject_id);
    library::label_note(connection, note.id, subject_id, name)?;
    let mut relinked: usize = 0;
    for other in &notes {
        let is_linked = graph::links(&other.text).into_iter().any(|link| {
            graph::is_named(&note, link)
                && graph::linked_note(&notes, link, other.subject_id)
                    .is_some_and(|linked| linked.id == note.id)
        });
        let text = graph::relinked(&other.text, &note.name, name);
        if is_linked && text != other.text {
            library::edit_note(connection, other.id, &text)?;
            relinked = relinked.saturating_add(1);
        }
    }
    Ok(format!(
        "Note {} is now {name}, in subject {subject_id}. Updated its links in {relinked} notes.",
        note.id
    ))
}

pub fn link_notes(
    connection: &mut SqliteConnection,
    arguments: &LinkNotes,
) -> Result<String, Problem> {
    let mut done = Vec::new();
    let mut problems = Vec::new();
    for Links {
        from_note_id,
        to_note_ids,
    } in &arguments.links
    {
        let notes = library::notes(connection)?;
        let note = library::note(connection, *from_note_id)?;
        let links = graph::links(&note.text);
        let mut names = Vec::new();
        for id in to_note_ids {
            let Some(other) = notes.iter().find(|other| other.id == *id) else {
                problems.push(format!("Note {id} doesn't exist."));
                continue;
            };
            let is_reached = graph::linked_note(&notes, &other.name, note.subject_id)
                .is_some_and(|linked| linked.id == other.id);
            if other.id == note.id || !is_reached {
                problems.push(format!(
                    "Note {} can't link to note {id}: {}.",
                    note.id,
                    if other.id == note.id {
                        "it is the same note"
                    } else {
                        "another note has the same name. Rename one with label_note"
                    }
                ));
            } else if !links.iter().any(|link| graph::is_named(other, link))
                && !names.contains(&other.name.as_str())
            {
                names.push(other.name.as_str());
            }
        }
        if !names.is_empty() {
            library::edit_note(connection, note.id, &graph::with_links(&note.text, &names))?;
        }
        done.push(format!("Note {}: {} new links.", note.id, names.len()));
    }
    all_or_some(done, problems)
}

pub fn set_mastery(
    connection: &mut SqliteConnection,
    arguments: &SetMastery,
) -> Result<String, Problem> {
    let mastery = match arguments.mastery {
        Mastery::Known => "known",
        Mastery::Learning => "learning",
    };
    for id in &arguments.note_ids {
        library::set_mastery(connection, *id, mastery)?;
    }
    Ok(format!(
        "Marked {} notes as {mastery}.",
        arguments.note_ids.len()
    ))
}

pub fn label_resource(
    connection: &mut SqliteConnection,
    arguments: &LabelResource,
) -> Result<String, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let name = arguments.name.as_deref().unwrap_or(&resource.name).trim();
    let subject_id = arguments.subject_id.unwrap_or(resource.subject_id);
    library::label_resource(connection, resource.id, subject_id, name)?;
    Ok(format!(
        "Resource {} is now {name}, in subject {subject_id}.",
        resource.id
    ))
}

pub fn file_chat(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    arguments: &FileChat,
) -> Result<String, Problem> {
    let subject = library::subject_name(connection, arguments.subject_id)?;
    let session_id = exchanges::table
        .find(exchange_id)
        .select(exchanges::session_id)
        .first::<i32>(connection)?;
    let filed = diesel::update(sessions::table.find(session_id))
        .filter(sessions::subject_id.is_null())
        .filter(sessions::placed_by_student.eq(0))
        .set(sessions::subject_id.eq(arguments.subject_id))
        .execute(connection)?;
    if filed == 0 {
        return Err("This chat already has its place, so leave it there and carry on.".into());
    }
    diesel::update(exchanges::table.find(exchange_id))
        .set(exchanges::added_to_subject_id.eq(arguments.subject_id))
        .execute(connection)?;
    Ok(format!("Filed this chat into {subject}."))
}

pub fn suggest_resource(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    arguments: &SuggestResource,
) -> Result<String, Problem> {
    if !Url::parse(&arguments.url).is_ok_and(|url| url.scheme() == "https") {
        return Err("Give a full address that starts with https://.".into());
    }
    library::suggest_resource(
        connection,
        exchange_id,
        arguments.subject_id,
        &arguments.name,
        &arguments.url,
    )?;
    Ok("Suggested it. It is not in the library unless the student adds it.".to_owned())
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
        0 => Err("old_text isn't in the note. Copy it exactly from read_notes.".into()),
        count => Err(format!(
            "old_text appears {count} times. Include more of the text around it so it matches once."
        )
        .into()),
    }
}
