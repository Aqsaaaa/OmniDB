use thiserror::Error;

/// Unified error type returned by all `omnidb-core` operations.
#[derive(Debug, Error)]
pub enum OmniError {
    #[error("connection error: {0}")]
    Connection(String),

    #[error("query error: {0}")]
    Query(String),

    #[error("unsupported database engine: {0}")]
    UnsupportedEngine(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("keyring error: {0}")]
    Keyring(String),

    #[error("process error: {0}")]
    Process(String),

    #[error("download error: {0}")]
    Download(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid input: {0}")]
    InvalidInput(String),
}

pub type Result<T> = std::result::Result<T, OmniError>;

