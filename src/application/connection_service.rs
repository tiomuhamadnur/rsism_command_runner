use crate::domain::execution::LogLevel;
use crate::domain::server::ConnectionStatus;
use crate::ssh::{client, host_key};
use crate::state::{AppState, AppStatus, HostKeyPrompt, TestConnectionOutcome};
use std::sync::mpsc;
use std::thread;

pub fn request_test_connection(state: &mut AppState) {
    if state.is_busy() || state.host_key_prompt.is_some() {
        return;
    }
    let targets: Vec<crate::domain::server::Server> = {
        let checked = state.selected_servers();
        if !checked.is_empty() {
            checked.into_iter().cloned().collect()
        } else if let Some(active) = state.selected_server() {
            vec![active.clone()]
        } else {
            Vec::new()
        }
    };
    if targets.is_empty() {
        state.log(LogLevel::Warning, "Pilih server terlebih dahulu.");
        return;
    }
    let ids: Vec<String> = targets.iter().map(|s| s.id.clone()).collect();
    request_test_servers(state, &ids);
}

pub fn request_test_servers(state: &mut AppState, server_ids: &[String]) {
    if state.is_busy() || state.host_key_prompt.is_some() {
        return;
    }
    if state.db.is_none() {
        state.log(LogLevel::Error, "Database tidak tersedia.");
        return;
    }

    let mut ready_jobs = Vec::new();
    for id in server_ids {
        let Some(server) = state.servers.iter().find(|s| s.id == *id).cloned() else {
            continue;
        };
        if !server.enabled {
            state.log(
                LogLevel::Warning,
                format!("Server {} sedang dinonaktifkan.", server.name),
            );
            continue;
        }
        if let Err(err) =
            client::validate_connection_input(&server.host, server.port, &server.username)
        {
            state.log_for_server(
                LogLevel::Error,
                server.id.clone(),
                server.name.clone(),
                err.user_message(),
            );
            continue;
        }
        let password = match state.decrypt_server_password(&server.id) {
            Ok(Some(password)) => password,
            Ok(None) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    format!(
                        "Password SSH belum disimpan untuk {} (simpan password di Edit Server).",
                        server.name
                    ),
                );
                continue;
            }
            Err(err) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    err.user_message(),
                );
                continue;
            }
        };
        let stored_res = host_key::get(
            state.db.as_ref().expect("database tersedia"),
            &server.host,
            server.port,
        );
        let stored = match stored_res {
            Ok(info) => info,
            Err(err) => {
                state.log_for_server(
                    LogLevel::Error,
                    server.id.clone(),
                    server.name.clone(),
                    err.user_message(),
                );
                continue;
            }
        };
        ready_jobs.push((
            server.id.clone(),
            server.name.clone(),
            server.host.clone(),
            server.port,
            server.username.clone(),
            server.address(),
            password,
            stored,
        ));
    }

    if ready_jobs.is_empty() {
        return;
    }

    state.status = AppStatus::Connecting;
    state.test_pending = ready_jobs.len();
    let (tx, rx) = mpsc::channel();
    state.test_receiver = Some(rx);

    for (server_id, server_name, host, port, username, address, password, stored) in ready_jobs {
        let tx = tx.clone();
        state.log_for_server(
            LogLevel::Info,
            server_id.clone(),
            server_name,
            format!("Test Connection ke {username}@{address} ..."),
        );
        thread::spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(err) => {
                    let _ = tx.send(TestConnectionOutcome::Failed {
                        server_id,
                        message: format!("Gagal menyiapkan runtime SSH: {err}"),
                    });
                    return;
                }
            };

            let outcome = runtime.block_on(async move {
                match stored {
                    None => match client::read_host_key(&host, port, None).await {
                        Ok(inspection) => TestConnectionOutcome::HostKeyFirstSeen {
                            server_id,
                            info: inspection.info,
                        },
                        Err(err) => TestConnectionOutcome::Failed {
                            server_id,
                            message: err.user_message(),
                        },
                    },
                    Some(expected) => {
                        match client::test_connection(
                            &host,
                            port,
                            &username,
                            &password,
                            &expected.fingerprint,
                        )
                        .await
                        {
                            Ok(info) => TestConnectionOutcome::Success {
                                server_id,
                                fingerprint: info.fingerprint,
                            },
                            Err(err) => {
                                let message = err.user_message();
                                if message.starts_with("Host key berubah")
                                    && let Ok(inspection) = client::read_host_key(
                                        &host,
                                        port,
                                        Some(&expected.fingerprint),
                                    )
                                    .await
                                    && inspection.mismatch.is_some()
                                {
                                    return TestConnectionOutcome::HostKeyMismatch {
                                        server_id,
                                        expected: expected.fingerprint,
                                        info: inspection.info,
                                    };
                                }
                                TestConnectionOutcome::Failed { server_id, message }
                            }
                        }
                    }
                }
            });
            let _ = tx.send(outcome);
        });
    }
}

pub fn drain_results(state: &mut AppState) {
    let Some(rx) = state.test_receiver.take() else {
        return;
    };
    let mut disconnected = false;
    loop {
        match rx.try_recv() {
            Ok(outcome) => {
                state.test_pending = state.test_pending.saturating_sub(1);
                apply_outcome(state, outcome);
            }
            Err(mpsc::TryRecvError::Empty) => break,
            Err(mpsc::TryRecvError::Disconnected) => {
                disconnected = true;
                break;
            }
        }
    }
    if disconnected || state.test_pending == 0 {
        state.test_pending = 0;
        if matches!(state.status, AppStatus::Connecting | AppStatus::Authenticating) {
            state.status = AppStatus::Ready;
        }
    } else {
        state.test_receiver = Some(rx);
    }
}

fn queue_host_key_prompt(state: &mut AppState, prompt: HostKeyPrompt) {
    if state.host_key_prompt.is_none() {
        state.host_key_prompt = Some(prompt);
    } else {
        state.host_key_queue.push(prompt);
    }
}

fn apply_outcome(state: &mut AppState, outcome: TestConnectionOutcome) {
    match outcome {
        TestConnectionOutcome::Success {
            server_id,
            fingerprint,
        } => {
            let label = state
                .servers
                .iter_mut()
                .find(|s| s.id == server_id)
                .map(|server| {
                    server.connection_status = ConnectionStatus::Online;
                    (
                        server.name.clone(),
                        server.username.clone(),
                        server.address(),
                        server.host.clone(),
                        server.port,
                    )
                });
            let Some((server_name, username, address, host, port)) = label else {
                state.log(LogLevel::Warning, "Server tujuan tidak lagi tersedia.");
                return;
            };
            if let Some(conn) = state.db.as_ref() {
                let _ = host_key::mark_verified(conn, &host, port);
            }
            state.log_for_server(
                LogLevel::Success,
                server_id,
                server_name,
                format!("Test Connection berhasil: {username}@{address} (host key {fingerprint})."),
            );
        }
        TestConnectionOutcome::Failed { server_id, message } => {
            let offline = message.contains("tidak dapat dijangkau") || message.contains("timeout");
            let server_name = state
                .servers
                .iter_mut()
                .find(|s| s.id == server_id)
                .map(|server| {
                    server.connection_status = if offline {
                        ConnectionStatus::Offline
                    } else {
                        ConnectionStatus::Error
                    };
                    server.name.clone()
                })
                .unwrap_or_else(|| "Server".to_string());
            state.log_for_server(LogLevel::Error, server_id, server_name, message);
        }
        TestConnectionOutcome::HostKeyFirstSeen { server_id, info } => {
            let Some(server) = state.servers.iter().find(|s| s.id == server_id) else {
                state.log(LogLevel::Warning, "Server tujuan tidak lagi tersedia.");
                return;
            };
            let fingerprint = info.fingerprint.clone();
            let address = server.address();
            let server_name = server.name.clone();
            let prompt = HostKeyPrompt {
                server_id: server_id.clone(),
                server_label: server_name.clone(),
                host: server.host.clone(),
                port: server.port,
                info,
                expected_fingerprint: None,
            };
            state.log_for_server(
                LogLevel::Warning,
                server_id,
                server_name,
                format!(
                    "Host key belum diverifikasi untuk {address}: {fingerprint}. Autentikasi belum dijalankan."
                ),
            );
            queue_host_key_prompt(state, prompt);
        }
        TestConnectionOutcome::HostKeyMismatch {
            server_id,
            expected,
            info,
        } => {
            let prompt = state
                .servers
                .iter_mut()
                .find(|s| s.id == server_id)
                .map(|server| {
                    server.connection_status = ConnectionStatus::Error;
                    HostKeyPrompt {
                        server_id: server_id.clone(),
                        server_label: server.name.clone(),
                        host: server.host.clone(),
                        port: server.port,
                        info,
                        expected_fingerprint: Some(expected.clone()),
                    }
                });
            let Some(prompt) = prompt else {
                state.log(LogLevel::Warning, "Server tujuan tidak lagi tersedia.");
                return;
            };
            state.log_for_server(
                LogLevel::Error,
                prompt.server_id.clone(),
                prompt.server_label.clone(),
                format!(
                    "Host key berubah untuk {}:{}! Diharapkan {}, diterima {}. Koneksi ditolak.",
                    prompt.host, prompt.port, expected, prompt.info.fingerprint
                ),
            );
            queue_host_key_prompt(state, prompt);
        }
    }
}

pub fn accept_host_key(state: &mut AppState) {
    let Some(prompt) = state.host_key_prompt.take() else {
        return;
    };
    let Some(conn) = state.db.as_ref() else {
        state.log(LogLevel::Error, "Database tidak tersedia untuk menyimpan host key.");
        return;
    };
    let address = format!("{}:{}", prompt.host, prompt.port);
    if let Err(err) = host_key::trust(conn, &prompt.host, prompt.port, &prompt.info) {
        state.log(LogLevel::Error, err.user_message());
        return;
    }
    match &prompt.expected_fingerprint {
        Some(expected) => state.log_for_server(
            LogLevel::Warning,
            prompt.server_id.clone(),
            prompt.server_label.clone(),
            format!(
                "Host key {} diganti secara manual setelah konfirmasi: {} -> {}.",
                address, expected, prompt.info.fingerprint
            ),
        ),
        None => state.log_for_server(
            LogLevel::Success,
            prompt.server_id.clone(),
            prompt.server_label.clone(),
            format!(
                "Host key tersimpan untuk {}: {} ({}).",
                address, prompt.info.fingerprint, prompt.info.algorithm
            ),
        ),
    }
    if let Some(next) = (!state.host_key_queue.is_empty()).then(|| state.host_key_queue.remove(0)) {
        state.host_key_prompt = Some(next);
    } else if !state.is_busy() {
        request_test_servers(state, &[prompt.server_id]);
    }
}

pub fn reject_host_key(state: &mut AppState) {
    let Some(prompt) = state.host_key_prompt.take() else {
        return;
    };
    if let Some(server) = state.servers.iter_mut().find(|s| s.id == prompt.server_id) {
        server.connection_status = ConnectionStatus::Error;
    }
    state.log_for_server(
        LogLevel::Warning,
        prompt.server_id,
        prompt.server_label,
        format!(
            "Verifikasi host key untuk {}:{} ditolak; koneksi dibatalkan.",
            prompt.host, prompt.port
        ),
    );
    if let Some(next) = (!state.host_key_queue.is_empty()).then(|| state.host_key_queue.remove(0)) {
        state.host_key_prompt = Some(next);
    } else if state.test_pending == 0 {
        state.status = AppStatus::Ready;
    }
}

pub fn can_test_connection(state: &AppState) -> bool {
    !state.is_busy()
        && state.host_key_prompt.is_none()
        && state.vault.is_unlocked()
        && (!state.selected_servers().is_empty() || state.selected_server().is_some())
}

pub fn stored_fingerprint(state: &AppState, host: &str, port: u16) -> Option<String> {
    state
        .db
        .as_ref()
        .and_then(|conn| host_key::get(conn, host, port).ok().flatten())
        .map(|info| info.fingerprint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::credential_store;
    use crate::state::VaultState;
    use uuid::Uuid;

    fn open_temp_db() -> rusqlite::Connection {
        let path = std::env::temp_dir().join(format!("rim-conn-{}.db", Uuid::new_v4()));
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
        conn
    }

    #[test]
    fn first_seen_prompt_does_not_authenticate_and_accept_triggers_test() {
        let conn = open_temp_db();
        let vault = credential_store::setup(&conn, "master-password").unwrap();
        let (blob, nonce) = vault.encrypt_credential("secret").unwrap();
        let mut state = AppState::empty();
        state.db = Some(conn);
        state.vault = VaultState::Unlocked(vault);
        state.seed_demo_data();
        let server_id = state.selected_server_id.clone().unwrap();
        let server = state.servers.iter_mut().find(|s| s.id == server_id).unwrap();
        server.host = "127.0.0.1".into();
        server.port = 1;
        crate::storage::server_repository::upsert(
            state.db.as_ref().unwrap(),
            server,
            Some(&blob),
            Some(&nonce),
        )
        .unwrap();

        let info = host_key::HostKeyInfo {
            algorithm: "ssh-ed25519".into(),
            fingerprint: "SHA256:abc".into(),
        };
        apply_outcome(
            &mut state,
            TestConnectionOutcome::HostKeyFirstSeen {
                server_id: server_id.clone(),
                info: info.clone(),
            },
        );
        assert_eq!(state.status, AppStatus::Ready);
        assert!(state.host_key_prompt.is_some());
        assert!(!can_test_connection(&state));
        assert!(state
            .console_lines
            .iter()
            .any(|l| l.text.contains("Autentikasi belum dijalankan")));

        accept_host_key(&mut state);
        assert_eq!(
            host_key::get(state.db.as_ref().unwrap(), "127.0.0.1", 1)
                .unwrap()
                .unwrap(),
            info
        );
        assert!(state.test_receiver.is_some());
        assert_eq!(state.status, AppStatus::Connecting);
    }

    #[test]
    fn mismatch_prompt_rejects_without_changing_stored_key() {
        let conn = open_temp_db();
        let old = host_key::HostKeyInfo {
            algorithm: "ssh-ed25519".into(),
            fingerprint: "SHA256:old".into(),
        };
        host_key::trust(&conn, "127.0.0.1", 2222, &old).unwrap();
        let mut state = AppState::empty();
        state.db = Some(conn);
        state.seed_demo_data();
        let server_id = state.selected_server_id.clone().unwrap();
        state.servers[0].host = "127.0.0.1".into();
        state.servers[0].port = 2222;

        apply_outcome(
            &mut state,
            TestConnectionOutcome::HostKeyMismatch {
                server_id,
                expected: "SHA256:old".into(),
                info: host_key::HostKeyInfo {
                    algorithm: "ssh-ed25519".into(),
                    fingerprint: "SHA256:new".into(),
                },
            },
        );
        assert!(state.host_key_prompt.is_some());
        reject_host_key(&mut state);
        assert_eq!(
            host_key::get(state.db.as_ref().unwrap(), "127.0.0.1", 2222)
                .unwrap()
                .unwrap(),
            old
        );
        assert_eq!(state.status, AppStatus::Ready);
    }
}
