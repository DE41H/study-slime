use std::collections::{HashMap, HashSet};

use diesel::{
    QueryResult,
    prelude::*,
    sql_query,
    sql_types::{BigInt, Integer, Nullable, Text},
    upsert::excluded,
};

use crate::{
    database::Problem,
    library, preparing,
    schema::{page_counts, resources},
};

const PASSAGE_CHARACTERS: usize = 1500;
const PASSAGES_FOUND: i64 = 6;
const PASSAGES_READ: i64 = 8;
const MOST_SEARCH_WORDS: usize = 40;
const BREAKS: [&[&str]; 3] = [
    &["\n\n", "\r\n\r\n"],
    &[". ", "? ", "! ", ".\n", "?\n", "!\n", "。", "।"],
    &["\n", " "],
];

#[derive(QueryableByName)]
pub struct Passage {
    #[diesel(sql_type = Integer)]
    pub resource_id: i32,
    #[diesel(sql_type = Text)]
    pub resource_name: String,
    #[diesel(sql_type = Integer)]
    pub page: i32,
    #[diesel(sql_type = Text)]
    pub text: String,
}

#[derive(QueryableByName)]
pub struct PageText {
    #[diesel(sql_type = Integer)]
    pub page: i32,
    #[diesel(sql_type = Text)]
    pub text: String,
}

#[derive(QueryableByName)]
struct Searchable {
    #[diesel(sql_type = Integer)]
    resource_id: i32,
    #[diesel(sql_type = Integer)]
    pages: i32,
}

#[derive(QueryableByName)]
struct PassageCount {
    #[diesel(sql_type = BigInt)]
    passages: i64,
}

pub struct Part {
    pub passages: Vec<PageText>,
    pub parts: i64,
}

fn passage_end(window: &str) -> usize {
    BREAKS
        .iter()
        .find_map(|marks| {
            marks
                .iter()
                .filter_map(|mark| window.rfind(mark).map(|at| at.saturating_add(mark.len())))
                .max()
                .filter(|end| end.saturating_mul(2) > window.len())
        })
        .unwrap_or(window.len())
}

fn split(page: &str) -> Vec<&str> {
    let mut passages = Vec::new();
    let mut rest = page.trim();
    while let Some((window, _)) = rest
        .char_indices()
        .nth(PASSAGE_CHARACTERS)
        .and_then(|(end, _)| rest.split_at_checked(end))
    {
        let (passage, remaining) = rest.split_at(passage_end(window));
        passages.push(passage.trim_end());
        rest = remaining.trim_start();
    }
    if !rest.is_empty() {
        passages.push(rest);
    }
    passages
}

fn without_watermarks(pages: &[String]) -> Vec<&str> {
    let mut pages_with = HashMap::<&str, HashSet<usize>>::new();
    for (number, page) in pages.iter().enumerate() {
        for line in page.lines() {
            pages_with.entry(line.trim()).or_default().insert(number);
        }
    }
    let is_repeated = |line: &str| {
        pages_with.get(line.trim()).is_some_and(|numbers| {
            numbers.len() > 1 && numbers.len().saturating_mul(2) > pages.len()
        })
    };
    pages
        .iter()
        .map(|page| {
            if page.lines().all(is_repeated) {
                ""
            } else {
                page.as_str()
            }
        })
        .collect()
}

fn insert(
    connection: &mut SqliteConnection,
    resource_id: i32,
    page: i32,
    text: &str,
) -> QueryResult<()> {
    for passage in split(text) {
        sql_query("INSERT INTO passages (text, resource_id, page) VALUES (?, ?, ?)")
            .bind::<Text, _>(passage)
            .bind::<Integer, _>(resource_id)
            .bind::<Integer, _>(page)
            .execute(connection)?;
    }
    Ok(())
}

fn set_reading(
    connection: &mut SqliteConnection,
    resource_id: i32,
    reading: &str,
) -> QueryResult<()> {
    diesel::update(resources::table.find(resource_id))
        .filter(resources::reading.ne(reading))
        .set(resources::reading.eq(reading))
        .execute(connection)?;
    Ok(())
}

pub fn index(
    connection: &mut SqliteConnection,
    resource_id: i32,
    pages: &[String],
) -> Result<(), Problem> {
    connection.immediate_transaction(|connection| {
        let resource = library::resource(connection, resource_id)?;
        sql_query("DELETE FROM passages WHERE resource_id = ?")
            .bind::<Integer, _>(resource_id)
            .execute(connection)?;
        let texts = if resource.media_type.starts_with("application/pdf") {
            without_watermarks(pages)
        } else {
            pages.iter().map(String::as_str).collect()
        };
        for (page, text) in (1_i32..).zip(&texts) {
            insert(connection, resource_id, page, text)?;
        }
        let count = i32::try_from(pages.len()).map_err(|_| "That file has too many pages.")?;
        diesel::insert_into(page_counts::table)
            .values((
                page_counts::resource_id.eq(resource_id),
                page_counts::pages.eq(count),
            ))
            .on_conflict(page_counts::resource_id)
            .do_update()
            .set(page_counts::pages.eq(excluded(page_counts::pages)))
            .execute(connection)?;
        let reading = if texts.iter().all(|text| text.trim().is_empty()) {
            "unreadable"
        } else {
            "read"
        };
        set_reading(connection, resource_id, reading)?;
        if resource.reading == "waiting" && !library::agent_ids(connection)?.is_empty() {
            preparing::start_if_new(connection, resource_id)?;
        }
        Ok(())
    })
}

pub fn has_text(
    connection: &mut SqliteConnection,
    resource_id: i32,
    page: i32,
) -> QueryResult<bool> {
    Ok(count(connection, resource_id, page, page)? > 0)
}

pub fn ranges(pages: &[i32]) -> String {
    if pages.is_empty() {
        return "none".to_owned();
    }
    pages
        .chunk_by(|one, next| one.saturating_add(1) == *next)
        .filter_map(|run| match run {
            [] => None,
            [page] => Some(page.to_string()),
            [first, .., last] => Some(format!("{first}-{last}")),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn without_text(
    connection: &mut SqliteConnection,
    resource_id: i32,
    first_page: i32,
    last_page: i32,
) -> QueryResult<Vec<i32>> {
    let with_text = page_beginnings(connection, resource_id, 0)?
        .into_iter()
        .map(|beginning| beginning.page)
        .collect::<HashSet<_>>();
    Ok((first_page..=last_page)
        .filter(|page| !with_text.contains(page))
        .collect())
}

pub fn save_page(
    connection: &mut SqliteConnection,
    resource_id: i32,
    page: i32,
    text: &str,
) -> QueryResult<()> {
    sql_query("DELETE FROM passages WHERE resource_id = ? AND page = ?")
        .bind::<Integer, _>(resource_id)
        .bind::<Integer, _>(page)
        .execute(connection)?;
    insert(connection, resource_id, page, text)?;
    set_reading(connection, resource_id, "read")
}

pub fn searchable_pages(connection: &mut SqliteConnection) -> QueryResult<HashMap<i32, i32>> {
    Ok(sql_query(
        "SELECT resource_id, count(DISTINCT page) AS pages FROM passages GROUP BY resource_id",
    )
    .load::<Searchable>(connection)?
    .into_iter()
    .map(|Searchable { resource_id, pages }| (resource_id, pages))
    .collect())
}

pub fn page_beginnings(
    connection: &mut SqliteConnection,
    resource_id: i32,
    characters: i32,
) -> QueryResult<Vec<PageText>> {
    sql_query(
        "SELECT page, substr(text, 1, ?) AS text FROM passages WHERE rowid IN \
         (SELECT min(rowid) FROM passages WHERE resource_id = ? GROUP BY page) ORDER BY page",
    )
    .bind::<Integer, _>(characters)
    .bind::<Integer, _>(resource_id)
    .load(connection)
}

fn count(
    connection: &mut SqliteConnection,
    resource_id: i32,
    first_page: i32,
    last_page: i32,
) -> QueryResult<i64> {
    Ok(sql_query(
        "SELECT count(*) AS passages FROM passages \
         WHERE resource_id = ? AND page BETWEEN ? AND ?",
    )
    .bind::<Integer, _>(resource_id)
    .bind::<Integer, _>(first_page)
    .bind::<Integer, _>(last_page)
    .get_result::<PassageCount>(connection)?
    .passages)
}

pub fn search(
    connection: &mut SqliteConnection,
    query: &str,
    subject_id: Option<i32>,
) -> QueryResult<Vec<Passage>> {
    let words = query
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .take(MOST_SEARCH_WORDS)
        .map(|word| format!("\"{word}\""))
        .collect::<Vec<_>>();
    if words.is_empty() {
        return Ok(Vec::new());
    }
    sql_query(
        "SELECT passages.resource_id, resources.name AS resource_name, passages.page, passages.text \
         FROM passages JOIN resources ON resources.id = passages.resource_id \
         WHERE passages MATCH ? AND resources.subject_id = ifnull(?, resources.subject_id) \
         ORDER BY bm25(passages) LIMIT ?",
    )
    .bind::<Text, _>(words.join(" OR "))
    .bind::<Nullable<Integer>, _>(subject_id)
    .bind::<BigInt, _>(PASSAGES_FOUND)
    .load(connection)
}

pub fn read(
    connection: &mut SqliteConnection,
    resource_id: i32,
    first_page: i32,
    last_page: i32,
    part: i64,
) -> QueryResult<Part> {
    let passages = count(connection, resource_id, first_page, last_page)?;
    Ok(Part {
        passages: sql_query(
            "SELECT page, text FROM passages WHERE resource_id = ? AND page BETWEEN ? AND ? \
             ORDER BY page, rowid LIMIT ? OFFSET ?",
        )
        .bind::<Integer, _>(resource_id)
        .bind::<Integer, _>(first_page)
        .bind::<Integer, _>(last_page)
        .bind::<BigInt, _>(PASSAGES_READ)
        .bind::<BigInt, _>(part.saturating_sub(1).saturating_mul(PASSAGES_READ))
        .load(connection)?,
        parts: passages.saturating_add(PASSAGES_READ - 1) / PASSAGES_READ,
    })
}
