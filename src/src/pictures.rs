use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

use diesel::{QueryResult, prelude::*};
use serde::{Deserialize, Serialize};

use crate::{
    database::{self, Problem},
    schema::pictures,
};

pub const PICTURE_TYPE: &str = "image/jpeg";
const DRAWING_TIMEOUT: Duration = Duration::from_mins(1);
const POLL_PAUSE: Duration = Duration::from_millis(150);

#[derive(Serialize, Deserialize, Queryable, Insertable)]
#[diesel(table_name = pictures)]
#[serde(rename_all = "camelCase")]
pub struct Wanted {
    pub resource_id: i32,
    pub first_page: i32,
    pub last_page: i32,
}

#[derive(Deserialize, Queryable, AsChangeset)]
#[diesel(table_name = pictures)]
pub struct Picture {
    image: Option<String>,
    problem: Option<String>,
}

pub fn clear(connection: &mut SqliteConnection) -> QueryResult<()> {
    diesel::delete(pictures::table).execute(connection)?;
    Ok(())
}

pub fn wanted(connection: &mut SqliteConnection) -> QueryResult<Option<Wanted>> {
    pictures::table
        .filter(pictures::image.is_null())
        .filter(pictures::problem.is_null())
        .select((
            pictures::resource_id,
            pictures::first_page,
            pictures::last_page,
        ))
        .first(connection)
        .optional()
}

pub fn save(
    connection: &mut SqliteConnection,
    wanted: &Wanted,
    picture: &Picture,
) -> QueryResult<()> {
    diesel::update(pictures::table.find((wanted.resource_id, wanted.first_page, wanted.last_page)))
        .set(picture)
        .execute(connection)?;
    Ok(())
}

pub fn draw(database: &Path, wanted: &Wanted) -> Result<String, Problem> {
    let connection = &mut database::open(database)?;
    let picture = pictures::table.find((wanted.resource_id, wanted.first_page, wanted.last_page));
    diesel::delete(picture.filter(pictures::problem.is_not_null())).execute(connection)?;
    diesel::insert_or_ignore_into(pictures::table)
        .values(wanted)
        .execute(connection)?;
    let started = Instant::now();
    while started.elapsed() < DRAWING_TIMEOUT {
        let drawn = picture
            .select((pictures::image, pictures::problem))
            .first::<Picture>(connection)
            .optional()?
            .ok_or("That resource was removed.")?;
        match drawn {
            Picture {
                image: Some(image), ..
            } => return Ok(image),
            Picture {
                problem: Some(problem),
                ..
            } => return Err(problem.into()),
            Picture { .. } => thread::sleep(POLL_PAUSE),
        }
    }
    diesel::delete(picture.filter(pictures::image.is_null())).execute(connection)?;
    Err("StudySlime took too long to draw those pages. Ask for fewer, or try again.".into())
}
