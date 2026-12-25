use thiserror::Error;

/// Storage layer error type for `.oryntia` JSON storage operations.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Core error: {0}")]
    Core(#[from] mindvault_core::CoreError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
