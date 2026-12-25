use crate::domain::command::{Category, Command, Tag};
use crate::domain::errors::AppResult;
use crate::domain::execution::{ConsoleLine, ExecutionEvent, LogLevel, separator};
use crate::domain::server::{ConnectionStatus, Server};
use crate::security::credential_store::CredentialStore;
use crate::storage::execution_repository::{ExecutionItemRecord, ExecutionRecord};
use crate::ssh::host_key::HostKeyInfo;
use rusqlite::Connection;
use std::collections::HashSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};

pub const GLOBAL_SCOPE_KEY: &str = "__GLOBAL__";

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppStatus {
    Ready,
    Connecting,
    Authenticating,
    Running,
    Cancelling,
    Completed,
    Partial,
    Failed,
}

impl fmt::Display for AppStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Ready => "Ready",
            Self::Connecting => "Connecting",
            Self::Authenticating => "Authenticating",
            Self::Running => "Running",
            Self::Cancelling => "Cancelling",
            Self::Completed => "Completed",
            Self::Partial => "Partial",
            Self::Failed => "Failed",
        };
        f.write_str(label)
    }
}

pub enum VaultState {
    Setup,
    Locked,
    Unlocked(CredentialStore),
    Error(String),
}

impl VaultState {
    pub fn store(&self) -> Option<&CredentialStore> {
        match self {
            Self::Unlocked(store) => Some(store),
            _ => None,
        }
    }

    pub fn is_unlocked(&self) -> bool {
        matches!(self, Self::Unlocked(_))
    }
}

#[derive(Clone, Default)]
pub struct VaultDraft {
    pub master: String,
    pub confirm: String,
    pub show_password: bool,
    pub error: Option<String>,
}

impl fmt::Debug for VaultDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultDraft")
            .field("master", &"[REDACTED]")
            .field("confirm", &"[REDACTED]")
            .field("error", &self.error)
            .finish()
    }
}

impl Drop for VaultDraft {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.master.zeroize();
        self.confirm.zeroize();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppTab {
    #[default]
    Run,
    History,
    Taxonomy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerJobState {
    Queued,
    Running,
    Success,
    Partial,
    Failed,
    Cancelled,
}

impl ServerJobState {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Success => "Success",
            Self::Partial => "Partial",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn is_done(self) -> bool {
        !matches!(self, Self::Queued | Self::Running)
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ServerJobProgress {
    pub server_id: String,
    pub server_name: String,
    pub address: String,
    pub state: ServerJobState,
    pub total: usize,
    pub finished: usize,
    pub execution_id: Option<String>,
}

#[allow(dead_code)]
pub struct ActiveExecution {
    pub batch_id: String,
    pub server_label: String,
    pub total: usize,
    pub finished: usize,
    pub max_concurrency: usize,
    pub jobs: Vec<ServerJobProgress>,
    pub cancel: Arc<AtomicBool>,
    pub receiver: mpsc::Receiver<ExecutionEvent>,
}

impl ActiveExecution {
    pub fn done_servers(&self) -> usize {
        self.jobs.iter().filter(|j| j.state.is_done()).count()
    }

    pub fn total_servers(&self) -> usize {
        self.jobs.len()
    }
}

#[derive(Debug, Clone)]
pub struct HostKeyPrompt {
    pub server_id: String,
    pub server_label: String,
    pub host: String,
    pub port: u16,
    pub info: HostKeyInfo,
    pub expected_fingerprint: Option<String>,
}

#[derive(Debug, Clone)]
pub enum TestConnectionOutcome {
    Success {
        server_id: String,
        fingerprint: String,
    },
    Failed {
        server_id: String,
        message: String,
    },
    HostKeyFirstSeen {
        server_id: String,
        info: HostKeyInfo,
    },
    HostKeyMismatch {
        server_id: String,
        expected: String,
        info: HostKeyInfo,
    },
}

#[derive(Debug, Clone, Default)]
pub struct CommandFilters {
    pub category_id: Option<String>,
    pub tag_id: Option<String>,
    pub search: String,
}

impl CommandFilters {
    pub fn is_active(&self) -> bool {
        self.category_id.is_some() || self.tag_id.is_some() || !self.search.trim().is_empty()
    }

    pub fn clear(&mut self) {
        self.category_id = None;
        self.tag_id = None;
        self.search.clear();
    }
}

#[derive(Debug, Clone, Default)]
pub struct HistoryFilters {
    pub server: Option<String>,
    pub date: String,
}

impl HistoryFilters {
    pub fn is_active(&self) -> bool {
        self.server.is_some() || !self.date.trim().is_empty()
    }

    pub fn clear(&mut self) {
        self.server = None;
        self.date.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerFormMode {
    Create,
    Edit,
}

#[derive(Clone)]
pub struct ServerDraft {
    pub mode: ServerFormMode,
    pub editing_id: Option<String>,
    pub name: String,
    pub host: String,
    pub port: String,
    pub username: String,
    pub password: String,
    pub show_password: bool,
    pub enabled: bool,
    pub error: Option<String>,
}

impl fmt::Debug for ServerDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServerDraft")
            .field("mode", &self.mode)
            .field("editing_id", &self.editing_id)
            .field("name", &self.name)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("show_password", &self.show_password)
            .field("enabled", &self.enabled)
            .field("error", &self.error)
            .finish()
    }
}

impl Drop for ServerDraft {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.password.zeroize();
    }
}

impl ServerDraft {
    pub fn create() -> Self {
        Self {
            mode: ServerFormMode::Create,
            editing_id: None,
            name: String::new(),
            host: String::new(),
            port: "22".to_string(),
            username: String::new(),
            password: String::new(),
            show_password: false,
            enabled: true,
            error: None,
        }
    }

    pub fn from_server(server: &Server) -> Self {
        Self {
            mode: ServerFormMode::Edit,
            editing_id: Some(server.id.clone()),
            name: server.name.clone(),
            host: server.host.clone(),
            port: server.port.to_string(),
            username: server.username.clone(),
            password: String::new(),
            show_password: false,
            enabled: server.enabled,
            error: None,
        }
    }
}

#[derive(Clone, Default)]
pub struct ChangePasswordDraft {
    pub current: String,
    pub new_password: String,
    pub confirm: String,
    pub show_passwords: bool,
    pub error: Option<String>,
}

impl fmt::Debug for ChangePasswordDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChangePasswordDraft")
            .field("current", &"[REDACTED]")
            .field("new_password", &"[REDACTED]")
            .field("confirm", &"[REDACTED]")
            .field("error", &self.error)
            .finish()
    }
}

impl Drop for ChangePasswordDraft {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.current.zeroize();
        self.new_password.zeroize();
        self.confirm.zeroize();
    }
}

#[derive(Debug, Clone, Default)]
pub struct ResetDatabaseDraft {
    pub confirm_text: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CommandDraft {
    pub editing_id: Option<String>,
    /// Empty means Global (applies to all selected servers).
    pub server_ids: Vec<String>,
    pub name: String,
    pub description: String,
    pub command_text: String,
    pub timeout_seconds: String,
    pub enabled: bool,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub error: Option<String>,
}

impl CommandDraft {
    pub fn create() -> Self {
        Self {
            editing_id: None,
            server_ids: Vec::new(),
            name: String::new(),
            description: String::new(),
            command_text: String::new(),
            timeout_seconds: "60".to_string(),
            enabled: true,
            category_id: None,
            tag_ids: Vec::new(),
            error: None,
        }
    }

    pub fn from_command(command: &Command) -> Self {
        Self {
            editing_id: Some(command.id.clone()),
            server_ids: command.server_ids.clone(),
            name: command.name.clone(),
            description: command.description.clone(),
            command_text: command.command_text.clone(),
            timeout_seconds: command.timeout_seconds.to_string(),
            enabled: command.enabled,
            category_id: command.category_id.clone(),
            tag_ids: command.tag_ids.clone(),
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ConfirmationKind {
    Run {
        server_ids: Vec<String>,
        command_ids: Vec<String>,
        ad_hoc_command: Option<(String, u64)>,
    },
    DeleteServer {
        server_id: String,
    },
    OverwriteFile {
        path: PathBuf,
        content: String,
        label: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxonomyDeleteKind {
    Category,
    Tag,
}

#[derive(Debug, Clone)]
pub struct TaxonomyDeleteDraft {
    pub kind: TaxonomyDeleteKind,
    pub id: String,
    pub name: String,
    pub usage_count: usize,
    pub replacement_id: Option<String>,
}

pub struct AppState {
    pub tab: AppTab,
    pub dark_mode: bool,
    pub status: AppStatus,
    pub active_execution: Option<ActiveExecution>,
    pub last_batch_jobs: Vec<ServerJobProgress>,
    pub servers: Vec<Server>,
    pub server_search: String,
    pub commands: Vec<Command>,
    pub categories: Vec<Category>,
    pub tags: Vec<Tag>,
    pub selected_server_id: Option<String>,
    pub server_draft: Option<ServerDraft>,
    pub command_draft: Option<CommandDraft>,
    pub confirmation: Option<ConfirmationKind>,
    pub taxonomy_open: bool,
    pub taxonomy_new_category: String,
    pub taxonomy_new_tag: String,
    pub taxonomy_delete: Option<TaxonomyDeleteDraft>,
    pub filters: CommandFilters,
    /// Per-group checklist selection: `(scope_key, command_id)` where `scope_key`
    /// is `GLOBAL_SCOPE_KEY` for Global commands or a specific `server.id`.
    pub selected_command_slots: HashSet<(String, String)>,
    pub quick_command: String,
    pub quick_timeout: String,
    /// `0` means run all selected servers concurrently without limit.
    pub max_concurrency: usize,
    pub console_lines: Vec<ConsoleLine>,
    pub console_server_filter: Option<String>,
    pub console_errors_only: bool,
    pub console_expanded: bool,
    pub auto_scroll: bool,
    pub last_execution_id: Option<String>,
    pub history_open: bool,
    pub history_records: Vec<ExecutionRecord>,
    pub history_filters: HistoryFilters,
    pub history_selected_id: Option<String>,
    pub history_items: Vec<ExecutionItemRecord>,
    pub db: Option<Connection>,
    pub vault: VaultState,
    pub vault_draft: VaultDraft,
    pub change_password_draft: Option<ChangePasswordDraft>,
    pub reset_db_draft: Option<ResetDatabaseDraft>,
    pub test_receiver: Option<mpsc::Receiver<TestConnectionOutcome>>,
    pub test_pending: usize,
    pub host_key_prompt: Option<HostKeyPrompt>,
    pub host_key_queue: Vec<HostKeyPrompt>,
}

impl AppState {
    pub fn empty() -> Self {
        Self {
            tab: AppTab::Run,
            dark_mode: false,
            status: AppStatus::Ready,
            active_execution: None,
            last_batch_jobs: Vec::new(),
            servers: Vec::new(),
            server_search: String::new(),
            commands: Vec::new(),
            categories: Vec::new(),
            tags: Vec::new(),
            selected_server_id: None,
            server_draft: None,
            command_draft: None,
            confirmation: None,
            taxonomy_open: false,
            taxonomy_new_category: String::new(),
            taxonomy_new_tag: String::new(),
            taxonomy_delete: None,
            filters: CommandFilters::default(),
            selected_command_slots: HashSet::new(),
            quick_command: String::new(),
            quick_timeout: "60".to_string(),
            max_concurrency: 5,
            console_lines: Vec::new(),
            console_server_filter: None,
            console_errors_only: false,
            console_expanded: false,
            auto_scroll: true,
            last_execution_id: None,
            history_open: false,
            history_records: Vec::new(),
            history_filters: HistoryFilters::default(),
            history_selected_id: None,
            history_items: Vec::new(),
            db: None,
            vault: VaultState::Locked,
            vault_draft: VaultDraft::default(),
            change_password_draft: None,
            reset_db_draft: None,
            test_receiver: None,
            test_pending: 0,
            host_key_prompt: None,
            host_key_queue: Vec::new(),
        }
    }

    pub fn new() -> Self {
        let mut state = Self::empty();
        state.seed_demo_data();
        state.log(
            LogLevel::Info,
            "RSISM Command Runner ready (in-memory fallback mode without database).",
        );
        state
    }

    pub fn open_and_load() -> AppResult<Self> {
        let conn = crate::storage::database::open_database()?;
        crate::storage::load_state(conn)
    }

    pub fn toggle_theme(&mut self) {
        self.dark_mode = !self.dark_mode;
        if let Some(conn) = self.db.as_ref() {
            let val = if self.dark_mode { "dark" } else { "light" };
            let _ = crate::storage::database::set_setting(conn, "theme", val);
        }
    }

    pub fn lock_vault(&mut self) {
        for server in &mut self.servers {
            use zeroize::Zeroize;
            server.password.zeroize();
        }
        self.vault = VaultState::Locked;
        self.vault_draft = VaultDraft::default();
        self.server_draft = None;
        self.command_draft = None;
        self.confirmation = None;
        self.test_receiver = None;
        self.test_pending = 0;
        self.host_key_prompt = None;
        self.host_key_queue.clear();
        if matches!(self.status, AppStatus::Connecting | AppStatus::Authenticating) {
            self.status = AppStatus::Ready;
        }
        self.log(LogLevel::Info, "Credential vault locked.");
    }

    pub fn decrypt_server_password(&self, server_id: &str) -> AppResult<Option<String>> {
        let Some(conn) = self.db.as_ref() else {
            return Ok(None);
        };
        let Some(store) = self.vault.store() else {
            return Err(crate::domain::errors::AppError::Credential(
                "Credential vault is locked.".to_string(),
            ));
        };
        store.decrypt_for_server(conn, server_id)
    }

    pub(crate) fn seed_demo_data(&mut self) {
        let cat_service = Category::new("Service Management".into(), "Service operations".into(), 0);
        let cat_monitoring = Category::new("Monitoring".into(), "Status checks".into(), 1);
        let cat_system = Category::new("System".into(), "System inspection".into(), 2);
        let cat_ids = (
            cat_service.id.clone(),
            cat_monitoring.id.clone(),
            cat_system.id.clone(),
        );
        self.categories = vec![cat_service, cat_monitoring, cat_system];

        let tag_restart = Tag::new("restart".into());
        let tag_status = Tag::new("status-check".into());
        let tag_zabbix = Tag::new("zabbix".into());
        let tag_daily = Tag::new("daily-check".into());
        let tag_ids = (
            tag_restart.id.clone(),
            tag_status.id.clone(),
            tag_zabbix.id.clone(),
            tag_daily.id.clone(),
        );
        self.tags = vec![tag_restart, tag_status, tag_zabbix, tag_daily];

        let server_1 = Server::new(
            "RHEL-01".into(),
            "10.10.10.101".into(),
            22,
            "admin".into(),
            String::new(),
        );
        let mut server_2 = Server::new(
            "RHEL-02".into(),
            "10.10.10.102".into(),
            2222,
            "opsadmin".into(),
            String::new(),
        );
        server_2.connection_status = ConnectionStatus::Unknown;
        let s1 = server_1.id.clone();
        let s2 = server_2.id.clone();
        self.servers = vec![server_1, server_2];
        self.selected_server_id = Some(s1.clone());

        self.commands = vec![
            Command::new(
                None,
                "Check Disk Usage".into(),
                "Check filesystem usage (all servers)".into(),
                "df -h".into(),
                30,
                0,
                true,
                Some(cat_ids.2.clone()),
                vec![tag_ids.3.clone()],
            ),
            Command::new(
                None,
                "Check Uptime".into(),
                "Check server uptime and load average".into(),
                "uptime".into(),
                30,
                1,
                true,
                Some(cat_ids.2.clone()),
                vec![tag_ids.3.clone()],
            ),
            Command::new(
                Some(s1.clone()),
                "Restart Zabbix Agent".into(),
                "Restart monitoring agent service".into(),
                "sudo systemctl restart zabbix-agent".into(),
                60,
                2,
                true,
                Some(cat_ids.0.clone()),
                vec![tag_ids.0.clone(), tag_ids.2.clone()],
            ),
            Command::new(
                Some(s1.clone()),
                "Check Zabbix Agent".into(),
                "Verify monitoring service status".into(),
                "systemctl is-active zabbix-agent".into(),
                30,
                3,
                true,
                Some(cat_ids.1.clone()),
                vec![tag_ids.1.clone(), tag_ids.2.clone()],
            ),
            Command::new(
                Some(s1),
                "Maintenance Snapshot".into(),
                "Sample disabled command".into(),
                "uname -a".into(),
                30,
                4,
                false,
                None,
                Vec::new(),
            ),
            Command::new(
                Some(s2),
                "Check PostgreSQL".into(),
                "Verify database service status".into(),
                "systemctl is-active postgresql".into(),
                30,
                5,
                true,
                Some(cat_ids.1.clone()),
                vec![tag_ids.1.clone()],
            ),
        ];
    }

    pub fn log(&mut self, level: LogLevel, text: impl Into<String>) {
        self.console_lines.push(ConsoleLine::new(level, text));
    }

    pub fn log_for_server(
        &mut self,
        level: LogLevel,
        server_id: String,
        server_name: String,
        text: impl Into<String>,
    ) {
        self.console_lines
            .push(ConsoleLine::for_server(level, server_id, server_name, text));
    }

    #[allow(dead_code)]
    pub fn push_separator(&mut self) {
        self.console_lines.push(ConsoleLine::plain(separator()));
    }

    pub fn push_separator_for_server(&mut self, server_id: String, server_name: String) {
        self.console_lines
            .push(ConsoleLine::plain_for_server(server_id, server_name, separator()));
    }

    pub fn selected_server(&self) -> Option<&Server> {
        self.selected_server_id
            .as_deref()
            .and_then(|id| self.servers.iter().find(|s| s.id == id))
    }

    pub fn visible_servers(&self) -> Vec<&Server> {
        let query = self.server_search.trim().to_lowercase();
        self.servers
            .iter()
            .filter(|s| {
                query.is_empty()
                    || s.name.to_lowercase().contains(&query)
                    || s.host.to_lowercase().contains(&query)
                    || s.username.to_lowercase().contains(&query)
            })
            .collect()
    }

    pub fn selected_servers(&self) -> Vec<&Server> {
        self.servers.iter().filter(|s| s.selected && s.enabled).collect()
    }

    #[allow(dead_code)]
    pub fn selected_server_mut(&mut self) -> Option<&mut Server> {
        let id = self.selected_server_id.clone()?;
        self.servers.iter_mut().find(|s| s.id == id)
    }

    pub fn server_name(&self, id: &str) -> Option<&str> {
        self.servers.iter().find(|s| s.id == id).map(|s| s.name.as_str())
    }

    pub fn server_commands(&self) -> Vec<&Command> {
        let checked_ids: Vec<&str> = self
            .servers
            .iter()
            .filter(|s| s.selected && s.enabled)
            .map(|s| s.id.as_str())
            .collect();
        if checked_ids.is_empty() {
            return Vec::new();
        }
        let mut items: Vec<&Command> = self
            .commands
            .iter()
            .filter(|c| {
                c.server_ids.is_empty()
                    || c.server_ids
                        .iter()
                        .any(|sid| checked_ids.contains(&sid.as_str()))
            })
            .collect();
        items.sort_by_key(|c| (c.sort_order, c.name.clone()));
        items
    }

    pub fn visible_commands(&self) -> Vec<&Command> {
        self.server_commands()
            .into_iter()
            .filter(|c| {
                c.matches_filter(
                    self.filters.category_id.as_deref(),
                    self.filters.tag_id.as_deref(),
                    &self.filters.search,
                )
            })
            .collect()
    }

    pub fn is_command_slot_selected(&self, scope_key: &str, command_id: &str) -> bool {
        self.selected_command_slots
            .contains(&(scope_key.to_string(), command_id.to_string()))
    }

    pub fn command_ids_for_server(&self, server_id: &str) -> Vec<String> {
        let mut cmds: Vec<&Command> = self
            .commands
            .iter()
            .filter(|c| {
                c.enabled
                    && c.applies_to_server(server_id)
                    && (self.is_command_slot_selected(GLOBAL_SCOPE_KEY, &c.id)
                        || self.is_command_slot_selected(server_id, &c.id)
                        || c.selected)
            })
            .collect();
        cmds.sort_by_key(|c| (c.sort_order, c.name.clone()));
        cmds.into_iter().map(|c| c.id.clone()).collect()
    }

    pub fn total_selected_tasks(&self) -> usize {
        self.selected_servers()
            .into_iter()
            .map(|s| self.command_ids_for_server(&s.id).len())
            .sum()
    }

    pub fn selected_commands(&self) -> Vec<&Command> {
        let checked_ids: Vec<&str> = self
            .servers
            .iter()
            .filter(|s| s.selected && s.enabled)
            .map(|s| s.id.as_str())
            .collect();
        self.server_commands()
            .into_iter()
            .filter(|c| {
                if !c.enabled {
                    return false;
                }
                if c.selected {
                    return true;
                }
                if c.server_ids.is_empty() {
                    return self.is_command_slot_selected(GLOBAL_SCOPE_KEY, &c.id);
                }
                c.server_ids
                    .iter()
                    .any(|sid| checked_ids.contains(&sid.as_str()) && self.is_command_slot_selected(sid, &c.id))
            })
            .collect()
    }

    pub fn filtered_console_lines(&self) -> Vec<&ConsoleLine> {
        self.console_lines
            .iter()
            .filter(|line| {
                if let Some(target_id) = self.console_server_filter.as_deref()
                    && line.server_id.as_deref() != Some(target_id)
                {
                    return false;
                }
                if self.console_errors_only {
                    return matches!(
                        line.level,
                        LogLevel::Error | LogLevel::Stderr | LogLevel::Warning | LogLevel::Command
                    );
                }
                true
            })
            .collect()
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.status,
            AppStatus::Connecting
                | AppStatus::Authenticating
                | AppStatus::Running
                | AppStatus::Cancelling
        )
    }

    pub fn category_name(&self, id: Option<&str>) -> Option<&str> {
        let id = id?;
        self.categories.iter().find(|c| c.id == id).map(|c| c.name.as_str())
    }

    pub fn tag_names(&self, tag_ids: &[String]) -> Vec<&str> {
        tag_ids
            .iter()
            .filter_map(|id| self.tags.iter().find(|t| t.id == *id).map(|t| t.name.as_str()))
            .collect()
    }

    pub fn console_as_text(&self) -> String {
        self.filtered_console_lines()
            .into_iter()
            .map(|line| {
                if line.timestamp.is_empty() {
                    line.text.clone()
                } else if let Some(srv) = line.server_name.as_deref() {
                    format!(
                        "[{}] [{}] [{}] {}",
                        line.timestamp,
                        srv,
                        line.level.label(),
                        line.text
                    )
                } else {
                    format!("[{}] [{}] {}", line.timestamp, line.level.label(), line.text)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_status_ready_with_demo_data() {
        let state = AppState::new();
        assert_eq!(state.status, AppStatus::Ready);
        assert_eq!(state.servers.len(), 2);
        assert!(state.selected_server().is_some());
        assert_eq!(state.selected_commands().len(), 0);
        assert!(!state.is_busy());
    }

    #[test]
    fn filters_do_not_change_selection() {
        let mut state = AppState::new();
        state.servers[0].selected = true;
        let first_id = state.server_commands()[0].id.clone();
        let cmd = state.commands.iter_mut().find(|c| c.id == first_id).unwrap();
        cmd.selected = true;

        state.filters.search = "disk".into();
        assert_eq!(state.visible_commands().len(), 1);
        assert_eq!(state.selected_commands().len(), 1);
        state.filters.clear();
        assert_eq!(state.visible_commands().len(), 5);
        assert_eq!(state.selected_commands().len(), 1);
    }

    #[test]
    fn disabled_command_is_never_selected_for_run() {
        let mut state = AppState::new();
        state.servers[0].selected = true;
        for cmd in &mut state.commands {
            cmd.selected = true;
        }
        assert_eq!(state.selected_commands().len(), 4);
        assert!(state.selected_commands().iter().all(|c| c.enabled));
    }
}
