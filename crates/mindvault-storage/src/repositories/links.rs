use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, Transaction, params};

use crate::{BacklinkRecord, GraphEdge, OutgoingLinkRecord, StorageError};

pub struct LinkRepository;

impl LinkRepository {
    /// Replace all outgoing WikiLinks for a given `source_note_id`.
    pub fn replace_outgoing_in_tx(
        tx: &Transaction<'_>,
        source_note_id: &str,
        links: &[(String, Option<String>)],
    ) -> Result<(), StorageError> {
        tx.execute(
            "DELETE FROM links WHERE source_note_id = ?1",
            params![source_note_id],
        )?;
        for (target_text, heading) in links {
            tx.execute(
                "INSERT INTO links (source_note_id, target_note_id, target_text, link_type, heading)
                 VALUES (?1, NULL, ?2, 'wikilink', ?3)",
                params![source_note_id, target_text, heading],
            )?;
        }
        Ok(())
    }

    /// Resolve `target_note_id` for all links using note titles, file stems, and aliases.
    pub fn resolve_all_in_tx(tx: &Transaction<'_>) -> Result<(), StorageError> {
        let mut target_map: HashMap<String, String> = HashMap::new();

        {
            let mut stmt = tx.prepare("SELECT id, title, file_path FROM notes")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for row in rows {
                let (id, title, file_path) = row?;
                target_map.insert(title.to_lowercase(), id.clone());
                let stem = Path::new(&file_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&title)
                    .to_lowercase();
                target_map.entry(stem).or_insert(id);
            }
        }

        // Include aliases
        {
            let mut stmt = tx.prepare("SELECT note_id, alias FROM aliases")?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for row in rows {
                let (note_id, alias) = row?;
                target_map.entry(alias.to_lowercase()).or_insert(note_id);
            }
        }

        let links: Vec<(i64, String)> = {
            let mut stmt = tx.prepare("SELECT id, target_text FROM links")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        for (link_id, target_text) in links {
            let base = target_text
                .split('|')
                .next()
                .unwrap_or(&target_text)
                .split('#')
                .next()
                .unwrap_or(&target_text)
                .trim()
                .to_lowercase();
            let target_id = target_map.get(&base).cloned();
            tx.execute(
                "UPDATE links SET target_note_id = ?1 WHERE id = ?2",
                params![target_id, link_id],
            )?;
        }

        Ok(())
    }

    /// Return all incoming WikiLinks (backlinks) pointing to `rel_path`.
    pub fn backlinks_for(
        conn: &Connection,
        rel_path: &str,
    ) -> Result<Vec<BacklinkRecord>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT src.title, src.file_path, l.target_text
             FROM links l
             JOIN notes tgt ON tgt.id = l.target_note_id
             JOIN notes src ON src.id = l.source_note_id
             WHERE tgt.file_path = ?1
             ORDER BY src.title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![rel_path], |row| {
            Ok(BacklinkRecord {
                source_title: row.get(0)?,
                source_path: PathBuf::from(row.get::<_, String>(1)?),
                target_text: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all outgoing WikiLinks from `rel_path`.
    pub fn outgoing_for(
        conn: &Connection,
        rel_path: &str,
    ) -> Result<Vec<OutgoingLinkRecord>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT l.target_text, tgt.file_path, l.heading
             FROM links l
             JOIN notes src ON src.id = l.source_note_id
             LEFT JOIN notes tgt ON tgt.id = l.target_note_id
             WHERE src.file_path = ?1
             ORDER BY l.id",
        )?;
        let rows = stmt.query_map(params![rel_path], |row| {
            let target_path: Option<String> = row.get(1)?;
            Ok(OutgoingLinkRecord {
                target_text: row.get(0)?,
                target_path: target_path.as_ref().map(PathBuf::from),
                heading: row.get(2)?,
                resolved: target_path.is_some(),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all resolved note-to-note edges for graph visualization.
    pub fn all_resolved_edges(conn: &Connection) -> Result<Vec<GraphEdge>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT src.title, src.file_path, tgt.title, tgt.file_path
             FROM links l
             JOIN notes src ON src.id = l.source_note_id
             JOIN notes tgt ON tgt.id = l.target_note_id
             ORDER BY src.title COLLATE NOCASE, tgt.title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(GraphEdge {
                source_title: row.get(0)?,
                source_path: PathBuf::from(row.get::<_, String>(1)?),
                target_title: row.get(2)?,
                target_path: PathBuf::from(row.get::<_, String>(3)?),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
