# Graph Report - rsism_command_runner  (2026-12-25)

## Corpus Check
- 51 files · ~33,687 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 3 file(s) not represented in the graph (top: (none) 1, .ico 1, .rc 1)

## Summary
- 770 nodes · 2010 edges · 56 communities (41 shown, 15 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 138 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6a6102e6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- execution_service.rs
- AppResult
- database.rs
- history_service.rs
- Command
- AppState
- ServerDraft
- layout.rs
- client.rs
- evidence_service.rs
- RIM Command Runner --- BLUEPRINT
- ssh/host_key.rs
- .channel_open_session
- RimApp
- connection_service.rs
- 0001_initial.sql
- state.rs
- 6. Rancangan UI/UX
- AppError
- 7. Data Model SQLite
- server_service.rs
- vault_service.rs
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
- ServerJobState
- 12. Portable Folder Structure
- 18. Catatan untuk AI Coding Agent
- 1. Ringkasan Produk
- 2. Ruang Lingkup
- 3. Target Pengguna dan Skenario
- 4. Teknologi yang Direkomendasikan
- TaxonomyDeleteKind
- 0002_credential_store.sql
- rim-command-runner
- AppStatus
- .new
- CommandFilters
- TestConnectionOutcome
- CommandDraft

## God Nodes (most connected - your core abstractions)
1. `AppState` - 153 edges
2. `AppResult` - 83 edges
3. `LogLevel` - 32 edges
4. `RIM Command Runner --- BLUEPRINT` - 31 edges
5. `h_rule()` - 27 edges
6. `Ui` - 27 edges
7. `show()` - 21 edges
8. `Command` - 20 edges
9. `Server` - 20 edges
10. `primary_button()` - 20 edges

## Surprising Connections (you probably didn't know these)
- `filename_suggestion_is_sanitized()` --calls--> `suggest_evidence_filename()`  [INFERRED]
  src/application/execution_service.rs → src/application/evidence_service.rs
- `evidence_for_execution()` --calls--> `render_evidence()`  [INFERRED]
  src/application/evidence_service.rs → src/export/txt_exporter.rs
- `history_for()` --references--> `ExecutionItemRecord`  [INFERRED]
  src/application/execution_service.rs → src/storage/execution_repository.rs
- `show_history_detail()` --calls--> `format_timestamp()`  [INFERRED]
  src/ui/history.rs → src/export/txt_exporter.rs
- `show_history_table()` --calls--> `format_timestamp()`  [INFERRED]
  src/ui/history.rs → src/export/txt_exporter.rs

## Import Cycles
- 1-file cycle: `src/ssh/client.rs -> src/ssh/client.rs`
- 2-file cycle: `src/ui/command_list.rs -> src/ui/layout.rs -> src/ui/command_list.rs`
- 2-file cycle: `src/ui/console.rs -> src/ui/layout.rs -> src/ui/console.rs`
- 2-file cycle: `src/ui/history.rs -> src/ui/layout.rs -> src/ui/history.rs`
- 2-file cycle: `src/ui/layout.rs -> src/ui/server_list.rs -> src/ui/layout.rs`

## Communities (56 total, 15 thin omitted)

### Community 0 - "execution_service.rs"
Cohesion: 0.05
Nodes (62): buffered_lines_reassemble_split_packets(), cancel_execution(), cancellation_marks_running_cancelled_and_pending_skipped(), classify_run(), closing_receiver_during_execution_keeps_history_consistent(), command_without_output_marks_empty_and_succeeds(), CommandSnapshot, effective_concurrency() (+54 more)

### Community 1 - "AppResult"
Cohesion: 0.07
Nodes (53): Category, Tag, AppResult, Server, main(), corrupted_credential_is_rejected(), CredentialStore, get_credential() (+45 more)

### Community 2 - "database.rs"
Cohesion: 0.25
Nodes (15): app_dir(), backup_database(), data_dir(), db_path(), evidence_dir(), logs_dir(), open_connection(), open_connection_at() (+7 more)

### Community 3 - "history_service.rs"
Cohesion: 0.08
Nodes (47): apply_retention(), date_filter_matches_displayed_local_date(), DEFAULT_RETENTION, filters_by_server_and_date(), item(), mem_db(), open_history(), prune_now() (+39 more)

### Community 4 - "Command"
Cohesion: 0.08
Nodes (12): Command, filter_by_category_tag_and_search(), sample_command(), selection_starts_deselected_and_has_tag_works(), ConnectionStatus, Error, Offline, Online (+4 more)

### Community 5 - "AppState"
Cohesion: 0.12
Nodes (23): add_category(), add_tag(), category_usage_count(), confirm_delete_taxonomy(), delete_command(), deleting_used_category_requires_replacement_and_preserves_commands(), move_command(), normalize_order() (+15 more)

### Community 6 - "ServerDraft"
Cohesion: 0.18
Nodes (4): ServerDraft, ServerFormMode, Create, Edit

### Community 7 - "layout.rs"
Cohesion: 0.08
Nodes (56): Ui, AppTab, History, Run, Taxonomy, show_modal(), col_header(), row_actions() (+48 more)

### Community 8 - "client.rs"
Cohesion: 0.10
Nodes (16): append_capped(), append_capped_respects_utf8_char_boundaries(), AUTH_TIMEOUT, CONNECT_TIMEOUT, execute_command(), execute_command_respects_timeout_and_cancellation(), execute_command_streams_stdout_stderr_and_exit_codes(), HostKeyInspection (+8 more)

### Community 9 - "evidence_service.rs"
Cohesion: 0.12
Nodes (23): empty_server_name_falls_back(), evidence_folder(), evidence_for_execution(), evidence_for_execution_loads_snapshot_without_credentials(), parent_dir(), request_evidence_export(), save_text(), suggest_evidence_filename() (+15 more)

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
Cohesion: 0.20
Nodes (3): RimApp, drain_events(), close_history()

### Community 14 - "connection_service.rs"
Cohesion: 0.25
Nodes (12): accept_host_key(), apply_outcome(), can_test_connection(), drain_results(), first_seen_prompt_does_not_authenticate_and_accept_triggers_test(), mismatch_prompt_rejects_without_changing_stored_key(), open_temp_db(), queue_host_key_prompt() (+4 more)

### Community 15 - "0001_initial.sql"
Cohesion: 0.20
Nodes (15): categories, command_tags, commands, execution_items, executions, idx_command_tags_tag_id, idx_commands_server_id, idx_execution_items_execution_id (+7 more)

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
Cohesion: 0.26
Nodes (12): stored_fingerprint(), create_and_delete_server_cascades_commands(), delete_server(), request_delete_server(), save_server_draft(), select_server(), set_visible_servers_checked(), start_create_server() (+4 more)

### Community 21 - "vault_service.rs"
Cohesion: 0.33
Nodes (8): lock_vault(), reveal_server_password(), save_server_encrypts_password_and_requires_unlock_to_read(), setup_master(), setup_rejects_short_or_mismatched_master(), submit_vault_draft(), unlock_vault(), VaultDraft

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

### Community 32 - "ServerJobState"
Cohesion: 0.20
Nodes (7): ServerJobState, Cancelled, Failed, Partial, Queued, Running, Success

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

### Community 46 - "AppStatus"
Cohesion: 0.22
Nodes (9): AppStatus, Authenticating, Cancelling, Completed, Connecting, Failed, Partial, Ready (+1 more)

### Community 48 - "CommandFilters"
Cohesion: 0.29
Nodes (3): CommandFilters, filters_do_not_change_selection(), HistoryFilters

### Community 49 - "TestConnectionOutcome"
Cohesion: 0.40
Nodes (5): TestConnectionOutcome, Failed, HostKeyFirstSeen, HostKeyMismatch, Success

## Knowledge Gaps
- **64 isolated node(s):** `Info`, `Command`, `Stdout`, `Stderr`, `Success` (+59 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 237 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `AppState` to `execution_service.rs`, `AppResult`, `history_service.rs`, `Command`, `ServerDraft`, `layout.rs`, `evidence_service.rs`, `RimApp`, `connection_service.rs`, `.new`, `state.rs`, `AppStatus`, `CommandDraft`, `CommandFilters`, `server_service.rs`, `vault_service.rs`, `TestConnectionOutcome`?**
  _High betweenness centrality (0.239) - this node is a cross-community bridge._
- **Are the 15 inferred relationships involving `h_rule()` (e.g. with `show_modal()` and `show_action_bar()`) actually correct?**
  _`h_rule()` has 15 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Info`, `Command`, `Stdout` to the rest of the system?**
  _64 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `execution_service.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05143570536828964 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `database.rs`, `history_service.rs`, `client.rs`, `evidence_service.rs`, `ssh/host_key.rs`, `state.rs`, `AppError`, `connect_authenticated`, `test_connection`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **Should `AppResult` be split into smaller, more focused modules?**
  _Cohesion score 0.06641198942109904 - nodes in this community are weakly interconnected._
- **Why does `LogLevel` connect `execution_service.rs` to `AppResult`, `history_service.rs`, `AppState`, `layout.rs`, `evidence_service.rs`, `connection_service.rs`, `.new`, `state.rs`, `server_service.rs`, `vault_service.rs`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._