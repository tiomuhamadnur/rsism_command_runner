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
        state.vault_draft.error = Some("Master password minimal 8 karakter.".to_string());
        return false;
    }
    if master != confirm {
        state.vault_draft.error = Some("Konfirmasi master password tidak cocok.".to_string());
        return false;
    }
    let Some(conn) = state.db.as_ref() else {
        state.vault_draft.error = Some("Database belum tersedia.".to_string());
        return false;
    };
    match credential_store::setup(conn, master) {
        Ok(store) => {
            state.vault = VaultState::Unlocked(store);
            state.vault_draft = VaultDraft::default();
            crate::storage::persist(state);
            state.log(
                LogLevel::Success,
                "Master password dibuat; credential store aktif.",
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
        state.vault_draft.error = Some("Database belum tersedia.".to_string());
        return false;
    };
    match credential_store::unlock(conn, master) {
        Ok(store) => {
            state.vault = VaultState::Unlocked(store);
            state.vault_draft = VaultDraft::default();
            crate::storage::persist(state);
            state.log(LogLevel::Success, "Vault credential dibuka.");
            true
        }
        Err(err) => {
            state.vault_draft.error = Some(err.user_message());
            false
        }
    }
}

pub fn lock_vault(state: &mut AppState) {
    state.lock_vault();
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
            state.log(LogLevel::Info, format!("Credential '{}' dibaca dari vault.", name));
        }
        Ok(None) => {
            if let Some(draft) = state.server_draft.as_mut() {
                draft.error = Some("Server ini belum memiliki password tersimpan.".to_string());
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
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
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
            Some("Master password salah.")
        );
        state.vault_draft.master = "master-password".into();
        assert!(submit_vault_draft(&mut state));
        assert_eq!(
            state.decrypt_server_password(&server_id).unwrap(),
            Some("ssh-secret-xyz".to_string())
        );
    }
}
