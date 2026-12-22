use std::{error::Error, path::Path};

use diesel::{Connection, SqliteConnection, connection::SimpleConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub fn open(path: &Path) -> Result<SqliteConnection, Box<dyn Error + Send + Sync>> {
    let url = path
        .to_str()
        .ok_or("the app data folder path is not valid UTF-8")?;
    let mut connection = SqliteConnection::establish(url)?;
    connection.batch_execute(
        "PRAGMA busy_timeout = 10000; PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON",
    )?;
    Ok(connection)
}

pub fn update_tables(
    connection: &mut SqliteConnection,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    connection.run_pending_migrations(MIGRATIONS)?;
    Ok(())
}
