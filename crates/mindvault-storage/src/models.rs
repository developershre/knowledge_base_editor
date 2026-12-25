use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Summary of an indexed document in `.oryntia/index.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteSummary {
    pub id: String,
    pub title: String,
    pub file_path: PathBuf,
    pub doc_kind: String,
}

/// Full-text search hit returned from `.oryntia/index.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub note_id: String,
    pub title: String,
    pub file_path: PathBuf,
    pub doc_kind: String,
    pub snippet: String,
}

/// Incoming link (backlink) pointing to a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacklinkRecord {
    pub source_title: String,
    pub source_path: PathBuf,
    pub target_text: String,
}

/// Outgoing link from a note (resolved or unresolved).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingLinkRecord {
    pub target_text: String,
    pub target_path: Option<PathBuf>,
    pub heading: Option<String>,
    pub resolved: bool,
}

/// Resolved edge between two notes for graph visualization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdge {
    pub source_title: String,
    pub source_path: PathBuf,
    pub target_title: String,
    pub target_path: PathBuf,
}

/// Tag name and number of notes carrying that tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: usize,
}

/// Recently opened note record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentNoteRecord {
    pub title: String,
    pub file_path: PathBuf,
    pub opened_at: String,
    pub open_count: i64,
}

/// Aggregate index statistics for the active vault.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VaultStats {
    pub notes_count: usize,
    pub links_count: usize,
    pub tags_count: usize,
}
