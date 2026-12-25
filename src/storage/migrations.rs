use crate::domain::errors::AppResult;
use crate::storage::database::backup_database;
use rusqlite::Connection;

pub const LATEST_VERSION: i64 = 5;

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
        if version == 3 {
            conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
        }
        let result = (|| -> AppResult<()> {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                [version],
            )?;
            tx.commit()?;
            Ok(())
        })();
        if version == 3 {
            let _ = conn.execute_batch("PRAGMA foreign_keys = ON;");
        }
        result?;
    }
    Ok(())
}

fn sql_for(version: i64) -> &'static str {
    match version {
        1 => include_str!("../../migrations/0001_initial.sql"),
        2 => include_str!("../../migrations/0002_credential_store.sql"),
        3 => include_str!("../../migrations/0003_multi_server.sql"),
        4 => include_str!("../../migrations/0004_settings.sql"),
        5 => include_str!("../../migrations/0005_command_servers.sql"),
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_v3_preserves_commands_tags_and_allows_global_commands() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        conn.execute_batch("CREATE TABLE schema_version (version INTEGER NOT NULL);")
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute("INSERT INTO schema_version (version) VALUES (1)", [])
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
        conn.execute("INSERT INTO schema_version (version) VALUES (2)", [])
            .unwrap();

        conn.execute(
            "INSERT INTO servers (id, name, host, port, username, enabled, created_at, updated_at)
             VALUES ('s1', 'RHEL-01', '10.0.0.1', 22, 'ops', 1, 't', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO tags (id, name, created_at) VALUES ('t1', 'ops', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO commands (id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, created_at, updated_at)
             VALUES ('c1', 's1', 'Uptime', '', 'uptime', 30, 0, 1, 't', 't')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO command_tags (command_id, tag_id) VALUES ('c1', 't1')",
            [],
        )
        .unwrap();

        run(&conn, false).unwrap();

        let tag_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM command_tags", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tag_count, 1);

        let srv: Option<String> = conn
            .query_row("SELECT server_id FROM commands WHERE id='c1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(srv.as_deref(), Some("s1"));

        conn.execute(
            "INSERT INTO commands (id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, created_at, updated_at)
             VALUES ('c2', NULL, 'Global DF', '', 'df -h', 30, 1, 1, 't', 't')",
            [],
        )
        .unwrap();
        let integrity: String = conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
    }
}
