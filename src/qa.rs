#[cfg(test)]
mod tests {
    use crate::application::{command_service, evidence_service, server_service, vault_service};
    use crate::domain::command::Command;
    use crate::domain::errors::AppError;
    use crate::export::render_evidence;
    use crate::state::{AppState, ServerDraft, VaultDraft, VaultState};
    use crate::storage::{self, database};
    use crate::storage::execution_repository::{self, ExecutionItemRecord, ExecutionRecord};
    use rusqlite::Connection;
    use std::fs;
    use uuid::Uuid;

    fn sample_record(id: &str) -> ExecutionRecord {
        ExecutionRecord {
            id: id.into(),
            batch_id: None,
            server_id: None,
            server_name_snapshot: "RHEL / Lab 01".into(),
            host_snapshot: "10.10.10.101".into(),
            port_snapshot: 2222,
            username_snapshot: "ops".into(),
            started_at: "2026-12-24T14:05:30Z".into(),
            finished_at: Some("2026-12-24T14:05:32Z".into()),
            status: "partial".into(),
            total_commands: 2,
            success_count: 1,
            failed_count: 1,
            skipped_count: 0,
        }
    }

    #[test]
    fn evidence_handles_large_utf8_multiline_output_without_secret() {
        let big_stdout = "baris ✓ é 日本語\n".repeat(4_000);
        let big_stderr = "error: gagal ✓\n".repeat(2_000);
        let record = sample_record("exec-large");
        let items = vec![
            ExecutionItemRecord {
                id: "i1".into(),
                execution_id: record.id.clone(),
                command_id: None,
                command_name_snapshot: "Check".into(),
                command_snapshot: "echo '日本語'".into(),
                started_at: None,
                finished_at: None,
                duration_ms: 42,
                exit_code: Some(0),
                stdout: big_stdout.clone(),
                stderr: big_stderr.clone(),
                status: "success".into(),
            },
            ExecutionItemRecord {
                id: "i2".into(),
                execution_id: record.id.clone(),
                command_id: None,
                command_name_snapshot: "Fail".into(),
                command_snapshot: "false".into(),
                started_at: None,
                finished_at: None,
                duration_ms: 1,
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "exit 1".into(),
                status: "failed".into(),
            },
        ];
        let text = render_evidence(&record, &items);
        assert!(text.contains(&big_stdout));
        assert!(text.contains(&big_stderr));
        assert!(text.contains("Overall Status      : PARTIAL"));
        assert!(!text.to_lowercase().contains("password"));
        assert!(!text.to_lowercase().contains("credential"));
    }

    #[test]
    #[allow(clippy::permissions_set_readonly_false)]
    fn path_with_spaces_saves_and_readonly_file_reports_error() {
        let dir = std::env::temp_dir().join(format!("rim qa folder {}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("RIM Evidence RHEL-01.txt");
        evidence_service::save_text(&path, "isi evidence ✓").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "isi evidence ✓");

        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms).unwrap();
        let err = evidence_service::save_text(&path, "overwrite").unwrap_err();
        assert!(matches!(err, AppError::Io(_)) || matches!(err, AppError::Config(_)));

        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(false);
        fs::set_permissions(&path, perms).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupted_database_is_rejected_and_backup_restore_recovers() {
        let dir = std::env::temp_dir().join(format!("rim qa db {}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("rim-runner.db");
        let backup_path = dir.join("rim-runner-backup.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch("PRAGMA foreign_keys = ON;")
                .unwrap();
            storage::migrations::run(&conn, false).unwrap();
            execution_repository::save_execution(&conn, &sample_record("exec-backup"), &[])
                .unwrap();
        }
        fs::copy(&db_path, &backup_path).unwrap();
        fs::write(&db_path, b"NOT A SQLITE DATABASE - CORRUPT").unwrap();

        let conn = Connection::open(&db_path).unwrap();
        let corrupt = conn
            .execute_batch("PRAGMA integrity_check;")
            .unwrap_err();
        assert!(corrupt.to_string().contains("not a database"));
        drop(conn);

        fs::copy(&backup_path, &db_path).unwrap();
        let conn = Connection::open(&db_path).unwrap();
        assert_eq!(execution_repository::list_executions(&conn).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn selection_counts_none_one_and_all_enabled() {
        let mut state = AppState::new();
        state.servers[0].selected = true;
        assert_eq!(state.selected_commands().len(), 0);

        state.filters.search = "disk".into();
        command_service::select_visible(&mut state, true, false);
        assert_eq!(state.selected_commands().len(), 1);

        state.filters.clear();
        command_service::select_visible(&mut state, true, true);
        assert_eq!(state.selected_commands().len(), 4);
        assert!(state.selected_commands().iter().all(|c| c.enabled));
        command_service::select_visible(&mut state, false, true);
        assert_eq!(state.selected_commands().len(), 0);
    }

    #[test]
    fn debug_of_secret_bearing_drafts_redacts_sensitive_fields() {
        let mut vault = VaultDraft::default();
        vault.master = "MASTER_SECRET_XYZ".into();
        vault.confirm = "MASTER_SECRET_XYZ".into();
        let debug = format!("{vault:?}");
        assert!(!debug.contains("MASTER_SECRET_XYZ"));
        assert!(debug.contains("[REDACTED]"));

        let mut draft = ServerDraft::create();
        draft.password = "SSH_SECRET_XYZ".into();
        let debug = format!("{draft:?}");
        assert!(!debug.contains("SSH_SECRET_XYZ"));
        assert!(debug.contains("[REDACTED]"));
    }

    #[test]
    fn fourteen_servers_with_distinct_ports_and_commands_survive_reopen() {
        let dir = std::env::temp_dir().join(format!("rim qa 14 {}", Uuid::new_v4()));
        let master = "MASTER_QA_14_SERVERS";
        let mut server_ids = Vec::new();
        let mut secrets = Vec::new();

        {
            let conn = database::open_database_at(&dir).unwrap();
            let mut state = storage::load_state(conn).unwrap();
            assert!(vault_service::setup_master(&mut state, master, master));
            state.servers.clear();
            state.commands.clear();

            for index in 0..14 {
                let secret = format!("SSH_PASSWORD_SERVER_{index:02}_SECRET");
                secrets.push(secret.clone());
                let mut draft = ServerDraft::create();
                draft.name = format!("RHEL-{:02}", index + 1);
                draft.host = format!("10.10.10.{}", 101 + index);
                draft.port = (2200 + index).to_string();
                draft.username = format!("ops{:02}", index + 1);
                draft.password = secret;
                state.server_draft = Some(draft);
                assert!(server_service::save_server_draft(&mut state));
                let server_id = state.selected_server_id.clone().unwrap();
                for cmd_index in 0..(1 + index % 3) {
                    state.commands.push(Command::new(
                        Some(server_id.clone()),
                        format!("Check {index:02}-{cmd_index}"),
                        String::new(),
                        format!("echo server-{index:02}-cmd-{cmd_index}"),
                        30,
                        cmd_index,
                        true,
                        None,
                        Vec::new(),
                    ));
                }
                server_ids.push(server_id);
            }
            assert_eq!(state.servers.len(), 14);
            assert!(storage::persist(&mut state));
        }

        let db_bytes = fs::read(dir.join("data").join("rim-runner.db")).unwrap();
        for secret in &secrets {
            assert!(!db_bytes.windows(secret.len()).any(|w| w == secret.as_bytes()));
        }

        let deleted = server_ids[6].clone();
        {
            let conn = database::open_database_at(&dir).unwrap();
            let mut state = storage::load_state(conn).unwrap();
            assert!(matches!(state.vault, VaultState::Locked));
            assert_eq!(state.servers.len(), 14);
            assert_eq!(
                state.servers.iter().map(|s| s.port).collect::<std::collections::HashSet<_>>().len(),
                14
            );
            assert!(state.servers.iter().all(|s| s.password.is_empty()));
            for (index, server_id) in server_ids.iter().enumerate() {
                let cmds: Vec<&Command> = state
                    .commands
                    .iter()
                    .filter(|c| c.server_id.as_deref() == Some(server_id.as_str()))
                    .collect();
                assert_eq!(cmds.len(), 1 + index % 3);
                assert!(cmds.iter().all(|c| c.command_text.contains(&format!("server-{index:02}"))));
            }
            assert!(vault_service::unlock_vault(&mut state, master));
            server_service::delete_server(&mut state, &deleted);
        }

        {
            let conn = database::open_database_at(&dir).unwrap();
            let state = storage::load_state(conn).unwrap();
            assert_eq!(state.servers.len(), 13);
            assert!(!state.servers.iter().any(|s| s.id == deleted));
            assert!(!state.commands.iter().any(|c| c.server_id.as_deref() == Some(deleted.as_str())));
            assert_eq!(state.commands.len(), (0..14).filter(|&i| i != 6).map(|i| 1 + i % 3).sum());
            let integrity: String = state.db.as_ref().unwrap()
                .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
                .unwrap();
            assert_eq!(integrity, "ok");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn closing_while_idle_locks_vault_and_preserves_config() {
        let dir = std::env::temp_dir().join(format!("rim qa idle {}", Uuid::new_v4()));
        let secret = "IDLE_CLOSE_SECRET_PASSWORD";
        {
            let conn = database::open_database_at(&dir).unwrap();
            let mut state = storage::load_state(conn).unwrap();
            assert!(vault_service::setup_master(&mut state, "master-idle-123", "master-idle-123"));
            let mut draft = ServerDraft::create();
            draft.name = "IDLE-RHEL".into();
            draft.host = "10.20.30.40".into();
            draft.port = "2222".into();
            draft.username = "ops".into();
            draft.password = secret.into();
            state.server_draft = Some(draft);
            assert!(server_service::save_server_draft(&mut state));
            assert!(state.vault.is_unlocked());
            assert!(state.servers.iter().all(|s| s.password.is_empty()));
            let server_id = state.selected_server_id.clone().unwrap();
            assert_eq!(
                state.vault.store().unwrap()
                    .decrypt_for_server(state.db.as_ref().unwrap(), &server_id)
                    .unwrap(),
                Some(secret.to_string())
            );
            vault_service::lock_vault(&mut state);
            assert!(matches!(state.vault, VaultState::Locked));
            assert!(state.servers.iter().all(|s| s.password.is_empty()));
        }
        {
            let conn = database::open_database_at(&dir).unwrap();
            let mut state = storage::load_state(conn).unwrap();
            assert!(matches!(state.vault, VaultState::Locked));
            let server = state.servers.iter().find(|s| s.name == "IDLE-RHEL").unwrap();
            assert_eq!(server.port, 2222);
            assert_eq!(server.connection_status.to_string(), "Unknown");
            assert!(!vault_service::unlock_vault(&mut state, "wrong-master-password"));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unwritable_app_folder_reports_clean_error() {
        let dir = std::env::temp_dir().join(format!("rim qa readonly {}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("data"), b"file blocking data directory").unwrap();

        let err = database::open_database_at(&dir).expect_err("database tidak dapat dibuat");
        assert!(matches!(err, AppError::Io(_)));
        assert!(!err.user_message().is_empty());

        let blocked_file = dir.join("data").join("evidence.txt");
        let save_err = evidence_service::save_text(&blocked_file, "isi").err().unwrap();
        assert!(matches!(save_err, AppError::Io(_)) || matches!(save_err, AppError::Config(_)));
        assert!(!save_err.user_message().contains("password"));
        let _ = fs::remove_dir_all(&dir);
    }
}
