use std::fmt;
use time::OffsetDateTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Command,
    Stdout,
    Stderr,
    Success,
    Warning,
    Error,
}

impl LogLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Command => "COMMAND",
            Self::Stdout => "STDOUT",
            Self::Stderr => "STDERR",
            Self::Success => "SUCCESS",
            Self::Warning => "WARNING",
            Self::Error => "ERROR",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionOutcome {
    Success,
    Failed,
    Timeout,
    Cancelled,
    Skipped,
    Unknown,
    Simulated,
}

impl fmt::Display for ExecutionOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Success => "SUCCESS",
            Self::Failed => "FAILED",
            Self::Timeout => "TIMEOUT",
            Self::Cancelled => "CANCELLED",
            Self::Skipped => "SKIPPED",
            Self::Unknown => "UNKNOWN",
            Self::Simulated => "SIMULATED",
        };
        f.write_str(label)
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionStatus {
    Running,
    Success,
    Partial,
    Failed,
    Cancelled,
}

impl fmt::Display for ExecutionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Running => "RUNNING",
            Self::Success => "SUCCESS",
            Self::Partial => "PARTIAL",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        };
        f.write_str(label)
    }
}

#[derive(Clone, Debug)]
pub struct ConsoleLine {
    pub timestamp: String,
    pub level: LogLevel,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub text: String,
}

impl ConsoleLine {
    pub fn new(level: LogLevel, text: impl Into<String>) -> Self {
        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let timestamp = now
            .format(&time::macros::format_description!("[hour]:[minute]:[second]"))
            .unwrap_or_else(|_| "--:--:--".to_string());
        Self {
            timestamp,
            level,
            server_id: None,
            server_name: None,
            text: text.into(),
        }
    }

    pub fn for_server(
        level: LogLevel,
        server_id: String,
        server_name: String,
        text: impl Into<String>,
    ) -> Self {
        let mut line = Self::new(level, text);
        line.server_id = Some(server_id);
        line.server_name = Some(server_name);
        line
    }

    #[allow(dead_code)]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            timestamp: String::new(),
            level: LogLevel::Stdout,
            server_id: None,
            server_name: None,
            text: text.into(),
        }
    }

    pub fn plain_for_server(
        server_id: String,
        server_name: String,
        text: impl Into<String>,
    ) -> Self {
        Self {
            timestamp: String::new(),
            level: LogLevel::Stdout,
            server_id: Some(server_id),
            server_name: Some(server_name),
            text: text.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExecutionEvent {
    pub server_id: String,
    pub server_name: String,
    pub level: LogLevel,
    pub text: String,
    pub outcome: Option<ExecutionOutcome>,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub final_status: Option<ExecutionStatus>,
    pub execution_id: Option<String>,
}

impl ExecutionEvent {
    pub fn line(
        server_id: &str,
        server_name: &str,
        level: LogLevel,
        text: impl Into<String>,
    ) -> Self {
        Self {
            server_id: server_id.to_string(),
            server_name: server_name.to_string(),
            level,
            text: text.into(),
            outcome: None,
            exit_code: None,
            duration_ms: 0,
            final_status: None,
            execution_id: None,
        }
    }

    pub fn finished(
        server_id: &str,
        server_name: &str,
        outcome: ExecutionOutcome,
        exit_code: Option<i32>,
        duration_ms: u64,
    ) -> Self {
        Self {
            server_id: server_id.to_string(),
            server_name: server_name.to_string(),
            level: match outcome {
                ExecutionOutcome::Success | ExecutionOutcome::Simulated => LogLevel::Success,
                ExecutionOutcome::Failed | ExecutionOutcome::Unknown => LogLevel::Error,
                _ => LogLevel::Warning,
            },
            text: String::new(),
            outcome: Some(outcome),
            exit_code,
            duration_ms,
            final_status: None,
            execution_id: None,
        }
    }

    pub fn final_status(
        server_id: &str,
        server_name: &str,
        status: ExecutionStatus,
        execution_id: Option<String>,
    ) -> Self {
        Self {
            server_id: server_id.to_string(),
            server_name: server_name.to_string(),
            level: LogLevel::Info,
            text: String::new(),
            outcome: None,
            exit_code: None,
            duration_ms: 0,
            final_status: Some(status),
            execution_id,
        }
    }
}

pub fn separator() -> String {
    "=".repeat(60)
}

pub fn sub_separator() -> String {
    "-".repeat(60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_labels_are_explicit() {
        assert_eq!(LogLevel::Info.label(), "INFO");
        assert_eq!(LogLevel::Command.label(), "COMMAND");
        assert_eq!(LogLevel::Stdout.label(), "STDOUT");
        assert_eq!(LogLevel::Stderr.label(), "STDERR");
        assert_eq!(LogLevel::Success.label(), "SUCCESS");
        assert_eq!(LogLevel::Warning.label(), "WARNING");
        assert_eq!(LogLevel::Error.label(), "ERROR");
    }

    #[test]
    fn separators_are_consistent() {
        assert_eq!(separator().len(), 60);
        assert_eq!(sub_separator().len(), 60);
    }
}
