use std::path::PathBuf;

/// Full-text search hit returned by SQLite FTS5.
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

/// Tag name and number of notes carrying that tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: usize,
}

/// Recently opened note record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentNoteRecord {
    pub title: String,
    pub file_path: PathBuf,
    pub opened_at: String,
    pub open_count: i64,
}
