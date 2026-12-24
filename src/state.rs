use std::fmt;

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

#[derive(Debug)]
pub struct AppState {
    pub status: AppStatus,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            status: AppStatus::Ready,
        }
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
    fn initial_state_is_ready() {
        let state = AppState::new();
        assert_eq!(state.status, AppStatus::Ready);
        assert_eq!(state.status.to_string(), "Ready");
    }
}
