use std::{error::Error, fs, path::Path};

use diesel::{Connection, SqliteConnection, connection::SimpleConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub fn open(directory: &Path) -> Result<SqliteConnection, Box<dyn Error>> {
    fs::create_dir_all(directory)?;
    let path = directory.join("study-slime.db");
    let url = path
        .to_str()
        .ok_or("the app data folder path is not valid UTF-8")?;
    let mut connection = SqliteConnection::establish(url)?;
    connection.batch_execute("PRAGMA foreign_keys = ON")?;
    connection
        .run_pending_migrations(MIGRATIONS)
        .map_err(|error| -> Box<dyn Error> { error })?;
    Ok(connection)
}
