use crate::domain::command::{Category, Tag};
use crate::domain::errors::AppResult;
use crate::storage::database::now_iso;
use rusqlite::{Connection, params};

pub fn list_categories(conn: &Connection) -> AppResult<Vec<Category>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, sort_order FROM categories ORDER BY sort_order, name",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Category {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            sort_order: row.get::<_, i64>(3)? as usize,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn insert_category(conn: &Connection, category: &Category) -> AppResult<()> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO categories (id, name, description, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![
            category.id,
            category.name,
            category.description,
            category.sort_order as i64,
            ts
        ],
    )?;
    Ok(())
}

pub fn update_category(conn: &Connection, category: &Category) -> AppResult<()> {
    conn.execute(
        "UPDATE categories SET name=?2, description=?3, sort_order=?4, updated_at=?5 WHERE id=?1",
        params![
            category.id,
            category.name,
            category.description,
            category.sort_order as i64,
            now_iso()
        ],
    )?;
    Ok(())
}

pub fn delete_category(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM categories WHERE id=?1", params![id])?;
    Ok(())
}

pub fn list_tags(conn: &Connection) -> AppResult<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name FROM tags ORDER BY name")?;
    let rows = stmt.query_map([], |row| {
        Ok(Tag {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn insert_tag(conn: &Connection, tag: &Tag) -> AppResult<()> {
    conn.execute(
        "INSERT INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
        params![tag.id, tag.name, now_iso()],
    )?;
    Ok(())
}

pub fn update_tag(conn: &Connection, tag: &Tag) -> AppResult<()> {
    conn.execute(
        "UPDATE tags SET name=?2 WHERE id=?1",
        params![tag.id, tag.name],
    )?;
    Ok(())
}

pub fn delete_tag(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM tags WHERE id=?1", params![id])?;
    Ok(())
}
