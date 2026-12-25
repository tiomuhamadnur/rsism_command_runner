# Graph Report - rsism_command_runner  (2026-12-25)

## Corpus Check
- 50 files · ~29,350 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 3 file(s) not represented in the graph (top: (none) 1, .ico 1, .rc 1)

## Summary
- 713 nodes · 1857 edges · 46 communities (38 shown, 8 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 108 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ef7dd789`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- execution_service.rs
- AppResult
- qa.rs
- history_service.rs
- state.rs
- AppState
- vault_service.rs
- card_frame
- client.rs
- layout.rs
- RIM Command Runner --- BLUEPRINT
- ssh/host_key.rs
- .channel_open_session
- RimApp
- connection_service.rs
- 0001_initial.sql
- ui/mod.rs
- 6. Rancangan UI/UX
- AppError
- 7. Data Model SQLite
- server_service.rs
- ConnectionStatus
- connect_authenticated
- 9. SSH Execution Engine
- RIM Command Runner
- 10. Execution Flow dan State Management
- 11. Evidence TXT
- 8. Penyimpanan Credential dan Keamanan
- test_connection
- 15. Test Plan
- SshConnection
- HostKeyVerification
- MonospaceIf
- 12. Portable Folder Structure
- 18. Catatan untuk AI Coding Agent
- 1. Ringkasan Produk
- 2. Ruang Lingkup
- 3. Target Pengguna dan Skenario
- 4. Teknologi yang Direkomendasikan
- TaxonomyDeleteKind
- 0002_credential_store.sql
- rim-command-runner

## God Nodes (most connected - your core abstractions)
1. `AppState` - 135 edges
2. `AppResult` - 83 edges
3. `RIM Command Runner --- BLUEPRINT` - 31 edges
4. `LogLevel` - 30 edges
5. `Ui` - 21 edges
6. `show()` - 20 edges
7. `card_frame()` - 19 edges
8. `run_real_execution()` - 18 edges
9. `ExecutionEvent` - 18 edges
10. `Server` - 18 edges

## Surprising Connections (you probably didn't know these)
- `main()` --references--> `AppResult`  [INFERRED]
  src/main.rs → src/domain/errors.rs
- `filename_suggestion_is_sanitized()` --calls--> `suggest_evidence_filename()`  [INFERRED]
  src/application/execution_service.rs → src/application/evidence_service.rs
- `evidence_for_execution()` --calls--> `render_evidence()`  [INFERRED]
  src/application/evidence_service.rs → src/export/txt_exporter.rs
- `history_for()` --references--> `ExecutionItemRecord`  [INFERRED]
  src/application/execution_service.rs → src/storage/execution_repository.rs
- `show_detail_header()` --calls--> `format_timestamp()`  [INFERRED]
  src/ui/history.rs → src/export/txt_exporter.rs

## Import Cycles
- 1-file cycle: `src/ssh/client.rs -> src/ssh/client.rs`

## Communities (46 total, 8 thin omitted)

### Community 0 - "execution_service.rs"
Cohesion: 0.06
Nodes (55): buffered_lines_reassemble_split_packets(), cancellation_marks_running_cancelled_and_pending_skipped(), classify_run(), closing_receiver_during_execution_keeps_history_consistent(), command_without_output_marks_empty_and_succeeds(), CommandSnapshot, ExecutionTarget, final_status() (+47 more)

### Community 1 - "AppResult"
Cohesion: 0.07
Nodes (53): Category, Tag, AppResult, Server, corrupted_credential_is_rejected(), CredentialStore, get_credential(), has_credential() (+45 more)

### Community 2 - "qa.rs"
Cohesion: 0.08
Nodes (31): empty_server_name_falls_back(), evidence_folder(), evidence_for_execution(), evidence_for_execution_loads_snapshot_without_credentials(), parent_dir(), request_evidence_export(), save_text(), suggest_evidence_filename() (+23 more)

### Community 3 - "history_service.rs"
Cohesion: 0.12
Nodes (40): apply_retention(), close_history(), date_filter_matches_displayed_local_date(), DEFAULT_RETENTION, filters_by_server_and_date(), item(), mem_db(), open_history() (+32 more)

### Community 4 - "state.rs"
Cohesion: 0.05
Nodes (20): Command, filter_by_category_tag_and_search(), sample_command(), selection_starts_deselected_and_has_tag_works(), ActiveExecution, CommandDraft, CommandFilters, ConfirmationKind (+12 more)

### Community 5 - "AppState"
Cohesion: 0.11
Nodes (31): add_category(), add_tag(), category_usage_count(), confirm_delete_taxonomy(), delete_command(), deleting_used_category_requires_replacement_and_preserves_commands(), move_command(), normalize_order() (+23 more)

### Community 6 - "vault_service.rs"
Cohesion: 0.07
Nodes (25): lock_vault(), save_server_encrypts_password_and_requires_unlock_to_read(), setup_master(), setup_rejects_short_or_mismatched_master(), submit_vault_draft(), unlock_vault(), AppStatus, Authenticating (+17 more)

### Community 7 - "card_frame"
Cohesion: 0.17
Nodes (15): reveal_server_password(), show_modal(), show_delete_server_confirmation(), show_modal(), show_overwrite_confirmation(), show_run_confirmation(), show_modal(), card_frame() (+7 more)

### Community 8 - "client.rs"
Cohesion: 0.10
Nodes (16): append_capped(), append_capped_respects_utf8_char_boundaries(), AUTH_TIMEOUT, CONNECT_TIMEOUT, execute_command(), execute_command_respects_timeout_and_cancellation(), execute_command_streams_stdout_stderr_and_exit_codes(), HostKeyInspection (+8 more)

### Community 9 - "layout.rs"
Cohesion: 0.16
Nodes (16): Ui, secondary_small(), show_filters(), level_colors(), render_line(), show(), show_detail_header(), show_item() (+8 more)

### Community 10 - "RIM Command Runner --- BLUEPRINT"
Cohesion: 0.09
Nodes (21): 13. Struktur Project Rust, 14. Development Phases dan To-Do List, 16. Release Acceptance Checklist, 17. Prioritas Implementasi, 19. Keputusan Desain yang Dikunci untuk Versi 1.0, 20. Addendum v1.1 — Category dan Tag, 5. Arsitektur Aplikasi, Alur eksekusi (+13 more)

### Community 11 - "ssh/host_key.rs"
Cohesion: 0.27
Nodes (12): delete(), fingerprint_from_generated_key_is_sha256(), from_public_key(), get(), host_key_trust_lookup_and_mismatch(), HostKeyInfo, info(), mark_verified() (+4 more)

### Community 12 - ".channel_open_session"
Cohesion: 0.18
Nodes (4): Channel, DropSessionHandler, ExecHandler, LocalSshHandler

### Community 13 - "RimApp"
Cohesion: 0.15
Nodes (4): RimApp, drain_events(), main(), apply_style()

### Community 14 - "connection_service.rs"
Cohesion: 0.24
Nodes (13): accept_host_key(), apply_outcome(), can_test_connection(), drain_results(), first_seen_prompt_does_not_authenticate_and_accept_triggers_test(), mismatch_prompt_rejects_without_changing_stored_key(), open_temp_db(), reject_host_key() (+5 more)

### Community 15 - "0001_initial.sql"
Cohesion: 0.26
Nodes (12): categories, command_tags, commands, execution_items, executions, idx_command_tags_tag_id, idx_commands_server_id, idx_execution_items_execution_id (+4 more)

### Community 16 - "ui/mod.rs"
Cohesion: 0.19
Nodes (4): AUTHOR_NAME, LINKEDIN_URL, Palette, widget()

### Community 17 - "6. Rancangan UI/UX"
Cohesion: 0.18
Nodes (11): 6.1 Main Window, 6.2 Header, 6.3 Server Selection, 6.4 Server Connection Form, 6.5.1 Category dan Tag untuk Command, 6.5 Command List, 6.6 Checkbox dan tombol Run, 6.7 Confirmation Dialog (+3 more)

### Community 18 - "AppError"
Cohesion: 0.18
Nodes (7): AppError, Config, Credential, Database, Io, Ssh, connect_error()

### Community 19 - "7. Data Model SQLite"
Cohesion: 0.20
Nodes (10): 7.1 Table: servers, 7.2 Table: commands, 7.3 Table: categories, 7.3 Table: ssh_host_keys, 7.4 Table: tags, 7.5 Table: command_tags, 7.6 Database rules, 7.6 Table: executions (+2 more)

### Community 20 - "server_service.rs"
Cohesion: 0.33
Nodes (9): create_and_delete_server_cascades_commands(), delete_server(), request_delete_server(), save_server_draft(), select_server(), start_create_server(), start_edit_server(), validation_rejects_invalid_port_and_empty_name() (+1 more)

### Community 21 - "ConnectionStatus"
Cohesion: 0.25
Nodes (5): ConnectionStatus, Error, Offline, Online, Unknown

### Community 22 - "connect_authenticated"
Cohesion: 0.33
Nodes (3): connect_authenticated(), KeyHandler, observed_key()

### Community 23 - "9. SSH Execution Engine"
Cohesion: 0.33
Nodes (6): 9.1 Koneksi, 9.2 Eksekusi command, 9.3 Timeout, 9.4 Cancellation, 9.5 Exit code dan status, 9. SSH Execution Engine

### Community 24 - "RIM Command Runner"
Cohesion: 0.33
Nodes (5): Build & Test, Keterbatasan Pemulihan, Master Password & Credential, Menjalankan, RIM Command Runner

### Community 25 - "10. Execution Flow dan State Management"
Cohesion: 0.40
Nodes (5): 10. Execution Flow dan State Management, Application states, Aturan UI, Command states, Event model

### Community 26 - "11. Evidence TXT"
Cohesion: 0.40
Nodes (5): 11.1 Fungsi, 11.2 Nama file, 11.3 Isi file, 11.4 Export behavior, 11. Evidence TXT

### Community 27 - "8. Penyimpanan Credential dan Keamanan"
Cohesion: 0.40
Nodes (5): 8.1 Rekomendasi proteksi, 8.2 SSH host key verification, 8.3 Hak akses server, 8.4 Perlindungan evidence, 8. Penyimpanan Credential dan Keamanan

### Community 28 - "test_connection"
Cohesion: 0.50
Nodes (4): dropped_session_reports_error_without_success(), local_ssh_server_host_key_and_password_auth(), spawn_local_ssh_server(), test_connection()

### Community 29 - "15. Test Plan"
Cohesion: 0.50
Nodes (4): 15. Test Plan, Functional tests, Operational tests, Security tests

### Community 31 - "HostKeyVerification"
Cohesion: 0.50
Nodes (4): HostKeyVerification, FirstSeen, Matched, Mismatch

### Community 33 - "12. Portable Folder Structure"
Cohesion: 0.67
Nodes (3): 12. Portable Folder Structure, Portabilitas credential, Portable rules

### Community 34 - "18. Catatan untuk AI Coding Agent"
Cohesion: 0.67
Nodes (3): 18. Catatan untuk AI Coding Agent, Aturan kerja, Cara memulai

### Community 35 - "1. Ringkasan Produk"
Cohesion: 0.67
Nodes (3): 1. Ringkasan Produk, Prinsip desain, Tujuan utama

### Community 36 - "2. Ruang Lingkup"
Cohesion: 0.67
Nodes (3): 2.1 Fitur masuk ruang lingkup, 2.2 Tidak masuk ruang lingkup versi awal, 2. Ruang Lingkup

### Community 37 - "3. Target Pengguna dan Skenario"
Cohesion: 0.67
Nodes (3): 3. Target Pengguna dan Skenario, Pengguna, Skenario utama

### Community 38 - "4. Teknologi yang Direkomendasikan"
Cohesion: 0.67
Nodes (3): 4. Teknologi yang Direkomendasikan, Catatan pemilihan library, Target build

### Community 39 - "TaxonomyDeleteKind"
Cohesion: 0.67
Nodes (3): TaxonomyDeleteKind, Category, Tag

## Knowledge Gaps
- **55 isolated node(s):** `rim-command-runner`, `Config`, `Database`, `Io`, `Credential` (+50 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 220 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `AppState` to `execution_service.rs`, `AppResult`, `qa.rs`, `history_service.rs`, `state.rs`, `vault_service.rs`, `card_frame`, `layout.rs`, `RimApp`, `connection_service.rs`, `server_service.rs`?**
  _High betweenness centrality (0.238) - this node is a cross-community bridge._
- **What connects `rim-command-runner`, `Config`, `Database` to the rest of the system?**
  _55 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `execution_service.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05510388437217705 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `execution_service.rs`, `qa.rs`, `history_service.rs`, `state.rs`, `client.rs`, `ssh/host_key.rs`, `RimApp`, `AppError`, `connect_authenticated`, `test_connection`?**
  _High betweenness centrality (0.130) - this node is a cross-community bridge._
- **Should `AppResult` be split into smaller, more focused modules?**
  _Cohesion score 0.07497565725413827 - nodes in this community are weakly interconnected._
- **Why does `LogLevel` connect `execution_service.rs` to `AppResult`, `qa.rs`, `history_service.rs`, `state.rs`, `AppState`, `vault_service.rs`, `layout.rs`, `connection_service.rs`, `server_service.rs`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Should `qa.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0797872340425532 - nodes in this community are weakly interconnected._