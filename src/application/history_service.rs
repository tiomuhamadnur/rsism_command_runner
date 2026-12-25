use crate::domain::errors::AppResult;
use crate::domain::execution::LogLevel;
use crate::state::AppState;
use crate::storage::execution_repository::{self, ExecutionRecord};
use rusqlite::Connection;

pub const DEFAULT_RETENTION: usize = 500;

#[allow(dead_code)]
pub fn open_history(state: &mut AppState) {
    if let Err(err) = reload_history(state) {
        state.log(LogLevel::Error, format!("Gagal memuat history: {err}"));
    }
    state.history_open = true;
}

pub fn close_history(state: &mut AppState) {
    state.history_open = false;
}

pub fn reload_history(state: &mut AppState) -> AppResult<()> {
    let Some(conn) = state.db.as_ref() else {
        state.history_records.clear();
        state.history_items.clear();
        return Ok(());
    };
    apply_retention(conn, DEFAULT_RETENTION)?;
    state.history_records = execution_repository::list_executions(conn)?;
    if let Some(id) = state.history_selected_id.clone() {
        state.history_items = execution_repository::list_items(conn, &id)?;
    }
    Ok(())
}

pub fn select_execution(state: &mut AppState, execution_id: String) {
    if state.history_selected_id.as_deref() == Some(execution_id.as_str()) {
        return;
    }
    state.history_selected_id = Some(execution_id.clone());
    state.history_items.clear();
    let Some(conn) = state.db.as_ref() else {
        return;
    };
    match execution_repository::list_items(conn, &execution_id) {
        Ok(items) => state.history_items = items,
        Err(err) => state.log(LogLevel::Error, format!("Gagal memuat detail execution: {err}")),
    }
}

pub fn visible_history(state: &AppState) -> Vec<&ExecutionRecord> {
    let date = state.history_filters.date.trim();
    state
        .history_records
        .iter()
        .filter(|record| {
            if let Some(server) = &state.history_filters.server
                && record.server_name_snapshot != *server
            {
                return false;
            }
            date.is_empty()
                || crate::export::txt_exporter::format_timestamp(Some(&record.started_at))
                    .starts_with(date)
        })
        .collect()
}

pub fn server_options(state: &AppState) -> Vec<String> {
    let mut names: Vec<String> = state
        .history_records
        .iter()
        .map(|r| r.server_name_snapshot.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}

pub fn apply_retention(conn: &Connection, keep: usize) -> AppResult<usize> {
    execution_repository::prune_old_executions(conn, keep)
}

pub fn prune_now(state: &mut AppState) {
    let Some(conn) = state.db.as_ref() else {
        return;
    };
    match apply_retention(conn, DEFAULT_RETENTION) {
        Ok(removed) => {
            if let Err(err) = reload_history(state) {
                state.log(LogLevel::Error, format!("Gagal memuat ulang history: {err}"));
            } else {
                state.log(LogLevel::Info, format!("Retention history: {removed} execution lama dihapus (maksimal {DEFAULT_RETENTION})."));
            }
        }
        Err(err) => state.log(LogLevel::Error, format!("Gagal membersihkan history lama: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::execution_repository::{ExecutionItemRecord, ExecutionRecord};
    use rusqlite::Connection;

    fn mem_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0003_multi_server.sql"))
            .unwrap();
        conn
    }

    fn record(id: &str, server: &str, started: &str) -> ExecutionRecord {
        ExecutionRecord {
            id: id.into(),
            batch_id: None,
            server_id: None,
            server_name_snapshot: server.into(),
            host_snapshot: "10.10.10.101".into(),
            port_snapshot: 22,
            username_snapshot: "admin".into(),
            started_at: started.into(),
            finished_at: Some(started.into()),
            status: "success".into(),
            total_commands: 1,
            success_count: 1,
            failed_count: 0,
            skipped_count: 0,
        }
    }

    fn item(execution_id: &str) -> ExecutionItemRecord {
        ExecutionItemRecord {
            id: format!("{execution_id}-item"),
            execution_id: execution_id.into(),
            command_id: None,
            command_name_snapshot: "Check Disk".into(),
            command_snapshot: "df -h".into(),
            started_at: None,
            finished_at: None,
            duration_ms: 100,
            exit_code: Some(0),
            stdout: "Filesystem".into(),
            stderr: String::new(),
            status: "success".into(),
        }
    }

    #[test]
    fn filters_by_server_and_date() {
        let conn = mem_db();
        let mut state = AppState::empty();
        state.db = Some(conn);
        execution_repository::save_execution(
            state.db.as_ref().unwrap(),
            &record("e1", "RHEL-01", "2026-12-20T10:00:00Z"),
            &[item("e1")],
        )
        .unwrap();
        execution_repository::save_execution(
            state.db.as_ref().unwrap(),
            &record("e2", "RHEL-02", "2026-12-21T10:00:00Z"),
            &[item("e2")],
        )
        .unwrap();
        reload_history(&mut state).unwrap();
        assert_eq!(visible_history(&state).len(), 2);
        assert_eq!(server_options(&state), vec!["RHEL-01", "RHEL-02"]);

        state.history_filters.server = Some("RHEL-01".into());
        assert_eq!(visible_history(&state).len(), 1);
        state.history_filters.server = None;
        state.history_filters.date = "2026-12-21".into();
        assert_eq!(visible_history(&state).len(), 1);
        assert_eq!(visible_history(&state)[0].id, "e2");
        state.history_filters.clear();
        assert_eq!(visible_history(&state).len(), 2);
    }

    #[test]
    fn date_filter_matches_displayed_local_date() {
        let conn = mem_db();
        let mut state = AppState::empty();
        state.db = Some(conn);
        let raw_ts = "2026-12-20T22:30:00Z";
        execution_repository::save_execution(
            state.db.as_ref().unwrap(),
            &record("e-late", "RHEL-01", raw_ts),
            &[item("e-late")],
        )
        .unwrap();
        reload_history(&mut state).unwrap();
        let displayed = crate::export::txt_exporter::format_timestamp(Some(raw_ts));
        state.history_filters.date = displayed[..10].to_string();
        assert_eq!(visible_history(&state).len(), 1);
        assert_eq!(visible_history(&state)[0].id, "e-late");
    }

    #[test]
    fn selecting_loads_items_from_database() {
        let conn = mem_db();
        let mut state = AppState::empty();
        state.db = Some(conn);
        execution_repository::save_execution(
            state.db.as_ref().unwrap(),
            &record("e1", "RHEL-01", "2026-12-20T10:00:00Z"),
            &[item("e1")],
        )
        .unwrap();
        reload_history(&mut state).unwrap();
        select_execution(&mut state, "e1".into());
        assert_eq!(state.history_items.len(), 1);
        assert_eq!(state.history_items[0].command_snapshot, "df -h");
    }

    #[test]
    fn retention_prunes_oldest_and_keeps_items_consistent() {
        let conn = mem_db();
        for i in 0..5 {
            execution_repository::save_execution(
                &conn,
                &record(&format!("e{i}"), "RHEL-01", &format!("2026-12-0{}T10:00:00Z", i + 1)),
                &[item(&format!("e{i}"))],
            )
            .unwrap();
        }
        assert_eq!(apply_retention(&conn, 2).unwrap(), 3);
        let remaining = execution_repository::list_executions(&conn).unwrap();
        assert_eq!(remaining.len(), 2);
        assert_eq!(remaining[0].id, "e4");
        assert_eq!(remaining[1].id, "e3");
        assert_eq!(execution_repository::list_items(&conn, "e0").unwrap().len(), 0);
        assert_eq!(execution_repository::list_items(&conn, "e4").unwrap().len(), 1);
    }
}
