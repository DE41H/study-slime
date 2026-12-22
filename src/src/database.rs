use std::path::Path;

use diesel::{Connection, SqliteConnection, connection::SimpleConnection, result::Error};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use serde::Serialize;

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

#[derive(Debug, Serialize)]
pub struct Problem(pub String);

impl From<String> for Problem {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<&str> for Problem {
    fn from(message: &str) -> Self {
        Self(message.to_owned())
    }
}

impl From<Error> for Problem {
    fn from(error: Error) -> Self {
        Self(format!(
            "StudySlime couldn't use its saved data. Try again. ({error})"
        ))
    }
}

pub fn open(path: &Path) -> Result<SqliteConnection, Problem> {
    let url = path.to_str().ok_or(
        "StudySlime can't use its data folder, because the folder's path has unusual characters.",
    )?;
    let mut connection = SqliteConnection::establish(url)
        .map_err(|error| format!("StudySlime couldn't open its saved data. ({error})"))?;
    connection.batch_execute(
        "PRAGMA busy_timeout = 10000; PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON",
    )?;
    Ok(connection)
}

pub fn update_tables(connection: &mut SqliteConnection) -> Result<(), Problem> {
    connection
        .run_pending_migrations(MIGRATIONS)
        .map_err(|error| format!("StudySlime couldn't prepare its saved data. ({error})"))?;
    Ok(())
}
