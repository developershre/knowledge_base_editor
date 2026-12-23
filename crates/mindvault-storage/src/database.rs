use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mindvault_core::{
    BlockKind, DocumentKind, InlineSpan, VaultManager, VaultNode, parse_document_blocks,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::migrations::run_migrations;
use crate::{BacklinkRecord, OutgoingLinkRecord, RecentNoteRecord, SearchHit, StorageError, TagCount};

/// Local SQLite database handle stored in `<vault>/.mindvault/database.sqlite`.
#[derive(Clone)]
pub struct VaultDatabase {
    conn: Arc<Mutex<Connection>>,
}

impl VaultDatabase {
    /// Open (or create) `<vault_root>/.mindvault/database.sqlite`, enable foreign keys, and run migrations.
    pub fn open(vault_root: &Path) -> Result<Self, StorageError> {
        let meta_dir = vault_root.join(".mindvault");
        if !meta_dir.exists() {
            std::fs::create_dir_all(&meta_dir)?;
        }
        let db_path = meta_dir.join("database.sqlite");
        let conn = Connection::open(db_path)?;
        Self::configure_and_migrate(conn)
    }

    /// Open an in-memory SQLite database (useful for tests).
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        Self::configure_and_migrate(conn)
    }

    fn configure_and_migrate(conn: Connection) -> Result<Self, StorageError> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        run_migrations(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Rebuild the entire SQLite index from the vault's files on disk without modifying any user documents.
    pub fn rebuild_index(&self, vault_root: &Path) -> Result<usize, StorageError> {
        let tree = VaultManager::scan_tree(vault_root)?;
        let mut docs = Vec::new();
        collect_docs(&tree, &mut docs);

        let mut conn = self.conn.lock().expect("SQLite mutex poisoned");
        let tx = conn.transaction()?;

        let mut seen_paths = HashSet::new();
        let mut indexed_count = 0usize;

        for (name, rel_path, kind) in &docs {
            let rel_str = normalize_rel_path(rel_path);
            seen_paths.insert(rel_str.clone());

            let content = match VaultManager::read_document(vault_root, rel_path) {
                Ok(doc) => doc.text,
                Err(_) => continue,
            };

            upsert_document_in_tx(&tx, name, &rel_str, *kind, &content)?;
            indexed_count += 1;
        }

        // Remove deleted documents from index
        let existing_paths: Vec<String> = {
            let mut stmt = tx.prepare("SELECT file_path FROM notes")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        for old_path in existing_paths {
            if !seen_paths.contains(&old_path)
                && let Some(note_id) = tx
                    .query_row(
                        "SELECT id FROM notes WHERE file_path = ?1",
                        params![old_path],
                        |r| r.get::<_, String>(0),
                    )
                    .optional()?
            {
                tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
                tx.execute("DELETE FROM notes WHERE id = ?1", params![note_id])?;
            }
        }

        resolve_all_links_in_tx(&tx)?;
        tx.commit()?;
        Ok(indexed_count)
    }

    /// Incrementally index or update a single document after creation or save.
    pub fn index_document(
        &self,
        rel_path: &Path,
        kind: DocumentKind,
        content: &str,
    ) -> Result<(), StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let title = display_title(rel_path, kind);

        let mut conn = self.conn.lock().expect("SQLite mutex poisoned");
        let tx = conn.transaction()?;
        upsert_document_in_tx(&tx, &title, &rel_str, kind, content)?;
        resolve_all_links_in_tx(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Full-text search across indexed titles, paths, and document bodies using SQLite FTS5.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>, StorageError> {
        let trimmed = query.trim();
        let conn = self.conn.lock().expect("SQLite mutex poisoned");

        if trimmed.is_empty() {
            let mut stmt = conn.prepare(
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
        let mut stmt = conn.prepare(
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

        Ok(rows.collect::<Result<Vec<_>, _>>()? )
    }

    /// Return all incoming WikiLinks (backlinks) pointing to the given document path.
    pub fn backlinks_for(&self, rel_path: &Path) -> Result<Vec<BacklinkRecord>, StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT src.title, src.file_path, l.target_text
             FROM links l
             JOIN notes tgt ON tgt.id = l.target_note_id
             JOIN notes src ON src.id = l.source_note_id
             WHERE tgt.file_path = ?1
             ORDER BY src.title COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![rel_str], |row| {
            Ok(BacklinkRecord {
                source_title: row.get(0)?,
                source_path: PathBuf::from(row.get::<_, String>(1)?),
                target_text: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all outgoing WikiLinks from the given document path.
    pub fn outgoing_links_for(
        &self,
        rel_path: &Path,
    ) -> Result<Vec<OutgoingLinkRecord>, StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT l.target_text, tgt.file_path, l.heading
             FROM links l
             JOIN notes src ON src.id = l.source_note_id
             LEFT JOIN notes tgt ON tgt.id = l.target_note_id
             WHERE src.file_path = ?1
             ORDER BY l.id",
        )?;
        let rows = stmt.query_map(params![rel_str], |row| {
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

    /// Return all tags associated with the given document path.
    pub fn tags_for(&self, rel_path: &Path) -> Result<Vec<String>, StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT t.name
             FROM tags t
             JOIN note_tags nt ON nt.tag_id = t.id
             JOIN notes n ON n.id = nt.note_id
             WHERE n.file_path = ?1
             ORDER BY t.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![rel_str], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Return all indexed tags across the vault with note counts.
    pub fn all_tags(&self) -> Result<Vec<TagCount>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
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

    /// Record that a note was opened in `recent_notes`.
    pub fn record_recent_note(&self, rel_path: &Path) -> Result<(), StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        if let Some(note_id) = conn
            .query_row(
                "SELECT id FROM notes WHERE file_path = ?1",
                params![rel_str],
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
    pub fn recent_notes(&self, limit: usize) -> Result<Vec<RecentNoteRecord>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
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

    /// Read a persisted setting from SQLite.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let val = conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(val)
    }

    /// Persist a setting in SQLite.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

fn upsert_document_in_tx(
    tx: &Transaction<'_>,
    title: &str,
    rel_path: &str,
    kind: DocumentKind,
    content: &str,
) -> Result<(), StorageError> {
    let hash = compute_hash(content);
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
                params![title, kind.badge_label(), hash, id],
            )?;
            id
        }
        None => {
            let id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO notes (id, title, file_path, doc_kind, content_hash, created_at, updated_at, indexed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, datetime('now'), datetime('now'), datetime('now'))",
                params![id, title, rel_path, kind.badge_label(), hash],
            )?;
            id
        }
    };

    // Update FTS5 row
    tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
    tx.execute(
        "INSERT INTO notes_fts (note_id, title, file_path, body) VALUES (?1, ?2, ?3, ?4)",
        params![note_id, title, rel_path, content],
    )?;

    // Extract tags & WikiLinks from parsed blocks
    let blocks = parse_document_blocks(kind, content);
    let mut extracted_tags: Vec<String> = Vec::new();
    let mut extracted_links: Vec<(String, Option<String>)> = Vec::new();

    for block in &blocks {
        match &block.kind {
            BlockKind::Frontmatter { entries } | BlockKind::YamlSection { entries } => {
                for entry in entries {
                    if entry.key.eq_ignore_ascii_case("tags") {
                        for item in &entry.items {
                            let clean = item.trim().trim_start_matches('#').to_string();
                            if !clean.is_empty() {
                                extracted_tags.push(clean);
                            }
                        }
                        if !entry.value.is_empty() {
                            for part in entry.value.split(',') {
                                let clean = part.trim().trim_start_matches('#').to_string();
                                if !clean.is_empty() {
                                    extracted_tags.push(clean);
                                }
                            }
                        }
                    }
                }
            }
            BlockKind::Paragraph { spans } => {
                collect_wikilinks_from_spans(spans, &mut extracted_links);
                collect_inline_tags(spans, &mut extracted_tags);
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_wikilinks_from_spans(&item.spans, &mut extracted_links);
                    collect_inline_tags(&item.spans, &mut extracted_tags);
                }
            }
            _ => {}
        }
    }

    // Refresh note_tags
    tx.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
    let unique_tags: HashSet<String> = extracted_tags.into_iter().collect();
    for tag in unique_tags {
        tx.execute(
            "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
            params![tag],
        )?;
        let tag_id: i64 = tx.query_row(
            "SELECT id FROM tags WHERE name = ?1",
            params![tag],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
            params![note_id, tag_id],
        )?;
    }

    // Refresh outgoing links
    tx.execute(
        "DELETE FROM links WHERE source_note_id = ?1",
        params![note_id],
    )?;
    for (target_text, heading) in extracted_links {
        tx.execute(
            "INSERT INTO links (source_note_id, target_note_id, target_text, link_type, heading)
             VALUES (?1, NULL, ?2, 'wikilink', ?3)",
            params![note_id, target_text, heading],
        )?;
    }

    Ok(())
}

fn resolve_all_links_in_tx(tx: &Transaction<'_>) -> Result<(), StorageError> {
    let mut title_map: HashMap<String, String> = HashMap::new();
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
            title_map.insert(title.to_lowercase(), id.clone());
            let stem = Path::new(&file_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&title)
                .to_lowercase();
            title_map.entry(stem).or_insert(id);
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
        let target_id = title_map.get(&base).cloned();
        tx.execute(
            "UPDATE links SET target_note_id = ?1 WHERE id = ?2",
            params![target_id, link_id],
        )?;
    }

    Ok(())
}

fn collect_wikilinks_from_spans(spans: &[InlineSpan], out: &mut Vec<(String, Option<String>)>) {
    for span in spans {
        if let InlineSpan::WikiLink(raw) = span {
            let target_part = raw.split('|').next().unwrap_or(raw).trim();
            let (note_part, heading) = match target_part.split_once('#') {
                Some((n, h)) => (n.trim().to_string(), Some(h.trim().to_string())),
                None => (target_part.to_string(), None),
            };
            if !note_part.is_empty() {
                out.push((raw.clone(), heading));
            }
        }
    }
}

fn collect_inline_tags(spans: &[InlineSpan], out: &mut Vec<String>) {
    for span in spans {
        if let InlineSpan::Text(t) = span {
            for word in t.split_whitespace() {
                if let Some(rest) = word.strip_prefix('#') {
                    let tag: String = rest
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                        .collect();
                    if !tag.is_empty() {
                        out.push(tag);
                    }
                }
            }
        }
    }
}

fn collect_docs(nodes: &[VaultNode], out: &mut Vec<(String, PathBuf, DocumentKind)>) {
    for node in nodes {
        match node {
            VaultNode::Folder { children, .. } => collect_docs(children, out),
            VaultNode::Note {
                name,
                relative_path,
                kind,
            } => out.push((name.clone(), relative_path.clone(), *kind)),
        }
    }
}

fn normalize_rel_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn display_title(rel_path: &Path, kind: DocumentKind) -> String {
    if kind == DocumentKind::Markdown {
        rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string()
    } else {
        rel_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string()
    }
}

fn compute_hash(content: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn rebuild_indexes_notes_links_tags_and_fts_search() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();

        fs::write(
            dir.path().join("Rust.md"),
            "---\ntags:\n  - programming\n  - rust\n---\n\n# Rust\n\nMemory safety with [[Ownership]].\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("Ownership.md"),
            "# Ownership\n\nCore concept in [[Rust]] and #systems.\n",
        )
        .unwrap();

        let db = VaultDatabase::open(dir.path()).unwrap();
        let count = db.rebuild_index(dir.path()).unwrap();
        assert_eq!(count, 2);

        // Search via FTS5
        let hits = db.search("Memory", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust");

        // Backlinks
        let backlinks = db.backlinks_for(Path::new("Ownership.md")).unwrap();
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_title, "Rust");

        // Outgoing links
        let outgoing = db.outgoing_links_for(Path::new("Rust.md")).unwrap();
        assert_eq!(outgoing.len(), 1);
        assert!(outgoing[0].resolved);

        // Tags
        let tags = db.all_tags().unwrap();
        assert_eq!(tags.len(), 3);
    }

    #[test]
    fn settings_and_recent_notes_persist() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();
        fs::write(dir.path().join("Note.md"), "# Note\n").unwrap();

        let db = VaultDatabase::open(dir.path()).unwrap();
        db.rebuild_index(dir.path()).unwrap();

        db.set_setting("theme", "dark").unwrap();
        assert_eq!(db.get_setting("theme").unwrap().as_deref(), Some("dark"));

        db.record_recent_note(Path::new("Note.md")).unwrap();
        let recent = db.recent_notes(5).unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].title, "Note");
    }
}
