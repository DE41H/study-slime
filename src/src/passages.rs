use diesel::{
    QueryResult,
    prelude::*,
    sql_query,
    sql_types::{BigInt, Integer, Nullable, Text},
};

use crate::{database::Problem, library, schema::resources};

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
struct PageText {
    #[diesel(sql_type = Text)]
    text: String,
}

#[derive(QueryableByName)]
struct PageSize {
    #[diesel(sql_type = BigInt)]
    passages: i64,
    #[diesel(sql_type = Integer)]
    last_page: i32,
}

pub struct Page {
    pub text: String,
    pub parts: i64,
    pub last: i32,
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

pub fn index(
    connection: &mut SqliteConnection,
    resource_id: i32,
    pages: &[String],
) -> Result<(), Problem> {
    connection.immediate_transaction(|connection| {
        library::resource(connection, resource_id)?;
        sql_query("DELETE FROM passages WHERE resource_id = ?")
            .bind::<Integer, _>(resource_id)
            .execute(connection)?;
        for (page, text) in (1_i32..).zip(pages) {
            for passage in split(text) {
                sql_query("INSERT INTO passages (text, resource_id, page) VALUES (?, ?, ?)")
                    .bind::<Text, _>(passage)
                    .bind::<Integer, _>(resource_id)
                    .bind::<Integer, _>(page)
                    .execute(connection)?;
            }
        }
        let reading = if pages.iter().all(|page| page.trim().is_empty()) {
            "unreadable"
        } else {
            "read"
        };
        diesel::update(resources::table.find(resource_id))
            .set(resources::reading.eq(reading))
            .execute(connection)?;
        Ok(())
    })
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
    page: i32,
    part: i64,
) -> QueryResult<Page> {
    let size = sql_query(
        "SELECT ifnull(sum(page = ?), 0) AS passages, ifnull(max(page), 0) AS last_page \
         FROM passages WHERE resource_id = ?",
    )
    .bind::<Integer, _>(page)
    .bind::<Integer, _>(resource_id)
    .get_result::<PageSize>(connection)?;
    let passages = sql_query(
        "SELECT text FROM passages WHERE resource_id = ? AND page = ? \
         ORDER BY rowid LIMIT ? OFFSET ?",
    )
    .bind::<Integer, _>(resource_id)
    .bind::<Integer, _>(page)
    .bind::<BigInt, _>(PASSAGES_READ)
    .bind::<BigInt, _>(part.saturating_sub(1).saturating_mul(PASSAGES_READ))
    .load::<PageText>(connection)?;
    Ok(Page {
        text: passages
            .into_iter()
            .map(|passage| passage.text)
            .collect::<Vec<_>>()
            .join("\n\n"),
        parts: size.passages.saturating_add(PASSAGES_READ - 1) / PASSAGES_READ,
        last: size.last_page,
    })
}
