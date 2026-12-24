use thiserror::Error;

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum AppError {
    #[error("UI error: {0}")]
    Ui(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Credential error: {0}")]
    Credential(String),

    #[error("SSH error: {0}")]
    Ssh(String),

    #[error("Internal channel error: {0}")]
    Channel(String),
}

pub type AppResult<T> = Result<T, AppError>;
