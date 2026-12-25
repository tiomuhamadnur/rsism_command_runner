use crate::domain::errors::{AppError, AppResult};
use crate::domain::execution::LogLevel;
use crate::state::{AppState, ConfirmationKind};
use crate::export::render_evidence;
use crate::storage::execution_repository;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;

pub fn evidence_folder() -> PathBuf {
    crate::storage::database::evidence_dir()
}

pub fn suggest_evidence_filename(server_name: &str) -> String {
    let sanitized: String = server_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let sanitized = if sanitized.is_empty() {
        "SERVER".to_string()
    } else {
        sanitized
    };
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let stamp = now
        .format(&time::macros::format_description!(
            "[year][month][day]_[hour][minute][second]"
        ))
        .unwrap_or_else(|_| "00000000_000000".to_string());
    format!("RIM_EVIDENCE_{sanitized}_{stamp}.txt")
}

pub fn save_text(path: &Path, content: &str) -> AppResult<()> {
    if let Some(parent) = parent_dir(path) {
        fs::create_dir_all(parent).map_err(AppError::from)?;
    }
    fs::write(path, content).map_err(AppError::from)
}

pub fn evidence_for_execution(
    conn: &Connection,
    execution_id: &str,
) -> AppResult<(String, String)> {
    let record = execution_repository::list_executions(conn)?
        .into_iter()
        .find(|r| r.id == execution_id)
        .ok_or_else(|| AppError::Config("Execution tidak ditemukan di database.".to_string()))?;
    let items = execution_repository::list_items(conn, execution_id)?;
    let default_name = suggest_evidence_filename(&record.server_name_snapshot);
    Ok((default_name, render_evidence(&record, &items)))
}

pub fn request_evidence_export(state: &mut AppState, execution_id: &str) {
    let Some(conn) = state.db.as_ref() else {
        state.log(LogLevel::Error, "Database tidak tersedia untuk ekspor evidence.");
        return;
    };
    let (default_name, content) = match evidence_for_execution(conn, execution_id) {
        Ok(result) => result,
        Err(err) => {
            state.log(LogLevel::Error, format!("Gagal menyusun evidence: {err}"));
            return;
        }
    };
    let folder = evidence_folder();
    let _ = fs::create_dir_all(&folder);
    let chosen = rfd::FileDialog::new()
        .add_filter("Text files", &["txt"])
        .set_directory(&folder)
        .set_file_name(default_name)
        .save_file();
    let Some(path) = chosen else {
        return;
    };
    if path.exists() {
        state.confirmation = Some(ConfirmationKind::OverwriteFile {
            path,
            content,
            label: "Evidence",
        });
    } else {
        match save_text(&path, &content) {
            Ok(()) => state.log(LogLevel::Success, format!("Evidence disimpan: {}", path.display())),
            Err(err) => state.log(LogLevel::Error, format!("Gagal menyimpan evidence: {err}")),
        }
    }
}

fn parent_dir(path: &Path) -> Option<&Path> {
    path.parent().filter(|p| !p.as_os_str().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestion_sanitizes_and_includes_timestamp() {
        let name = suggest_evidence_filename("RHEL-01 / Prod");
        assert!(name.starts_with("RIM_EVIDENCE_RHEL-01___Prod_"));
        assert_eq!(name.len(), "RIM_EVIDENCE_RHEL-01___Prod_20261224_120000.txt".len());
        assert!(name.ends_with(".txt"));
    }

    #[test]
    fn empty_server_name_falls_back() {
        assert!(suggest_evidence_filename("  ").starts_with("RIM_EVIDENCE_SERVER_"));
    }

    #[test]
    fn evidence_for_execution_loads_snapshot_without_credentials() {
        use crate::storage::execution_repository::{self, ExecutionItemRecord, ExecutionRecord};
        use uuid::Uuid;

        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0003_multi_server.sql"))
            .unwrap();
        let id = Uuid::new_v4().to_string();
        let record = ExecutionRecord {
            id: id.clone(),
            batch_id: None,
            server_id: None,
            server_name_snapshot: "RHEL-01".into(),
            host_snapshot: "10.10.10.101".into(),
            port_snapshot: 22,
            username_snapshot: "admin".into(),
            started_at: "2026-12-24T14:05:30Z".into(),
            finished_at: Some("2026-12-24T14:05:32Z".into()),
            status: "success".into(),
            total_commands: 1,
            success_count: 1,
            failed_count: 0,
            skipped_count: 0,
        };
        let item = ExecutionItemRecord {
            id: "item-1".into(),
            execution_id: id.clone(),
            command_id: None,
            command_name_snapshot: "Check Disk".into(),
            command_snapshot: "df -h".into(),
            started_at: None,
            finished_at: None,
            duration_ms: 120,
            exit_code: Some(0),
            stdout: "Filesystem".into(),
            stderr: String::new(),
            status: "success".into(),
        };
        execution_repository::save_execution(&conn, &record, &[item]).unwrap();

        let (name, content) = evidence_for_execution(&conn, &id).unwrap();
        assert!(name.starts_with("RIM_EVIDENCE_RHEL-01_"));
        assert!(content.contains("df -h"));
        assert!(content.contains("Filesystem"));
        assert!(content.contains("Overall Status      : SUCCESS"));
        assert!(!content.to_lowercase().contains("password"));
    }
}
