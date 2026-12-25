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

    let mut stmt = conn.prepare(
        "SELECT id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, category_id
         FROM commands
         WHERE (?1 IS NULL OR server_id = ?1)
         ORDER BY sort_order, name",
    )?;
    let rows = stmt.query_map(params![server_id], |row| {
        let enabled: i64 = row.get(7)?;
        let id: String = row.get(0)?;
        let tag_ids = tags_by_command.get(&id).cloned().unwrap_or_default();
        Ok(Command {
            id,
            server_id: row.get(1)?,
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
        out.push(row?);
    }
    Ok(out)
}

pub fn insert(conn: &Connection, command: &Command) -> AppResult<()> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO commands (id, server_id, name, description, command_text, timeout_seconds, sort_order, enabled, category_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            command.id,
            command.server_id,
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
    Ok(())
}

pub fn update(conn: &Connection, command: &Command) -> AppResult<()> {
    conn.execute(
        "UPDATE commands SET name=?2, description=?3, command_text=?4, timeout_seconds=?5, sort_order=?6, enabled=?7, category_id=?8, updated_at=?9
         WHERE id=?1",
        params![
            command.id,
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
