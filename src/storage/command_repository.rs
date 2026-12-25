use crate::domain::command::Command;
use crate::domain::errors::AppResult;
use crate::storage::database::now_iso;
use rusqlite::{Connection, params};
use std::collections::HashMap;

pub fn list(conn: &Connection, server_id: Option<&str>) -> AppResult<Vec<Command>> {
    let mut tags_by_command: HashMap<String, Vec<String>> = HashMap::new();
    {
        let mut stmt = conn.prepare("SELECT command_id, tag_id FROM command_tags ORDER BY tag_id")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
        for row in rows {
            let (command_id, tag_id) = row?;
            tags_by_command.entry(command_id).or_default().push(tag_id);
        }
    }

    let mut servers_by_command: HashMap<String, Vec<String>> = HashMap::new();
    {
        let mut stmt =
            conn.prepare("SELECT command_id, server_id FROM command_servers ORDER BY server_id")?;
        let rows =
            stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
        for row in rows {
            let (command_id, sid) = row?;
            servers_by_command.entry(command_id).or_default().push(sid);
        }
    }

    let mut stmt = conn.prepare(
        "SELECT id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, category_id
         FROM commands
         ORDER BY sort_order, name",
    )?;
    let rows = stmt.query_map([], |row| {
        let enabled: i64 = row.get(7)?;
        let id: String = row.get(0)?;
        let legacy_server_id: Option<String> = row.get(1)?;
        let mut server_ids = servers_by_command.get(&id).cloned().unwrap_or_default();
        if server_ids.is_empty()
            && let Some(sid) = &legacy_server_id
        {
            server_ids.push(sid.clone());
        }
        let tag_ids = tags_by_command.get(&id).cloned().unwrap_or_default();
        Ok(Command {
            id,
            server_id: server_ids.first().cloned(),
            server_ids,
            name: row.get(2)?,
            description: row.get(3)?,
            command_text: row.get(4)?,
            timeout_seconds: row.get::<_, i64>(5)? as u64,
            sort_order: row.get::<_, i64>(6)? as usize,
            enabled: enabled != 0,
            selected: false,
            category_id: row.get(8)?,
            tag_ids,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        let cmd = row?;
        if let Some(sid) = server_id
            && !cmd.server_ids.iter().any(|s| s == sid)
        {
            continue;
        }
        out.push(cmd);
    }
    Ok(out)
}

pub fn insert(conn: &Connection, command: &Command) -> AppResult<()> {
    let ts = now_iso();
    let legacy_server_id = command.server_ids.first().cloned();
    conn.execute(
        "INSERT INTO commands (id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, category_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            command.id,
            legacy_server_id,
            command.name,
            command.description,
            command.command_text,
            command.timeout_seconds as i64,
            command.sort_order as i64,
            i64::from(command.enabled),
            command.category_id,
            ts
        ],
    )?;
    replace_tags(conn, &command.id, &command.tag_ids)?;
    replace_servers(conn, &command.id, &command.server_ids)?;
    Ok(())
}

pub fn update(conn: &Connection, command: &Command) -> AppResult<()> {
    let legacy_server_id = command.server_ids.first().cloned();
    conn.execute(
        "UPDATE commands SET server_id=?2, name=?3, description=?4, command_text=?5, timeout_seconds=?6, sort_order=?7, enabled=?8, category_id=?9, updated_at=?10
         WHERE id=?1",
        params![
            command.id,
            legacy_server_id,
            command.name,
            command.description,
            command.command_text,
            command.timeout_seconds as i64,
            command.sort_order as i64,
            i64::from(command.enabled),
            command.category_id,
            now_iso()
        ],
    )?;
    replace_tags(conn, &command.id, &command.tag_ids)?;
    replace_servers(conn, &command.id, &command.server_ids)?;
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM commands WHERE id=?1", params![id])?;
    Ok(())
}

pub fn replace_tags(conn: &Connection, command_id: &str, tag_ids: &[String]) -> AppResult<()> {
    conn.execute(
        "DELETE FROM command_tags WHERE command_id=?1",
        params![command_id],
    )?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO command_tags (command_id, tag_id) VALUES (?1, ?2)",
            params![command_id, tag_id],
        )?;
    }
    Ok(())
}

pub fn replace_servers(conn: &Connection, command_id: &str, server_ids: &[String]) -> AppResult<()> {
    conn.execute(
        "DELETE FROM command_servers WHERE command_id=?1",
        params![command_id],
    )?;
    for server_id in server_ids {
        conn.execute(
            "INSERT OR IGNORE INTO command_servers (command_id, server_id) VALUES (?1, ?2)",
            params![command_id, server_id],
        )?;
    }
    Ok(())
}
