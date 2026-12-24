use std::path::PathBuf;

use mindvault_core::DocumentKind;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::{NoteSummary, RecentNoteRecord, SearchHit, StorageError};

pub struct NoteRepository;

impl NoteRepository {
    /// Fast check to skip re-indexing documents whose content hash has not changed.
    pub fn is_hash_unchanged_in_tx(
        tx: &Transaction<'_>,
        rel_path: &str,
        content_hash: &str,
    ) -> Result<bool, StorageError> {
        let existing: Option<String> = tx
            .prepare_cached("SELECT content_hash FROM notes WHERE file_path = ?1")?
            .query_row(params![rel_path], |r| r.get(0))
            .optional()?;
        Ok(existing.as_deref() == Some(content_hash))
    }

    /// Insert or update a note row and its FTS5 full-text index entry, returning `note_id`.
    pub fn upsert_in_tx(
        tx: &Transaction<'_>,
        title: &str,
        rel_path: &str,
        kind: DocumentKind,
        content_hash: &str,
        content: &str,
    ) -> Result<String, StorageError> {
        let existing_id: Option<String> = tx
            .query_row(
                "SELECT id FROM notes WHERE file_path = ?1",
                params![rel_path],
                |r| r.get(0),
            )
            .optional()?;

        let note_id = match existing_id {
            Some(id) => {
                tx.execute(
                    "UPDATE notes SET title = ?1, doc_kind = ?2, content_hash = ?3, updated_at = datetime('now'), indexed_at = datetime('now') WHERE id = ?4",
                    params![title, kind.badge_label(), content_hash, id],
                )?;
                id
            }
            None => {
                let id = Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO notes (id, title, file_path, doc_kind, content_hash, created_at, updated_at, indexed_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, datetime('now'), datetime('now'), datetime('now'))",
                    params![id, title, rel_path, kind.badge_label(), content_hash],
                )?;
                id
            }
        };

        tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
        tx.execute(
            "INSERT INTO notes_fts (note_id, title, file_path, body) VALUES (?1, ?2, ?3, ?4)",
            params![note_id, title, rel_path, content],
        )?;

        Ok(note_id)
    }

    /// Replace aliases for a note inside a transaction.
    pub fn replace_aliases_in_tx(
        tx: &Transaction<'_>,
        note_id: &str,
        aliases: &[String],
    ) -> Result<(), StorageError> {
        tx.execute("DELETE FROM aliases WHERE note_id = ?1", params![note_id])?;
        for alias in aliases {
            let trimmed = alias.trim();
            if !trimmed.is_empty() {
                tx.execute(
                    "INSERT INTO aliases (note_id, alias) VALUES (?1, ?2)",
                    params![note_id, trimmed],
                )?;
            }
        }
        Ok(())
    }

    /// Delete a note by `file_path` (cascades to links, note_tags, aliases, recent_notes).
    pub fn delete_by_path_in_tx(
        tx: &Transaction<'_>,
        rel_path: &str,
    ) -> Result<(), StorageError> {
        if let Some(note_id) = tx
            .query_row(
                "SELECT id FROM notes WHERE file_path = ?1",
                params![rel_path],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
            tx.execute("DELETE FROM notes WHERE id = ?1", params![note_id])?;
        }
        Ok(())
    }

    /// List all indexed notes ordered by title.
    pub fn list_all(conn: &Connection) -> Result<Vec<NoteSummary>, StorageError> {
        let mut stmt = conn.prepare_cached(
            "SELECT id, title, file_path, doc_kind FROM notes ORDER BY title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(NoteSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                file_path: PathBuf::from(row.get::<_, String>(2)?),
                doc_kind: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Full-text search via SQLite FTS5.
    pub fn search_fts(
        conn: &Connection,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, StorageError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            let mut stmt = conn.prepare_cached(
                "SELECT id, title, file_path, doc_kind FROM notes ORDER BY updated_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit as i64], |row| {
                Ok(SearchHit {
                    note_id: row.get(0)?,
                    title: row.get(1)?,
                    file_path: PathBuf::from(row.get::<_, String>(2)?),
                    doc_kind: row.get(3)?,
                    snippet: String::new(),
                })
            })?;
            return Ok(rows.collect::<Result<Vec<_>, _>>()?);
        }

        let fts_query = build_fts_query(trimmed);
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }

        let mut stmt = conn.prepare_cached(
            "SELECT n.id, n.title, n.file_path, n.doc_kind, snippet(notes_fts, 3, '', '', '…', 14)
             FROM notes_fts f
             JOIN notes n ON n.id = f.note_id
             WHERE notes_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_query, limit as i64], |row| {
            Ok(SearchHit {
                note_id: row.get(0)?,
                title: row.get(1)?,
                file_path: PathBuf::from(row.get::<_, String>(2)?),
                doc_kind: row.get(3)?,
                snippet: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Record a note open event in `recent_notes`.
    pub fn record_recent(conn: &Connection, rel_path: &str) -> Result<(), StorageError> {
        if let Some(note_id) = conn
            .query_row(
                "SELECT id FROM notes WHERE file_path = ?1",
                params![rel_path],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            conn.execute(
                "INSERT INTO recent_notes (note_id, opened_at, open_count)
                 VALUES (?1, datetime('now'), 1)
                 ON CONFLICT(note_id) DO UPDATE SET
                   opened_at = datetime('now'),
                   open_count = open_count + 1",
                params![note_id],
            )?;
        }
        Ok(())
    }

    /// Fetch recently opened notes.
    pub fn recent_notes(
        conn: &Connection,
        limit: usize,
    ) -> Result<Vec<RecentNoteRecord>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT n.title, n.file_path, r.opened_at, r.open_count
             FROM recent_notes r
             JOIN notes n ON n.id = r.note_id
             ORDER BY r.opened_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(RecentNoteRecord {
                title: row.get(0)?,
                file_path: PathBuf::from(row.get::<_, String>(1)?),
                opened_at: row.get(2)?,
                open_count: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}

fn build_fts_query(input: &str) -> String {
    input
        .split_whitespace()
        .map(|term| {
            let clean: String = term
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if clean.is_empty() {
                String::new()
            } else {
                format!("{clean}*")
            }
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
