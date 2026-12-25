#![allow(dead_code)]

pub mod command_repository;
pub mod database;
pub mod execution_repository;
pub mod migrations;
pub mod server_repository;
pub mod taxonomy_repository;

use crate::domain::errors::AppResult;
use crate::domain::execution::LogLevel;
use crate::security::credential_store::{self, CredentialStore};
use crate::state::{AppState, VaultState};
use rusqlite::Connection;

pub fn load_state(conn: Connection) -> AppResult<AppState> {
    let mut state = AppState::empty();
    state.categories = taxonomy_repository::list_categories(&conn)?;
    state.tags = taxonomy_repository::list_tags(&conn)?;
    state.servers = server_repository::list(&conn)?;
    state.commands = command_repository::list(&conn, None)?;
    state.selected_server_id = state.servers.first().map(|s| s.id.clone());

    let is_first_run = state.servers.is_empty()
        && state.commands.is_empty()
        && state.categories.is_empty()
        && state.tags.is_empty();
    if is_first_run {
        state.seed_demo_data();
        sync_state(&conn, &state, None)?;
        state.log(
            LogLevel::Info,
            "RSISM Command Runner ready (first run: sample data saved to SQLite).",
        );
    } else {
        state.log(
            LogLevel::Info,
            "RSISM Command Runner ready (data loaded from SQLite).",
        );
    }

    state.vault = if credential_store::is_initialized(&conn)? {
        VaultState::Locked
    } else {
        VaultState::Setup
    };
    state.dark_mode = database::get_setting(&conn, "theme")
        .ok()
        .flatten()
        .as_deref()
        == Some("dark");
    state.db = Some(conn);
    Ok(state)
}

pub fn sync_state(
    conn: &Connection,
    state: &AppState,
    store: Option<&CredentialStore>,
) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute_batch(
        "DELETE FROM command_servers;
         DELETE FROM command_tags;
         DELETE FROM commands;
         DELETE FROM tags;
         DELETE FROM categories;",
    )?;

    let existing_ids: Vec<String> = {
        let mut stmt = tx.prepare("SELECT id FROM servers")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        ids
    };
    for id in existing_ids {
        if !state.servers.iter().any(|s| s.id == id) {
            server_repository::delete(&tx, &id)?;
        }
    }

    for category in &state.categories {
        taxonomy_repository::insert_category(&tx, category)?;
    }
    for tag in &state.tags {
        taxonomy_repository::insert_tag(&tx, tag)?;
    }
    for server in &state.servers {
        let encrypted = if server.password.is_empty() {
            None
        } else {
            match store {
                Some(vault) => Some(vault.encrypt_credential(&server.password)?),
                None => None,
            }
        };
        let (blob, nonce) = match encrypted {
            Some((b, n)) => (Some(b), Some(n)),
            None => (None, None),
        };
        server_repository::upsert(&tx, server, blob.as_deref(), nonce.as_deref())?;
    }
    for command in &state.commands {
        command_repository::insert(&tx, command)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn persist(state: &mut AppState) -> bool {
    let Some(conn) = state.db.as_ref() else {
        return true;
    };
    let store = state.vault.store();
    if let Err(err) = sync_state(conn, state, store) {
        tracing::error!("Failed to save database: {err}");
        state.log(LogLevel::Error, format!("Failed to save database: {err}"));
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{command_service, server_service};
    use crate::domain::command::Command;
    use crate::state::ServerDraft;
    use uuid::Uuid;

    fn open_temp_db(path: &std::path::Path) -> Connection {
        let existed = path.exists();
        let conn = Connection::open(path).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        migrations::run(&conn, existed).unwrap();
        conn
    }

    #[test]
    fn config_survives_reopen_and_credential_is_not_plaintext() {
        let path = std::env::temp_dir().join(format!("rim-test-{}.db", Uuid::new_v4()));
        let secret = "ULTRA_SECRET_SSH_PASSWORD_98765";
        {
            let conn = open_temp_db(&path);
            let vault = credential_store::setup(&conn, "master-password").unwrap();
            let mut state = load_state(conn).unwrap();
            state.vault = VaultState::Unlocked(vault);

            let mut draft = ServerDraft::create();
            draft.name = "RHEL-99".into();
            draft.host = "10.10.10.99".into();
            draft.port = "22".into();
            draft.username = "ops".into();
            draft.password = secret.into();
            state.server_draft = Some(draft);
            assert!(server_service::save_server_draft(&mut state));

            let server_id = state.selected_server_id.clone().unwrap();
            assert!(command_service::add_category(
                &mut state,
                "Custom".into(),
                String::new()
            ));
            let category_id = state.categories.last().unwrap().id.clone();
            let tag_id = state.tags[0].id.clone();
            state.commands.push(Command::new(
                Some(server_id),
                "Check Load".into(),
                String::new(),
                "uptime".into(),
                30,
                1,
                true,
                Some(category_id),
                vec![tag_id],
            ));
            persist(&mut state);
        }

        let raw = std::fs::read(&path).unwrap();
        assert!(
            !raw.windows(secret.len()).any(|w| w == secret.as_bytes()),
            "password ditemukan sebagai plaintext di SQLite"
        );
        {
            let conn = open_temp_db(&path);
            let state = load_state(conn).unwrap();
            let server = state
                .servers
                .iter()
                .find(|s| s.name == "RHEL-99")
                .expect("server persisted");
            assert_eq!(server.host, "10.10.10.99");
            assert!(state.categories.iter().any(|c| c.name == "Custom"));
            let cmd = state
                .commands
                .iter()
                .find(|c| c.name == "Check Load")
                .expect("command persisted");
            assert_eq!(cmd.server_id.as_deref(), Some(server.id.as_str()));
            assert_eq!(cmd.command_text, "uptime");
            assert_eq!(cmd.tag_ids.len(), 1);
            assert!(cmd.category_id.is_some());

            let vault = credential_store::unlock(state.db.as_ref().unwrap(), "master-password").unwrap();
            assert_eq!(
                vault.decrypt_for_server(state.db.as_ref().unwrap(), &server.id).unwrap(),
                Some(secret.to_string())
            );
        }
        let _ = std::fs::remove_file(&path);
    }
}
