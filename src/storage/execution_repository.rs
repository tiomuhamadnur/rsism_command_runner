use crate::domain::errors::AppResult;
use rusqlite::{Connection, params};

#[derive(Debug, Clone)]
pub struct ExecutionRecord {
    pub id: String,
    pub batch_id: Option<String>,
    pub server_id: Option<String>,
    pub server_name_snapshot: String,
    pub host_snapshot: String,
    pub port_snapshot: u16,
    pub username_snapshot: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub status: String,
    pub total_commands: usize,
    pub success_count: usize,
    pub failed_count: usize,
    pub skipped_count: usize,
}

#[derive(Debug, Clone)]
pub struct ExecutionItemRecord {
    pub id: String,
    pub execution_id: String,
    pub command_id: Option<String>,
    pub command_name_snapshot: String,
    pub command_snapshot: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub duration_ms: u64,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub status: String,
}

pub fn insert_execution(conn: &Connection, record: &ExecutionRecord) -> AppResult<()> {
    conn.execute(
        "INSERT INTO executions (
            id, batch_id, server_id, server_name_snapshot, host_snapshot, port_snapshot, username_snapshot,
            started_at, finished_at, status, total_commands, success_count, failed_count, skipped_count
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            record.id,
            record.batch_id,
            record.server_id,
            record.server_name_snapshot,
            record.host_snapshot,
            record.port_snapshot as i64,
            record.username_snapshot,
            record.started_at,
            record.finished_at,
            record.status,
            record.total_commands as i64,
            record.success_count as i64,
            record.failed_count as i64,
            record.skipped_count as i64
        ],
    )?;
    Ok(())
}

pub fn insert_item(conn: &Connection, item: &ExecutionItemRecord) -> AppResult<()> {
    conn.execute(
        "INSERT INTO execution_items (
            id, execution_id, command_id, command_name_snapshot, command_snapshot,
            started_at, finished_at, duration_ms, exit_code, stdout, stderr, status
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            item.id,
            item.execution_id,
            item.command_id,
            item.command_name_snapshot,
            item.command_snapshot,
            item.started_at,
            item.finished_at,
            item.duration_ms as i64,
            item.exit_code,
            item.stdout,
            item.stderr,
            item.status
        ],
    )?;
    Ok(())
}

pub fn save_execution(
    conn: &Connection,
    record: &ExecutionRecord,
    items: &[ExecutionItemRecord],
) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    insert_execution(&tx, record)?;
    for item in items {
        insert_item(&tx, item)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn list_executions(conn: &Connection) -> AppResult<Vec<ExecutionRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, batch_id, server_id, server_name_snapshot, host_snapshot, port_snapshot, username_snapshot,
                started_at, finished_at, status, total_commands, success_count, failed_count, skipped_count
         FROM executions ORDER BY started_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(ExecutionRecord {
            id: row.get(0)?,
            batch_id: row.get(1)?,
            server_id: row.get(2)?,
            server_name_snapshot: row.get(3)?,
            host_snapshot: row.get(4)?,
            port_snapshot: row.get::<_, i64>(5)? as u16,
            username_snapshot: row.get(6)?,
            started_at: row.get(7)?,
            finished_at: row.get(8)?,
            status: row.get(9)?,
            total_commands: row.get::<_, i64>(10)? as usize,
            success_count: row.get::<_, i64>(11)? as usize,
            failed_count: row.get::<_, i64>(12)? as usize,
            skipped_count: row.get::<_, i64>(13)? as usize,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_items(conn: &Connection, execution_id: &str) -> AppResult<Vec<ExecutionItemRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, execution_id, command_id, command_name_snapshot, command_snapshot,
                started_at, finished_at, duration_ms, exit_code, stdout, stderr, status
         FROM execution_items WHERE execution_id=?1 ORDER BY rowid",
    )?;
    let rows = stmt.query_map(params![execution_id], |row| {
        Ok(ExecutionItemRecord {
            id: row.get(0)?,
            execution_id: row.get(1)?,
            command_id: row.get(2)?,
            command_name_snapshot: row.get(3)?,
            command_snapshot: row.get(4)?,
            started_at: row.get(5)?,
            finished_at: row.get(6)?,
            duration_ms: row.get::<_, i64>(7)? as u64,
            exit_code: row.get(8)?,
            stdout: row.get(9)?,
            stderr: row.get(10)?,
            status: row.get(11)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn prune_old_executions(conn: &Connection, keep: usize) -> AppResult<usize> {
    let removed = conn.execute(
        "DELETE FROM executions WHERE id IN (
            SELECT id FROM executions ORDER BY started_at DESC, rowid DESC LIMIT -1 OFFSET ?1
         )",
        params![keep as i64],
    )?;
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn execution_snapshot_survives_command_deletion() {
        let conn = mem_db();
        let record = ExecutionRecord {
            id: "exec-1".into(),
            batch_id: Some("batch-1".into()),
            server_id: Some("server-1".into()),
            server_name_snapshot: "RHEL-01".into(),
            host_snapshot: "10.10.10.101".into(),
            port_snapshot: 22,
            username_snapshot: "admin".into(),
            started_at: "2026-01-01T00:00:00Z".into(),
            finished_at: Some("2026-01-01T00:00:01Z".into()),
            status: "success".into(),
            total_commands: 1,
            success_count: 1,
            failed_count: 0,
            skipped_count: 0,
        };
        let item = ExecutionItemRecord {
            id: "item-1".into(),
            execution_id: "exec-1".into(),
            command_id: Some("cmd-1".into()),
            command_name_snapshot: "Check Disk".into(),
            command_snapshot: "df -h".into(),
            started_at: Some("2026-01-01T00:00:00Z".into()),
            finished_at: Some("2026-01-01T00:00:01Z".into()),
            duration_ms: 120,
            exit_code: Some(0),
            stdout: "Filesystem".into(),
            stderr: String::new(),
            status: "success".into(),
        };
        save_execution(&conn, &record, &[item]).unwrap();
        conn.execute("DELETE FROM servers WHERE id='server-1'", []).unwrap();
        let history = list_executions(&conn).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].server_name_snapshot, "RHEL-01");
        let items = list_items(&conn, "exec-1").unwrap();
        assert_eq!(items[0].command_snapshot, "df -h");
    }
}
