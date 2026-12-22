use std::{path::PathBuf, time::Duration};

use diesel::{QueryResult, prelude::*, upsert::excluded};
use serde::Serialize;

use crate::{
    database::{self, Problem},
    graph, library, passages,
    providers::{Fit, Request, Router, Unanswered},
    schema::{note_resources, notes, preparations},
    teaching,
    tools::{Job, Toolbox},
};

const INSTRUCTIONS: &str = include_str!("preparing.md");
const PICTURES_AT_ONCE: i32 = 12;
const TEXT_PAGES_AT_ONCE: i32 = 24;

#[derive(Serialize, Queryable, Selectable)]
#[serde(rename_all = "camelCase")]
pub struct Preparation {
    resource_id: i32,
    pub state: String,
    pub pages_done: i32,
    pub overview_id: Option<i32>,
    pub problem: Option<String>,
}

impl Preparation {
    pub fn is_paused_by_student(&self) -> bool {
        self.state == "paused" && self.problem.is_none()
    }
}

#[derive(Serialize, Queryable)]
#[serde(rename_all = "camelCase")]
pub struct NoteResource {
    note_id: i32,
    resource_id: i32,
}

pub struct Section {
    pub first_page: i32,
    pub last_page: i32,
    pub pictures: Vec<i32>,
}

pub fn all(connection: &mut SqliteConnection) -> QueryResult<Vec<Preparation>> {
    preparations::table
        .select(Preparation::as_select())
        .order(preparations::resource_id)
        .load(connection)
}

pub fn find(
    connection: &mut SqliteConnection,
    resource_id: i32,
) -> QueryResult<Option<Preparation>> {
    preparations::table
        .find(resource_id)
        .select(Preparation::as_select())
        .first(connection)
        .optional()
}

pub fn first_unfinished(connection: &mut SqliteConnection, resource_id: i32) -> QueryResult<i32> {
    Ok(find(connection, resource_id)?
        .map_or(0, |preparation| preparation.pages_done)
        .saturating_add(1))
}

pub fn is_done(
    connection: &mut SqliteConnection,
    resource_id: i32,
    last_page: i32,
) -> QueryResult<bool> {
    Ok(first_unfinished(connection, resource_id)? > last_page)
}

pub fn is_paused_by_student(
    connection: &mut SqliteConnection,
    resource_id: i32,
) -> QueryResult<bool> {
    Ok(
        find(connection, resource_id)?
            .is_some_and(|preparation| preparation.is_paused_by_student()),
    )
}

pub fn saved_changes(connection: &mut SqliteConnection, resource_id: i32) -> QueryResult<String> {
    preparations::table
        .find(resource_id)
        .select(preparations::changes)
        .first(connection)
}

pub fn record_change(
    connection: &mut SqliteConnection,
    resource_id: i32,
    change: &str,
) -> QueryResult<()> {
    diesel::update(preparations::table.find(resource_id))
        .set(preparations::changes.eq(preparations::changes.concat(change)))
        .execute(connection)?;
    Ok(())
}

pub fn note_resources(connection: &mut SqliteConnection) -> QueryResult<Vec<NoteResource>> {
    note_resources::table
        .order((note_resources::resource_id, note_resources::note_id))
        .load(connection)
}

pub fn link(connection: &mut SqliteConnection, note_id: i32, resource_id: i32) -> QueryResult<()> {
    diesel::insert_or_ignore_into(note_resources::table)
        .values((
            note_resources::note_id.eq(note_id),
            note_resources::resource_id.eq(resource_id),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn start_if_new(connection: &mut SqliteConnection, resource_id: i32) -> Result<(), Problem> {
    let has_pages = library::resource(connection, resource_id)?
        .pages
        .is_some_and(|pages| pages > 0);
    if has_pages {
        diesel::insert_or_ignore_into(preparations::table)
            .values(preparations::resource_id.eq(resource_id))
            .execute(connection)?;
    }
    Ok(())
}

pub fn start(connection: &mut SqliteConnection, resource_id: i32) -> Result<(), Problem> {
    let resource = library::resource(connection, resource_id)?;
    match resource.pages {
        None => return Err(format!("{} is still being opened.", resource.name).into()),
        Some(0) => return Err(format!("{} can't be read.", resource.name).into()),
        Some(_) => start_if_new(connection, resource_id)?,
    }
    diesel::update(preparations::table.find(resource_id))
        .filter(preparations::state.eq("paused"))
        .set((
            preparations::state.eq("wanted"),
            preparations::problem.eq(None::<String>),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn pause(
    connection: &mut SqliteConnection,
    resource_id: i32,
    problem: Option<&str>,
) -> QueryResult<()> {
    diesel::update(preparations::table.find(resource_id))
        .filter(preparations::state.eq("wanted"))
        .set((
            preparations::state.eq("paused"),
            preparations::problem.eq(problem),
        ))
        .execute(connection)?;
    Ok(())
}

fn explain_wait(
    connection: &mut SqliteConnection,
    resource_id: i32,
    problem: &str,
) -> QueryResult<()> {
    diesel::update(preparations::table.find(resource_id))
        .filter(preparations::state.eq("wanted"))
        .set(preparations::problem.eq(problem))
        .execute(connection)?;
    Ok(())
}

pub fn ensure_wanted(connection: &mut SqliteConnection, resource_id: i32) -> Result<(), Problem> {
    if find(connection, resource_id)?.is_some_and(|preparation| preparation.state == "wanted") {
        Ok(())
    } else {
        Err("The student stopped this. Don't call any more tools.".into())
    }
}

pub fn next_section(
    connection: &mut SqliteConnection,
    resource_id: i32,
) -> Result<Option<Section>, Problem> {
    let pages = library::resource(connection, resource_id)?
        .pages
        .unwrap_or_default();
    let done = find(connection, resource_id)?.map_or(0, |preparation| preparation.pages_done);
    if done >= pages {
        return Ok(None);
    }
    let first_page = done.saturating_add(1);
    let end = |length: i32| done.saturating_add(length).min(pages);
    let last_page = end(PICTURES_AT_ONCE);
    let pictures = passages::without_text(connection, resource_id, first_page, last_page)?;
    if !pictures.is_empty() {
        return Ok(Some(Section {
            first_page,
            last_page,
            pictures,
        }));
    }
    let longest = end(TEXT_PAGES_AT_ONCE);
    let next_picture = passages::without_text(connection, resource_id, last_page, longest)?
        .first()
        .copied();
    Ok(Some(Section {
        first_page,
        last_page: next_picture.map_or(longest, |page| page.saturating_sub(1)),
        pictures,
    }))
}

pub fn finish(
    connection: &mut SqliteConnection,
    resource_id: i32,
    last_page: i32,
    text: &str,
) -> Result<(), Problem> {
    let resource = library::resource(connection, resource_id)?;
    let linked = notes::table
        .inner_join(note_resources::table)
        .filter(note_resources::resource_id.eq(resource_id))
        .order(notes::id)
        .select((notes::id, notes::name))
        .load::<(i32, String)>(connection)?;
    let overview = find(connection, resource_id)?.and_then(|preparation| preparation.overview_id);
    let id = if let Some(id) = overview {
        id
    } else {
        let stem = resource
            .name
            .rsplit_once('.')
            .map_or(resource.name.as_str(), |(stem, _)| stem)
            .replace(['[', ']'], "");
        let is_taken = library::subject_notes(connection, resource.subject_id)?
            .iter()
            .any(|note| graph::is_named(note, &stem));
        let name = if is_taken || stem.trim().is_empty() {
            format!("Overview of resource {resource_id}")
        } else {
            stem
        };
        library::add_note(connection, resource.subject_id, &name, "")?
    };
    let old = library::note(connection, id)?.text;
    let already = graph::links(&old)
        .into_iter()
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    let names = linked
        .iter()
        .filter(|(note_id, name)| *note_id != id && !already.contains(&name.to_lowercase()))
        .map(|(_, name)| format!("[[{name}]]"))
        .collect::<Vec<_>>();
    let mut new = [old.trim_end(), text].join("\n\n").trim_start().to_owned();
    if !names.is_empty() {
        new.push_str("\n\nConcepts: ");
        new.push_str(&names.join(", "));
    }
    library::edit_note(connection, id, &new)?;
    link(connection, id, resource_id)?;
    let state = if resource.pages.is_some_and(|pages| last_page >= pages) {
        "ready"
    } else {
        "wanted"
    };
    diesel::insert_into(preparations::table)
        .values((
            preparations::resource_id.eq(resource_id),
            preparations::state.eq(state),
            preparations::pages_done.eq(last_page),
            preparations::overview_id.eq(id),
        ))
        .on_conflict(preparations::resource_id)
        .do_update()
        .set((
            preparations::state.eq(excluded(preparations::state)),
            preparations::pages_done.eq(excluded(preparations::pages_done)),
            preparations::overview_id.eq(excluded(preparations::overview_id)),
            preparations::problem.eq(None::<String>),
            preparations::changes.eq(""),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn prepare_next(database: PathBuf, router: &Router) -> Result<Option<Duration>, Problem> {
    let connection = &mut database::open(&database)?;
    let next = preparations::table
        .filter(preparations::state.eq("wanted"))
        .order(preparations::resource_id.desc())
        .select(preparations::resource_id)
        .first(connection)
        .optional()?;
    if let Some(resource_id) = next
        && let Err(Unanswered { problem, rest }) =
            prepare(connection, database, router, resource_id)
    {
        if rest.is_some() {
            explain_wait(connection, resource_id, &problem)?;
            return Ok(rest);
        }
        pause(connection, resource_id, Some(&problem))?;
    }
    Ok(None)
}

fn prepare(
    connection: &mut SqliteConnection,
    database: PathBuf,
    router: &Router,
    resource_id: i32,
) -> Result<(), Unanswered> {
    let resource = library::resource(connection, resource_id)?;
    let section = next_section(connection, resource_id)?
        .ok_or_else(|| Problem::from("It has no pages left."))?;
    let agent_ids = library::agent_ids(connection).map_err(Problem::from)?;
    let request = Request {
        instructions: INSTRUCTIONS.to_owned(),
        earlier: Vec::new(),
        question: format!(
            "Make notes from pages {} to {} of resource {resource_id}, {}.\nPages that are only pictures: {}.\n\nWhat the subject has now:\n\n{}",
            section.first_page,
            section.last_page,
            resource.name,
            passages::ranges(&section.pictures),
            teaching::describe_subject(connection, resource.subject_id)?,
        ),
        fit: Fit::Quick,
        needs_pictures: !section.pictures.is_empty(),
    };
    let toolbox = Toolbox {
        database,
        job: Job::Preparing {
            resource_id,
            last_page: section.last_page,
        },
    };
    let answered = router.reply(&agent_ids, &request, &toolbox);
    if toolbox.is_finished()? {
        return Ok(());
    }
    answered.map(drop)
}
