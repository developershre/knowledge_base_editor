use thiserror::Error;

/// Storage layer error type for SQLite operations.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Core error: {0}")]
    Core(#[from] mindvault_core::CoreError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
