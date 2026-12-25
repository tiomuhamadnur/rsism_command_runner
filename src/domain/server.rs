use std::fmt;
use uuid::Uuid;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionStatus {
    #[default]
    Unknown,
    Online,
    Offline,
    Error,
}

impl fmt::Display for ConnectionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Unknown => "Unknown",
            Self::Online => "Online",
            Self::Offline => "Offline",
            Self::Error => "Error",
        };
        f.write_str(label)
    }
}

#[derive(Clone)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub enabled: bool,
    pub selected: bool,
    pub connection_status: ConnectionStatus,
}

impl fmt::Debug for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Server")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("enabled", &self.enabled)
            .field("selected", &self.selected)
            .field("connection_status", &self.connection_status)
            .finish()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.password.zeroize();
    }
}

impl Server {
    pub fn new(name: String, host: String, port: u16, username: String, password: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            host,
            port,
            username,
            password,
            enabled: true,
            selected: false,
            connection_status: ConnectionStatus::Unknown,
        }
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn sanitized_file_name(&self) -> String {
        self.name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_server_starts_with_unknown_connection_status() {
        let server = Server::new("RHEL-01".into(), "10.10.10.101".into(), 22, "admin".into(), "".into());
        assert_eq!(server.connection_status, ConnectionStatus::Unknown);
        assert_eq!(server.address(), "10.10.10.101:22");
        assert_eq!(server.sanitized_file_name(), "RHEL-01");
    }

    #[test]
    fn debug_output_redacts_password() {
        let server = Server::new("RHEL-01".into(), "host".into(), 22, "admin".into(), "super-secret".into());
        let debug = format!("{server:?}");
        assert!(!debug.contains("super-secret"));
        assert!(debug.contains("[REDACTED]"));
    }

    #[test]
    fn sanitized_file_name_replaces_invalid_characters() {
        let mut server = Server::new("RHEL/01:prod".into(), "host".into(), 22, "admin".into(), "".into());
        assert_eq!(server.sanitized_file_name(), "RHEL_01_prod");
        server.name = "  ".into();
        assert_eq!(server.sanitized_file_name(), "__");
    }
}
