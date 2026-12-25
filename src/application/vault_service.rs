use crate::domain::execution::LogLevel;
use crate::security::credential_store;
use crate::state::{AppState, ServerDraft, VaultDraft, VaultState};

pub fn submit_vault_draft(state: &mut AppState) -> bool {
    let draft = state.vault_draft.clone();
    match state.vault {
        VaultState::Setup => setup_master(state, &draft.master, &draft.confirm),
        VaultState::Locked => unlock_vault(state, &draft.master),
        VaultState::Unlocked(_) => true,
        VaultState::Error(_) => false,
    }
}

pub fn setup_master(state: &mut AppState, master: &str, confirm: &str) -> bool {
    if master.len() < 8 {
        state.vault_draft.error = Some("Master password must be at least 8 characters.".to_string());
        return false;
    }
    if master != confirm {
        state.vault_draft.error = Some("Master password confirmation does not match.".to_string());
        return false;
    }
    let Some(conn) = state.db.as_ref() else {
        state.vault_draft.error = Some("Database is not available.".to_string());
        return false;
    };
    match credential_store::setup(conn, master) {
        Ok(store) => {
            state.vault = VaultState::Unlocked(store);
            state.vault_draft = VaultDraft::default();
            crate::storage::persist(state);
            state.log(
                LogLevel::Success,
                "Master password created; credential vault unlocked.",
            );
            true
        }
        Err(err) => {
            state.vault_draft.error = Some(err.user_message());
            false
        }
    }
}

pub fn unlock_vault(state: &mut AppState, master: &str) -> bool {
    let Some(conn) = state.db.as_ref() else {
        state.vault_draft.error = Some("Database is not available.".to_string());
        return false;
    };
    match credential_store::unlock(conn, master) {
        Ok(store) => {
            state.vault = VaultState::Unlocked(store);
            state.vault_draft = VaultDraft::default();
            crate::storage::persist(state);
            state.log(LogLevel::Success, "Credential vault unlocked.");
            true
        }
        Err(err) => {
            state.vault_draft.error = Some(err.user_message());
            false
        }
    }
}

pub fn lock_vault(state: &mut AppState) {
    state.change_password_draft = None;
    state.reset_db_draft = None;
    state.lock_vault();
}

pub fn open_change_password(state: &mut AppState) {
    if state.is_busy() || !state.vault.is_unlocked() {
        return;
    }
    state.change_password_draft = Some(crate::state::ChangePasswordDraft::default());
}

pub fn submit_change_password(state: &mut AppState) -> bool {
    let Some(draft) = state.change_password_draft.clone() else {
        return false;
    };
    if draft.current.is_empty() {
        if let Some(d) = state.change_password_draft.as_mut() {
            d.error = Some("Enter your current master password.".to_string());
        }
        return false;
    }
    if draft.new_password.len() < 8 {
        if let Some(d) = state.change_password_draft.as_mut() {
            d.error = Some("New master password must be at least 8 characters.".to_string());
        }
        return false;
    }
    if draft.new_password != draft.confirm {
        if let Some(d) = state.change_password_draft.as_mut() {
            d.error = Some("New password confirmation does not match.".to_string());
        }
        return false;
    }
    let Some(conn) = state.db.as_ref() else {
        if let Some(d) = state.change_password_draft.as_mut() {
            d.error = Some("Database is not available.".to_string());
        }
        return false;
    };
    match credential_store::change_master(conn, &draft.current, &draft.new_password) {
        Ok(new_store) => {
            state.vault = VaultState::Unlocked(new_store);
            state.change_password_draft = None;
            state.log(
                LogLevel::Success,
                "Master password changed and all saved SSH credentials re-encrypted.",
            );
            true
        }
        Err(err) => {
            if let Some(d) = state.change_password_draft.as_mut() {
                d.error = Some(err.user_message());
            }
            false
        }
    }
}

pub fn open_reset_database(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    state.reset_db_draft = Some(crate::state::ResetDatabaseDraft::default());
}

pub fn submit_reset_database(state: &mut AppState) -> bool {
    let Some(draft) = state.reset_db_draft.clone() else {
        return false;
    };
    if draft.confirm_text.trim() != "RESET" {
        if let Some(d) = state.reset_db_draft.as_mut() {
            d.error = Some("Type RESET (uppercase) to confirm.".to_string());
        }
        return false;
    }

    if let Some(conn) = state.db.as_ref() {
        let reset_res = (|| -> rusqlite::Result<()> {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(
                "DELETE FROM command_servers;
                 DELETE FROM command_tags;
                 DELETE FROM commands;
                 DELETE FROM tags;
                 DELETE FROM categories;
                 DELETE FROM execution_items;
                 DELETE FROM executions;
                 DELETE FROM ssh_host_keys;
                 DELETE FROM servers;
                 DELETE FROM credential_meta;
                 DELETE FROM app_settings;",
            )?;
            tx.commit()?;
            Ok(())
        })();
        if let Err(err) = reset_res {
            if let Some(d) = state.reset_db_draft.as_mut() {
                d.error = Some(format!("Failed to reset database: {err}"));
            }
            return false;
        }
    }

    // Reset in-memory state to a completely fresh empty Setup state (no sample data).
    let db = state.db.take();
    let mut fresh = AppState::empty();
    fresh.db = db;
    fresh.vault = VaultState::Setup;
    fresh.dark_mode = false;
    fresh.log(
        LogLevel::Warning,
        "Database reset completed. Create a new master password to start fresh.",
    );
    *state = fresh;
    true
}

pub fn reveal_server_password(state: &mut AppState) {
    let Some(server) = state.selected_server() else {
        return;
    };
    let server_id = server.id.clone();
    let name = server.name.clone();
    if state.server_draft.is_none() {
        state.server_draft = Some(ServerDraft::from_server(server));
    }
    match state.decrypt_server_password(&server_id) {
        Ok(Some(password)) => {
            if let Some(draft) = state.server_draft.as_mut() {
                draft.password = password;
                draft.show_password = true;
                draft.error = None;
            }
            state.log(LogLevel::Info, format!("Credential for '{}' loaded from vault.", name));
        }
        Ok(None) => {
            if let Some(draft) = state.server_draft.as_mut() {
                draft.error = Some("No password is saved for this server yet.".to_string());
            }
        }
        Err(err) => {
            if let Some(draft) = state.server_draft.as_mut() {
                draft.error = Some(err.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ServerDraft;

    #[test]
    fn setup_rejects_short_or_mismatched_master() {
        let mut state = AppState::new();
        assert!(!setup_master(&mut state, "short", "short"));
        assert!(state.vault_draft.error.is_some());
        assert!(!setup_master(&mut state, "long-enough", "different-one"));
        assert!(state.vault_draft.error.is_some());
        assert!(matches!(state.vault, VaultState::Locked));
    }

    #[test]
    fn save_server_encrypts_password_and_requires_unlock_to_read() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        crate::storage::migrations::run(&conn, false).unwrap();
        let mut state = crate::storage::load_state(conn).unwrap();
        assert!(matches!(state.vault, VaultState::Setup));
        assert!(setup_master(&mut state, "master-password", "master-password"));

        let mut draft = ServerDraft::create();
        draft.name = "RHEL-10".into();
        draft.host = "10.10.10.10".into();
        draft.port = "22".into();
        draft.username = "admin".into();
        draft.password = "ssh-secret-xyz".into();
        state.server_draft = Some(draft);
        assert!(crate::application::server_service::save_server_draft(&mut state));
        let server_id = state.selected_server_id.clone().unwrap();

        assert_eq!(
            state.decrypt_server_password(&server_id).unwrap(),
            Some("ssh-secret-xyz".to_string())
        );
        lock_vault(&mut state);
        assert!(state.decrypt_server_password(&server_id).is_err());
        state.vault_draft.master = "wrong-master".into();
        assert!(!submit_vault_draft(&mut state));
        assert_eq!(
            state.vault_draft.error.as_deref(),
            Some("Incorrect master password.")
        );
        state.vault_draft.master = "master-password".into();
        assert!(submit_vault_draft(&mut state));
        assert_eq!(
            state.decrypt_server_password(&server_id).unwrap(),
            Some("ssh-secret-xyz".to_string())
        );

        // Change master password and verify saved SSH password is still readable
        open_change_password(&mut state);
        if let Some(d) = state.change_password_draft.as_mut() {
            d.current = "master-password".into();
            d.new_password = "new-master-password".into();
            d.confirm = "new-master-password".into();
        }
        assert!(submit_change_password(&mut state));
        lock_vault(&mut state);
        state.vault_draft.master = "master-password".into();
        assert!(!submit_vault_draft(&mut state));
        state.vault_draft.master = "new-master-password".into();
        assert!(submit_vault_draft(&mut state));
        assert_eq!(
            state.decrypt_server_password(&server_id).unwrap(),
            Some("ssh-secret-xyz".to_string())
        );

        // Reset database requires exact "RESET" and clears everything to fresh Setup
        open_reset_database(&mut state);
        if let Some(d) = state.reset_db_draft.as_mut() {
            d.confirm_text = "wrong".into();
        }
        assert!(!submit_reset_database(&mut state));
        if let Some(d) = state.reset_db_draft.as_mut() {
            d.confirm_text = "RESET".into();
        }
        assert!(submit_reset_database(&mut state));
        assert!(matches!(state.vault, VaultState::Setup));
        assert!(state.servers.is_empty());
        assert!(state.commands.is_empty());
    }
}
