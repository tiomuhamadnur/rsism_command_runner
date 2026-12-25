use crate::domain::execution::LogLevel;
use crate::domain::server::ConnectionStatus;
use crate::state::{AppState, ServerDraft};

pub fn save_server_draft(state: &mut AppState) -> bool {
    let Some(draft) = state.server_draft.clone() else {
        return false;
    };

    let name = draft.name.trim().to_string();
    let host = draft.host.trim().to_string();
    let username = draft.username.trim().to_string();
    let port = draft.port.trim().parse::<u16>().unwrap_or(0);

    let error = if name.is_empty() {
        Some("Server name is required.".to_string())
    } else if host.is_empty() {
        Some("Host / IP is required.".to_string())
    } else if port == 0 {
        Some("Port must be a number between 1 and 65535.".to_string())
    } else if username.is_empty() {
        Some("Username is required.".to_string())
    } else if state.servers.iter().any(|s| {
        s.name.eq_ignore_ascii_case(&name)
            && draft.editing_id.as_deref() != Some(s.id.as_str())
    }) {
        Some("Server name is already in use.".to_string())
    } else {
        None
    };

    if let Some(error) = error {
        if let Some(active) = state.server_draft.as_mut() {
            active.error = Some(error);
        }
        return false;
    }

    match draft.mode {
        crate::state::ServerFormMode::Create => {
            let mut server =
                crate::domain::server::Server::new(name, host, port, username, draft.password.clone());
            server.enabled = draft.enabled;
            server.connection_status = ConnectionStatus::Unknown;
            state.servers.push(server.clone());
            state.selected_server_id = Some(server.id.clone());
            state.log(LogLevel::Info, format!("Server '{}' added.", server.name));
        }
        crate::state::ServerFormMode::Edit => {
            if let Some(server) = state
                .servers
                .iter_mut()
                .find(|s| Some(s.id.as_str()) == draft.editing_id.as_deref())
            {
                server.name = name;
                server.host = host;
                server.port = port;
                server.username = username;
                if !draft.password.is_empty() {
                    server.password = draft.password.clone();
                }
                server.enabled = draft.enabled;
                server.connection_status = ConnectionStatus::Unknown;
                let updated_name = server.name.clone();
                state.log(LogLevel::Info, format!("Server '{updated_name}' updated."));
            }
        }
    }

    if let Some(draft) = state.server_draft.as_mut() {
        zeroize::Zeroize::zeroize(&mut draft.password);
    }
    state.server_draft = None;
    let saved = crate::storage::persist(state);
    if saved {
        for server in &mut state.servers {
            zeroize::Zeroize::zeroize(&mut server.password);
        }
    } else {
        state.log(LogLevel::Error, "Server changes could not be saved to the database.");
    }
    saved
}

pub fn start_create_server(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    state.server_draft = Some(ServerDraft::create());
}

pub fn start_edit_server(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    if let Some(server) = state.selected_server() {
        state.server_draft = Some(ServerDraft::from_server(server));
    }
}

pub fn request_delete_server(state: &mut AppState) {
    if state.is_busy() {
        return;
    }
    if let Some(server) = state.selected_server() {
        let id = server.id.clone();
        state.confirmation = Some(crate::state::ConfirmationKind::DeleteServer { server_id: id });
    }
}

pub fn delete_server(state: &mut AppState, server_id: &str) {
    let Some(pos) = state.servers.iter().position(|s| s.id == server_id) else {
        return;
    };
    let removed = state.servers.remove(pos);
    let mut removed_commands = 0usize;
    let mut kept = Vec::with_capacity(state.commands.len());
    for mut cmd in state.commands.drain(..) {
        if cmd.server_ids.len() == 1 && cmd.server_ids[0] == server_id {
            removed_commands += 1;
        } else {
            if cmd.server_ids.iter().any(|id| id == server_id) {
                let remaining: Vec<String> = cmd
                    .server_ids
                    .iter()
                    .filter(|id| id.as_str() != server_id)
                    .cloned()
                    .collect();
                cmd.set_server_scope(remaining);
            }
            kept.push(cmd);
        }
    }
    state.commands = kept;
    if state.selected_server_id.as_deref() == Some(server_id) {
        state.selected_server_id = state.servers.first().map(|s| s.id.clone());
        state.filters.clear();
    }
    state.log(
        LogLevel::Warning,
        format!(
            "Server '{}' and {} associated command(s) deleted.",
            removed.name, removed_commands
        ),
    );
    crate::storage::persist(state);
}

pub fn select_server(state: &mut AppState, server_id: String) {
    if state.is_busy() {
        return;
    }
    if state.servers.iter().any(|s| s.id == server_id) {
        state.selected_server_id = Some(server_id);
    }
}

pub fn toggle_server_checked(state: &mut AppState, server_id: &str, checked: bool) {
    if state.is_busy() {
        return;
    }
    if let Some(server) = state.servers.iter_mut().find(|s| s.id == server_id)
        && server.enabled
    {
        server.selected = checked;
        state.selected_server_id = Some(server.id.clone());
    }
}

pub fn set_visible_servers_checked(state: &mut AppState, checked: bool) {
    if state.is_busy() {
        return;
    }
    let visible_ids: Vec<String> = state
        .visible_servers()
        .into_iter()
        .map(|s| s.id.clone())
        .collect();
    for server in &mut state.servers {
        if visible_ids.contains(&server.id) && server.enabled {
            server.selected = checked;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_rejects_invalid_port_and_empty_name() {
        let mut state = AppState::new();
        state.server_draft = Some(ServerDraft::create());
        assert!(!save_server_draft(&mut state));
        assert!(state.server_draft.as_ref().unwrap().error.is_some());

        let mut draft = ServerDraft::create();
        draft.name = "RHEL-03".into();
        draft.host = "10.10.10.103".into();
        draft.port = "0".into();
        draft.username = "admin".into();
        state.server_draft = Some(draft);
        assert!(!save_server_draft(&mut state));
    }

    #[test]
    fn create_and_delete_server_cascades_commands() {
        let mut state = AppState::new();
        let mut draft = ServerDraft::create();
        draft.name = "RHEL-03".into();
        draft.host = "10.10.10.103".into();
        draft.port = "22".into();
        draft.username = "admin".into();
        state.server_draft = Some(draft);
        assert!(save_server_draft(&mut state));
        let id = state.selected_server_id.clone().unwrap();
        state.commands.push(crate::domain::command::Command::new(
            Some(id.clone()),
            "Test".into(),
            String::new(),
            "uptime".into(),
            30,
            0,
            true,
            None,
            Vec::new(),
        ));
        let before = state.commands.len();
        delete_server(&mut state, &id);
        assert_eq!(state.servers.len(), 2);
        assert_eq!(state.commands.len(), before - 1);
    }
}
