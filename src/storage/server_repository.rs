use crate::domain::errors::AppResult;
use crate::domain::server::{ConnectionStatus, Server};
use crate::storage::database::now_iso;
use rusqlite::{Connection, params};

pub fn list(conn: &Connection) -> AppResult<Vec<Server>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, host, port, username, enabled FROM servers ORDER BY name",
    )?;
    let rows = stmt.query_map([], |row| {
        let enabled: i64 = row.get(5)?;
        Ok(Server {
            id: row.get(0)?,
            name: row.get(1)?,
            host: row.get(2)?,
            port: row.get::<_, i64>(3)? as u16,
            username: row.get(4)?,
            password: String::new(),
            enabled: enabled != 0,
            selected: false,
            connection_status: ConnectionStatus::Unknown,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn upsert(
    conn: &Connection,
    server: &Server,
    credential_blob: Option<&[u8]>,
    credential_nonce: Option<&[u8]>,
) -> AppResult<()> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO servers (
            id, name, host, port, username, credential_blob, credential_nonce,
            enabled, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
         ON CONFLICT(id) DO UPDATE SET
            name=excluded.name,
            host=excluded.host,
            port=excluded.port,
            username=excluded.username,
            credential_blob=COALESCE(excluded.credential_blob, servers.credential_blob),
            credential_nonce=COALESCE(excluded.credential_nonce, servers.credential_nonce),
            enabled=excluded.enabled,
            updated_at=excluded.updated_at",
        params![
            server.id,
            server.name,
            server.host,
            server.port as i64,
            server.username,
            credential_blob,
            credential_nonce,
            i64::from(server.enabled),
            ts
        ],
    )?;
    Ok(())
}

pub fn insert(conn: &Connection, server: &Server) -> AppResult<()> {
    upsert(conn, server, None, None)
}

pub fn update(conn: &Connection, server: &Server) -> AppResult<()> {
    upsert(conn, server, None, None)
}

pub fn delete(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM servers WHERE id=?1", params![id])?;
    Ok(())
}

pub fn delete_credential(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE servers SET credential_blob=NULL, credential_nonce=NULL, updated_at=?2 WHERE id=?1",
        params![id, now_iso()],
    )?;
    Ok(())
}
