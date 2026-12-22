use std::collections::{HashMap, HashSet};

use diesel::{
    QueryResult,
    dsl::sql,
    prelude::*,
    result::{DatabaseErrorKind, Error},
    sql_types::BigInt,
};
use serde::Serialize;

use crate::{
    database::Problem,
    merge::merged,
    preparing::{self, NoteResource, Preparation},
    providers::PROVIDERS,
    schema::{agents, exchanges, notes, page_counts, resources, sessions, subjects, suggestions},
};

pub const LARGEST_RESOURCE: usize = 50 * 1024 * 1024;
const LONGEST_NAME: usize = 200;

#[derive(Serialize, Queryable)]
pub struct Subject {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Queryable, Selectable)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: i32,
    pub subject_id: i32,
    pub name: String,
    pub text: String,
    pub mastery: String,
}

#[derive(Serialize, Queryable, Selectable)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    pub id: i32,
    pub subject_id: i32,
    pub name: String,
    pub media_type: String,
    added_by: String,
    pub reading: String,
    #[diesel(select_expression = page_count())]
    pub pages: Option<i32>,
}

#[diesel::dsl::auto_type]
fn page_count() -> _ {
    page_counts::table
        .filter(page_counts::resource_id.eq(resources::id))
        .select(page_counts::pages)
        .single_value()
}

#[derive(Serialize, Queryable, Selectable)]
#[serde(rename_all = "camelCase")]
struct Exchange {
    id: i32,
    question: String,
    agent_name: Option<String>,
    answer: Option<String>,
    error: Option<String>,
    note_id: Option<i32>,
    added_to_subject_id: Option<i32>,
}

#[derive(Serialize, Queryable)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    id: i32,
    exchange_id: i32,
    pub subject_id: i32,
    pub name: String,
    pub url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    id: i32,
    subject_id: Option<i32>,
    name: String,
    exchanges: Vec<Exchange>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Agent {
    name: String,
    id: String,
    key_ending: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AvailableProvider {
    id: &'static str,
    name: &'static str,
    needs_key: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    subjects: Vec<Subject>,
    notes: Vec<Note>,
    resources: Vec<Resource>,
    note_resources: Vec<NoteResource>,
    preparations: Vec<Preparation>,
    sessions: Vec<Session>,
    suggestions: Vec<Suggestion>,
    agents: Vec<Agent>,
    providers: Vec<AvailableProvider>,
}

#[derive(Insertable)]
#[diesel(table_name = resources)]
pub struct NewResource<'a> {
    pub subject_id: i32,
    pub name: &'a str,
    pub media_type: &'a str,
    pub added_by: &'a str,
    pub content: &'a [u8],
}

pub fn valid_name(name: &str) -> Result<&str, Problem> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a name.".into());
    }
    if name.chars().count() > LONGEST_NAME || name.contains(['\n', '\r']) {
        return Err(
            format!("Use a name on one line, with at most {LONGEST_NAME} characters.").into(),
        );
    }
    Ok(name)
}

fn unless_taken<T>(result: QueryResult<T>, message: String) -> Result<T, Problem> {
    match result {
        Err(Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)) => Err(message.into()),
        other => Ok(other?),
    }
}

fn load_sessions(connection: &mut SqliteConnection) -> QueryResult<Vec<Session>> {
    let mut by_session = HashMap::<i32, Vec<Exchange>>::new();
    for (session_id, exchange) in exchanges::table
        .select((exchanges::session_id, Exchange::as_select()))
        .order(exchanges::id)
        .load(connection)?
    {
        by_session.entry(session_id).or_default().push(exchange);
    }
    Ok(sessions::table
        .select((sessions::id, sessions::subject_id, sessions::name))
        .order(sessions::id.desc())
        .load::<(i32, Option<i32>, String)>(connection)?
        .into_iter()
        .map(|(id, subject_id, name)| Session {
            id,
            subject_id,
            name,
            exchanges: by_session.remove(&id).unwrap_or_default(),
        })
        .collect())
}

pub fn agent_ids(connection: &mut SqliteConnection) -> QueryResult<Vec<String>> {
    agents::table
        .select(agents::id)
        .order(agents::id)
        .load(connection)
}

fn load_agents(connection: &mut SqliteConnection) -> QueryResult<Vec<Agent>> {
    Ok(agents::table
        .order(agents::id)
        .load::<(String, Option<String>)>(connection)?
        .into_iter()
        .map(|(id, key_ending)| Agent {
            name: PROVIDERS
                .iter()
                .find(|provider| provider.id == id)
                .map_or_else(|| id.clone(), |provider| provider.name.to_owned()),
            id,
            key_ending,
        })
        .collect())
}

pub fn load(connection: &mut SqliteConnection) -> Result<Library, Problem> {
    connection.transaction(|connection| {
        Ok(Library {
            subjects: subjects(connection)?,
            notes: notes(connection)?,
            resources: resources::table
                .select(Resource::as_select())
                .order(resources::id)
                .load(connection)?,
            note_resources: preparing::note_resources(connection)?,
            preparations: preparing::all(connection)?,
            sessions: load_sessions(connection)?,
            suggestions: suggestions::table.order(suggestions::id).load(connection)?,
            agents: load_agents(connection)?,
            providers: PROVIDERS
                .iter()
                .map(|provider| AvailableProvider {
                    id: provider.id,
                    name: provider.name,
                    needs_key: provider.needs_key,
                })
                .collect(),
        })
    })
}

pub fn subjects(connection: &mut SqliteConnection) -> QueryResult<Vec<Subject>> {
    subjects::table.order(subjects::id).load(connection)
}

pub fn subject_name(connection: &mut SqliteConnection, id: i32) -> Result<String, Problem> {
    subjects::table
        .find(id)
        .select(subjects::name)
        .first(connection)
        .optional()?
        .ok_or_else(|| "That subject doesn't exist. Choose one from your subjects.".into())
}

pub fn subject_id_named(connection: &mut SqliteConnection, name: &str) -> QueryResult<Option<i32>> {
    subjects::table
        .filter(subjects::name.eq(name))
        .select(subjects::id)
        .first(connection)
        .optional()
}

pub fn add_subject(connection: &mut SqliteConnection, name: &str) -> Result<i32, Problem> {
    let name = valid_name(name)?;
    unless_taken(
        diesel::insert_into(subjects::table)
            .values(subjects::name.eq(name))
            .returning(subjects::id)
            .get_result(connection),
        format!("You already have a subject called {name}."),
    )
}

pub fn note(connection: &mut SqliteConnection, id: i32) -> Result<Note, Problem> {
    notes::table
        .find(id)
        .first(connection)
        .optional()?
        .ok_or_else(|| "That note doesn't exist. Choose one from the subject's notes.".into())
}

pub fn notes(connection: &mut SqliteConnection) -> QueryResult<Vec<Note>> {
    notes::table.order(notes::id).load(connection)
}

pub fn subject_notes(connection: &mut SqliteConnection, subject_id: i32) -> QueryResult<Vec<Note>> {
    notes::table
        .filter(notes::subject_id.eq(subject_id))
        .order(notes::id)
        .load(connection)
}

fn valid_note_name(name: &str) -> Result<&str, Problem> {
    let name = valid_name(name)?;
    if name.contains(['[', ']']) {
        return Err(
            "Use a note name without square brackets, so other notes can link to it.".into(),
        );
    }
    Ok(name)
}

pub fn add_note(
    connection: &mut SqliteConnection,
    subject_id: i32,
    name: &str,
    text: &str,
) -> Result<i32, Problem> {
    let name = valid_note_name(name)?;
    let subject = subject_name(connection, subject_id)?;
    unless_taken(
        diesel::insert_into(notes::table)
            .values((
                notes::subject_id.eq(subject_id),
                notes::name.eq(name),
                notes::text.eq(text),
            ))
            .returning(notes::id)
            .get_result(connection),
        format!("{subject} already has a note called {name}."),
    )
}

pub fn edit_note(connection: &mut SqliteConnection, id: i32, text: &str) -> Result<(), Problem> {
    note(connection, id)?;
    diesel::update(notes::table.find(id))
        .set(notes::text.eq(text))
        .execute(connection)?;
    Ok(())
}

pub fn label_note(
    connection: &mut SqliteConnection,
    id: i32,
    subject_id: i32,
    name: &str,
) -> Result<(), Problem> {
    let name = valid_note_name(name)?;
    let subject = subject_name(connection, subject_id)?;
    unless_taken(
        diesel::update(notes::table.find(id))
            .set((notes::subject_id.eq(subject_id), notes::name.eq(name)))
            .execute(connection),
        format!("{subject} already has a note called {name}."),
    )?;
    Ok(())
}

pub fn save_typed_note(
    connection: &mut SqliteConnection,
    id: i32,
    base: &str,
    text: &str,
) -> Result<(), Problem> {
    connection.immediate_transaction(|connection| {
        let stored = note(connection, id)?.text;
        edit_note(connection, id, &merged(base, &stored, text))
    })
}

pub fn set_mastery(
    connection: &mut SqliteConnection,
    id: i32,
    mastery: &str,
) -> Result<(), Problem> {
    note(connection, id)?;
    diesel::update(notes::table.find(id))
        .set(notes::mastery.eq(mastery))
        .execute(connection)?;
    Ok(())
}

pub fn resource(connection: &mut SqliteConnection, id: i32) -> Result<Resource, Problem> {
    resources::table
        .find(id)
        .select(Resource::as_select())
        .first(connection)
        .optional()?
        .ok_or_else(|| {
            "That resource doesn't exist. Choose one from the subject's resources.".into()
        })
}

pub fn subject_resources(
    connection: &mut SqliteConnection,
    subject_id: i32,
) -> QueryResult<Vec<Resource>> {
    resources::table
        .filter(resources::subject_id.eq(subject_id))
        .select(Resource::as_select())
        .order(resources::id)
        .load(connection)
}

pub fn add_resource(
    connection: &mut SqliteConnection,
    resource: &NewResource,
) -> Result<i32, Problem> {
    let name = valid_name(resource.name)?;
    if resource.content.is_empty() {
        return Err(format!("{name} is empty. Choose another file.").into());
    }
    if resource.content.len() > LARGEST_RESOURCE {
        return Err(format!("{name} is larger than 50 MB. Choose a smaller file.").into());
    }
    subject_name(connection, resource.subject_id)?;
    Ok(diesel::insert_into(resources::table)
        .values(NewResource { name, ..*resource })
        .returning(resources::id)
        .get_result(connection)?)
}

pub fn label_resource(
    connection: &mut SqliteConnection,
    id: i32,
    subject_id: i32,
    name: &str,
) -> Result<(), Problem> {
    let name = valid_name(name)?;
    subject_name(connection, subject_id)?;
    diesel::update(resources::table.find(id))
        .set((
            resources::subject_id.eq(subject_id),
            resources::name.eq(name),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn resource_content(connection: &mut SqliteConnection, id: i32) -> Result<Vec<u8>, Problem> {
    resource(connection, id)?;
    Ok(resources::table
        .find(id)
        .select(resources::content)
        .first(connection)?)
}

pub fn remove_resource(connection: &mut SqliteConnection, id: i32) -> Result<(), Problem> {
    resource(connection, id)?;
    diesel::delete(resources::table.find(id)).execute(connection)?;
    Ok(())
}

pub fn suggest_resource(
    connection: &mut SqliteConnection,
    exchange_id: i32,
    subject_id: i32,
    name: &str,
    url: &str,
) -> Result<(), Problem> {
    let name = valid_name(name)?;
    subject_name(connection, subject_id)?;
    diesel::insert_into(suggestions::table)
        .values((
            suggestions::exchange_id.eq(exchange_id),
            suggestions::subject_id.eq(subject_id),
            suggestions::name.eq(name),
            suggestions::url.eq(url),
        ))
        .execute(connection)?;
    Ok(())
}

pub fn suggestion(connection: &mut SqliteConnection, id: i32) -> Result<Suggestion, Problem> {
    suggestions::table
        .find(id)
        .first(connection)
        .optional()?
        .ok_or_else(|| "That suggestion was already added.".into())
}

pub fn accept_suggestion(
    connection: &mut SqliteConnection,
    id: i32,
    resource: &NewResource,
) -> Result<(), Problem> {
    connection.immediate_transaction(|connection| {
        suggestion(connection, id)?;
        add_resource(connection, resource)?;
        diesel::delete(suggestions::table.find(id)).execute(connection)?;
        Ok(())
    })
}

pub fn stored_files(connection: &mut SqliteConnection) -> QueryResult<HashSet<(String, i64)>> {
    resources::table
        .select((resources::name, sql::<BigInt>("length(content)")))
        .load(connection)
        .map(HashSet::from_iter)
}

pub fn save_agent(
    connection: &mut SqliteConnection,
    id: &str,
    key_ending: Option<&str>,
) -> QueryResult<()> {
    diesel::replace_into(agents::table)
        .values((agents::id.eq(id), agents::key_ending.eq(key_ending)))
        .execute(connection)?;
    Ok(())
}

pub fn remove_agent(connection: &mut SqliteConnection, id: &str) -> QueryResult<()> {
    diesel::delete(agents::table.find(id)).execute(connection)?;
    Ok(())
}
