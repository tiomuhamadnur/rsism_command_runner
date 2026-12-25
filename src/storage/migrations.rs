use crate::domain::errors::AppResult;
use crate::storage::database::backup_database;
use rusqlite::Connection;

pub const LATEST_VERSION: i64 = 2;

pub fn run(conn: &Connection, was_existing: bool) -> AppResult<()> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);")?;
    let current: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_version",
        [],
        |row| row.get(0),
    )?;
    if current >= LATEST_VERSION {
        return Ok(());
    }

    if was_existing && current > 0 {
        backup_database()?;
    }

    for version in (current + 1)..=LATEST_VERSION {
        let sql = sql_for(version);
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            [version],
        )?;
        tx.commit()?;
    }
    Ok(())
}

fn sql_for(version: i64) -> &'static str {
    match version {
        1 => include_str!("../../migrations/0001_initial.sql"),
        2 => include_str!("../../migrations/0002_credential_store.sql"),
        _ => "",
    }
}
