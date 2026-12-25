use crate::domain::errors::AppResult;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;

pub fn app_dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
}

pub fn data_dir() -> PathBuf {
    app_dir().join("data")
}

pub fn db_path() -> PathBuf {
    data_dir().join("rim-runner.db")
}

pub fn evidence_dir() -> PathBuf {
    app_dir().join("evidence")
}

#[allow(dead_code)]
pub fn logs_dir() -> PathBuf {
    app_dir().join("logs")
}

pub fn now_iso() -> String {
    OffsetDateTime::now_utc()
        .format(&time::macros::format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second]Z"
        ))
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}

pub fn backup_database() -> AppResult<()> {
    let src = db_path();
    if !src.exists() {
        return Ok(());
    }
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let stamp = OffsetDateTime::now_local()
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .format(&time::macros::format_description!(
            "[year][month][day]_[hour][minute][second]"
        ))
        .unwrap_or_else(|_| "00000000_000000".to_string());
    let dest = dir.join(format!("rim-runner-backup-{stamp}.db"));
    std::fs::copy(&src, &dest)?;
    Ok(())
}

pub fn open_database() -> AppResult<Connection> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let path = db_path();
    let existed = path.exists();
    let conn = open_connection(&path)?;
    crate::storage::migrations::run(&conn, existed)?;
    Ok(conn)
}

pub fn open_existing_database() -> AppResult<Connection> {
    open_connection(&db_path())
}

pub fn open_connection_at(path: &Path) -> AppResult<Connection> {
    open_connection(path)
}

#[cfg(test)]
pub fn open_database_at(dir: &Path) -> AppResult<Connection> {
    let data = dir.join("data");
    std::fs::create_dir_all(&data)?;
    let path = data.join("rim-runner.db");
    let existed = path.exists();
    let conn = open_connection(&path)?;
    crate::storage::migrations::run(&conn, existed)?;
    Ok(conn)
}

fn open_connection(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
    Ok(conn)
}
