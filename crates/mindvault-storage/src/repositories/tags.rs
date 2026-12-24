use std::collections::HashSet;
use std::path::PathBuf;

use rusqlite::{Connection, Transaction, params};

use crate::{NoteSummary, StorageError, TagCount};

pub struct TagRepository;

impl TagRepository {
    /// Replace all tags associated with `note_id`.
    pub fn replace_for_note_in_tx(
        tx: &Transaction<'_>,
        note_id: &str,
        tags: Vec<String>,
    ) -> Result<(), StorageError> {
        tx.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
        let unique_tags: HashSet<String> = tags.into_iter().collect();
        for tag in unique_tags {
            tx.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![tag],
            )?;
            let tag_id: i64 =
                tx.query_row("SELECT id FROM tags WHERE name = ?1", params![tag], |r| {
                    r.get(0)
                })?;
            tx.execute(
                "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
                params![note_id, tag_id],
            )?;
        }
        Ok(())
    }

    /// Return all tags for a specific note `rel_path`.
    pub fn tags_for(conn: &Connection, rel_path: &str) -> Result<Vec<String>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT t.name
             FROM tags t
             JOIN note_tags nt ON nt.tag_id = t.id
             JOIN notes n ON n.id = nt.note_id
             WHERE n.file_path = ?1
             ORDER BY t.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![rel_path], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all tags across the vault with note counts.
    pub fn all_tags(conn: &Connection) -> Result<Vec<TagCount>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT t.name, COUNT(nt.note_id) AS cnt
             FROM tags t
             JOIN note_tags nt ON nt.tag_id = t.id
             GROUP BY t.id, t.name
             ORDER BY cnt DESC, t.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(TagCount {
                name: row.get(0)?,
                count: row.get::<_, i64>(1)? as usize,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all notes carrying a specific tag.
    pub fn notes_with_tag(conn: &Connection, tag: &str) -> Result<Vec<NoteSummary>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT n.id, n.title, n.file_path, n.doc_kind
             FROM notes n
             JOIN note_tags nt ON nt.note_id = n.id
             JOIN tags t ON t.id = nt.tag_id
             WHERE t.name = ?1
             ORDER BY n.title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![tag], |row| {
            Ok(NoteSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                file_path: PathBuf::from(row.get::<_, String>(2)?),
                doc_kind: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
