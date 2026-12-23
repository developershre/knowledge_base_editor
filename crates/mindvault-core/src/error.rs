use std::path::PathBuf;
use thiserror::Error;

/// Core error type for MindVault vault and note operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Vault directory not found: {0}")]
    VaultNotFound(PathBuf),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Note already exists: {0}")]
    NoteAlreadyExists(PathBuf),

    #[error("Folder already exists: {0}")]
    FolderAlreadyExists(PathBuf),

    #[error("Note not found: {0}")]
    NoteNotFound(PathBuf),

    #[error("Filesystem error: {0}")]
    Io(#[from] std::io::Error),
}
