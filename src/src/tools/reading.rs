use std::path::Path;

use diesel::prelude::*;
use serde::Deserialize;

use super::Output;
use crate::{
    database::Problem,
    graph,
    library::{self, Note},
    passages,
    pictures::{self, Wanted},
    schema::{exchanges, sessions},
    teaching,
};

const MOST_PAGES_VIEWED: usize = 4;
const PAGES_PER_SHEET: i32 = 12;
const SHEETS_PER_SURVEY: i32 = 3;
const PAGES_OUTLINED: usize = 150;
const BEGINNING_CHARACTERS: i32 = 100;
const MATCHES_FOUND: usize = 8;
const CHARACTERS_AROUND_MATCH: usize = 200;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewLibrary {
    subject_ids: Option<Vec<i32>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckGraph {
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    query: String,
    subject_id: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutlineResource {
    resource_id: i32,
    first_page: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadResource {
    resource_id: i32,
    page: i32,
    last_page: Option<i32>,
    part: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurveyPages {
    resource_id: i32,
    first_page: i32,
    last_page: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewPages {
    resource_id: i32,
    pages: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadNotes {
    note_ids: Vec<i32>,
}

pub fn view_library(
    connection: &mut SqliteConnection,
    arguments: &ViewLibrary,
) -> Result<String, Problem> {
    let Some(ids) = &arguments.subject_ids else {
        return teaching::describe_subjects(connection);
    };
    let subjects = ids
        .iter()
        .map(|id| teaching::describe_subject(connection, *id))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(subjects.join("\n\n"))
}

fn check_subject(
    connection: &mut SqliteConnection,
    subject_id: Option<i32>,
) -> Result<(), Problem> {
    if let Some(id) = subject_id {
        library::subject_name(connection, id)?;
    }
    Ok(())
}

pub fn check_graph(
    connection: &mut SqliteConnection,
    arguments: &CheckGraph,
) -> Result<String, Problem> {
    check_subject(connection, arguments.subject_id)?;
    let notes = library::notes(connection)?;
    let mut broken = Vec::new();
    let mut links = Vec::new();
    for note in &notes {
        for name in graph::links(&note.text) {
            match graph::linked_note(&notes, name, note.subject_id) {
                Some(other) if other.id != note.id => links.push((note.id, other.id)),
                Some(_) => {}
                None => broken.push((note, name)),
            }
        }
    }
    links.sort_unstable();
    links.dedup();
    let is_checked = |note: &Note| {
        arguments
            .subject_id
            .is_none_or(|subject_id| subject_id == note.subject_id)
    };
    let checked = notes
        .iter()
        .filter(|note| is_checked(note))
        .collect::<Vec<_>>();
    let touches = |note: &Note| {
        links
            .iter()
            .any(|(from, to)| *from == note.id || *to == note.id)
    };
    let describe = |note: &Note| format!("- note {}: {}", note.id, note.name);
    let broken = broken
        .iter()
        .filter(|(note, _)| is_checked(note))
        .map(|(note, name)| format!("{} links to [[{name}]]", describe(note)))
        .collect::<Vec<_>>();
    let unlinked = checked
        .iter()
        .filter(|note| !touches(note))
        .map(|note| describe(note))
        .collect::<Vec<_>>();
    let empty = checked
        .iter()
        .filter(|note| note.text.trim().is_empty())
        .map(|note| describe(note))
        .collect::<Vec<_>>();
    let link_count = links
        .iter()
        .filter(|(from, to)| {
            checked
                .iter()
                .any(|note| note.id == *from || note.id == *to)
        })
        .count();
    Ok(format!(
        "{} notes, {link_count} links.\n\nLinks to notes that don't exist:\n{}\n\nNotes with no links:\n{}\n\nEmpty notes:\n{}",
        checked.len(),
        teaching::list(&broken),
        teaching::list(&unlinked),
        teaching::list(&empty),
    ))
}

pub fn search_resources(
    connection: &mut SqliteConnection,
    arguments: &Search,
) -> Result<String, Problem> {
    check_subject(connection, arguments.subject_id)?;
    let found = passages::search(connection, &arguments.query, arguments.subject_id)?;
    if found.is_empty() {
        return Ok(
            "Nothing matches. Try other keywords. Pages that are only pictures can't be searched: view_library shows which resources have them, and survey_pages or view_pages shows what they say."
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

pub fn outline_resource(
    connection: &mut SqliteConnection,
    arguments: &OutlineResource,
) -> Result<String, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let count = resource
        .pages
        .ok_or_else(|| format!("{} is still being opened. Try again soon.", resource.name))?;
    let first = arguments.first_page.unwrap_or(1).max(1);
    let beginnings = passages::page_beginnings(connection, resource.id, BEGINNING_CHARACTERS)?;
    let without_text = (first..=count)
        .filter(|page| beginnings.iter().all(|beginning| beginning.page != *page))
        .collect::<Vec<_>>();
    let with_text = beginnings
        .iter()
        .filter(|beginning| beginning.page >= first)
        .collect::<Vec<_>>();
    let mut lines = with_text
        .iter()
        .take(PAGES_OUTLINED)
        .map(|beginning| {
            let words = beginning.text.split_whitespace().collect::<Vec<_>>();
            format!("- page {}: {}", beginning.page, words.join(" "))
        })
        .collect::<Vec<_>>();
    if let Some(next) = with_text.get(PAGES_OUTLINED) {
        lines.push(format!("More from first_page {}.", next.page));
    }
    Ok(format!(
        "{}, {count} pages.\n\nPages with no text, which need view_pages: {}\n\nHow the other pages begin:\n{}",
        resource.name,
        passages::ranges(&without_text),
        teaching::list(&lines),
    ))
}

pub fn read_resource(
    connection: &mut SqliteConnection,
    arguments: &ReadResource,
) -> Result<String, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let first = arguments.page;
    let last = arguments.last_page.unwrap_or(first);
    let part = arguments.part.unwrap_or(1).max(1);
    let read = passages::read(connection, resource.id, first, last, part)?;
    if read.passages.is_empty() {
        return Err(if read.parts > 0 {
            format!("The last part is {}.", read.parts)
        } else {
            format!(
                "{} has no text there. {}",
                resource.name,
                match resource.pages {
                    Some(count) if first > count => format!("It has {count} pages."),
                    Some(_) => "Look at them with view_pages.".to_owned(),
                    None => "It is still being opened. Try again soon.".to_owned(),
                }
            )
        }
        .into());
    }
    let mut lines = vec![format!("{}, part {part} of {}", resource.name, read.parts)];
    let mut page = 0;
    for passage in &read.passages {
        if passage.page != page {
            page = passage.page;
            lines.push(format!("Page {page}:"));
        }
        lines.push(passage.text.clone());
    }
    Ok(lines.join("\n\n"))
}

pub fn survey_pages(
    connection: &mut SqliteConnection,
    database: &Path,
    arguments: &SurveyPages,
) -> Result<Output, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let count = resource
        .pages
        .ok_or_else(|| format!("{} is still being opened. Try again soon.", resource.name))?;
    let first = arguments.first_page.max(1);
    if first > count {
        return Err(format!("{} has {count} pages.", resource.name).into());
    }
    let last = first
        .saturating_add(PAGES_PER_SHEET.saturating_mul(SHEETS_PER_SURVEY))
        .saturating_sub(1)
        .min(arguments.last_page.unwrap_or(count).max(first))
        .min(count);
    let images = (first..=last)
        .collect::<Vec<_>>()
        .chunks(usize::try_from(PAGES_PER_SHEET).unwrap_or(usize::MAX))
        .filter_map(|sheet| Some((*sheet.first()?, *sheet.last()?)))
        .map(|(first_page, last_page)| {
            pictures::draw(
                database,
                &Wanted {
                    resource_id: resource.id,
                    first_page,
                    last_page,
                },
            )
        })
        .collect::<Result<_, _>>()?;
    Ok(Output {
        text: format!(
            "{}, pages {first} to {last} of {count}. Each page has its number in the corner.",
            resource.name
        ),
        images,
    })
}

pub fn view_pages(
    connection: &mut SqliteConnection,
    database: &Path,
    arguments: &ViewPages,
) -> Result<Output, Problem> {
    let resource = library::resource(connection, arguments.resource_id)?;
    let pages = &arguments.pages;
    if pages.is_empty() || pages.len() > MOST_PAGES_VIEWED {
        return Err(format!("Give 1 to {MOST_PAGES_VIEWED} pages.").into());
    }
    let last = resource.pages.unwrap_or(i32::MAX);
    if pages.iter().any(|page| *page < 1 || *page > last) {
        return Err(format!("{} has {last} pages, counting from 1.", resource.name).into());
    }
    let images = pages
        .iter()
        .map(|page| {
            pictures::draw(
                database,
                &Wanted {
                    resource_id: resource.id,
                    first_page: *page,
                    last_page: *page,
                },
            )
        })
        .collect::<Result<_, _>>()?;
    let shown = pages
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    Ok(Output {
        text: format!("{}, in this order: page {shown}.", resource.name),
        images,
    })
}

pub fn read_notes(
    connection: &mut SqliteConnection,
    arguments: &ReadNotes,
) -> Result<String, Problem> {
    let notes = arguments
        .note_ids
        .iter()
        .map(|id| {
            let note = library::note(connection, *id)?;
            Ok(format!(
                "Note {id}: {} ({})\n\n{}",
                note.name, note.mastery, note.text
            ))
        })
        .collect::<Result<Vec<_>, Problem>>()?;
    Ok(notes.join("\n\n---\n\n"))
}

pub fn search_notes(
    connection: &mut SqliteConnection,
    arguments: &Search,
) -> Result<String, Problem> {
    check_subject(connection, arguments.subject_id)?;
    let notes = library::notes(connection)?
        .into_iter()
        .filter(|note| arguments.subject_id.is_none_or(|id| id == note.subject_id))
        .map(|note| {
            let label = format!(
                "Note {} in subject {}: {} ({})",
                note.id, note.subject_id, note.name, note.mastery
            );
            (label, format!("{}\n{}", note.name, note.text))
        })
        .collect::<Vec<_>>();
    Ok(best_matches(&arguments.query, &notes))
}

pub fn search_chats(
    connection: &mut SqliteConnection,
    arguments: &Search,
) -> Result<String, Problem> {
    check_subject(connection, arguments.subject_id)?;
    let chats = exchanges::table
        .inner_join(sessions::table)
        .filter(exchanges::answer.is_not_null())
        .select((
            sessions::subject_id,
            sessions::name,
            exchanges::question,
            exchanges::answer.assume_not_null(),
        ))
        .order(exchanges::id.desc())
        .load::<(Option<i32>, String, String, String)>(connection)?
        .into_iter()
        .filter(|(subject_id, ..)| {
            arguments.subject_id.is_none() || arguments.subject_id == *subject_id
        })
        .map(|(_, name, question, answer)| {
            let name: String = name.chars().take(80).collect();
            (
                format!("In the chat “{name}”"),
                format!("Student: {question}\nYou: {answer}"),
            )
        })
        .collect::<Vec<_>>();
    Ok(best_matches(&arguments.query, &chats))
}

fn best_matches(query: &str, items: &[(String, String)]) -> String {
    let words = query
        .to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut found = items
        .iter()
        .filter_map(|(label, text)| {
            let lowercase = text.to_lowercase();
            let matching = words
                .iter()
                .filter(|word| lowercase.contains(*word))
                .count();
            (matching > 0).then_some((matching, label, text))
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|(matching, ..)| usize::MAX.saturating_sub(*matching));
    if found.is_empty() {
        return "Nothing matches. Try other keywords.".to_owned();
    }
    found
        .into_iter()
        .take(MATCHES_FOUND)
        .map(|(_, label, text)| format!("{label}\n{}", around_match(text, &words)))
        .collect::<Vec<_>>()
        .join("\n\n---\n\n")
}

fn around_match(text: &str, words: &[String]) -> String {
    let characters = text.chars().collect::<Vec<_>>();
    let lowercase = characters
        .iter()
        .map(|character| character.to_lowercase().next().unwrap_or(*character))
        .collect::<Vec<_>>();
    let start = words
        .iter()
        .filter_map(|word| {
            let word = word.chars().collect::<Vec<_>>();
            lowercase
                .windows(word.len())
                .position(|window| window == word)
        })
        .min()
        .unwrap_or_default()
        .saturating_sub(CHARACTERS_AROUND_MATCH);
    let shown: String = characters
        .iter()
        .skip(start)
        .take(CHARACTERS_AROUND_MATCH.saturating_mul(2))
        .collect();
    let before = if start > 0 { "…" } else { "" };
    let is_cut = characters.len() > start.saturating_add(CHARACTERS_AROUND_MATCH.saturating_mul(2));
    let after = if is_cut { "…" } else { "" };
    format!("{before}{}{after}", shown.trim())
}
