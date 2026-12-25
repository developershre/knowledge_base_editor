use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mindvault_core::{
    BlockKind, DocumentKind, InlineSpan, VaultManager, VaultNode, parse_document_blocks,
};
use rusqlite::{Connection, Transaction, params};
use uuid::Uuid;

use crate::migrations::run_migrations;
use crate::repositories::{LinkRepository, NoteRepository, SettingsRepository, TagRepository};
use crate::{
    BacklinkRecord, GraphEdge, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit,
    StorageError, TagCount, VaultStats,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultEntry {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
}

/// Local SQLite database handle stored in `<vault>/.mindvault/database.sqlite` or app config dir.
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
        Self::open_at(&meta_dir.join("database.sqlite"))
    }

    /// Open (or create) a SQLite database at an explicit file path (e.g. global app settings DB).
    pub fn open_at(db_path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = db_path.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        Self::configure_and_migrate(conn)
    }

    /// Open an in-memory SQLite database (useful for tests).
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        Self::configure_and_migrate(conn)
    }

    fn configure_and_migrate(conn: Connection) -> Result<Self, StorageError> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA temp_store = MEMORY;
             PRAGMA cache_size = -16000;
             PRAGMA busy_timeout = 5000;",
        )?;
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

        let mut seen_paths = HashSet::with_capacity(docs.len());
        let mut indexed_count = 0usize;
        let mut any_changed = false;

        for (name, rel_path, kind) in &docs {
            let rel_str = normalize_rel_path(rel_path);
            seen_paths.insert(rel_str.clone());

            // Never run heavy PDF text extraction or read binary media bytes during bulk vault indexing.
            let content = if kind.is_binary() {
                name.clone()
            } else {
                let full_path = vault_root.join(rel_path);
                let Ok(bytes) = std::fs::read(&full_path) else {
                    continue;
                };
                if bytes.len() > 2 * 1024 * 1024 {
                    continue;
                }
                String::from_utf8_lossy(&bytes).into_owned()
            };

            if index_document_in_tx(&tx, name, &rel_str, *kind, &content)? {
                any_changed = true;
            }
            indexed_count += 1;
        }

        let existing_paths: Vec<String> = {
            let mut stmt = tx.prepare_cached("SELECT file_path FROM notes")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        for old_path in existing_paths {
            if !seen_paths.contains(&old_path) {
                NoteRepository::delete_by_path_in_tx(&tx, &old_path)?;
                any_changed = true;
            }
        }

        if any_changed {
            LinkRepository::resolve_all_in_tx(&tx)?;
        }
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
        index_document_in_tx(&tx, &title, &rel_str, kind, content)?;
        LinkRepository::resolve_all_in_tx(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Remove a single document from SQLite without scanning the vault.
    pub fn delete_document(&self, rel_path: &Path) -> Result<(), StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let mut conn = self.conn.lock().expect("SQLite mutex poisoned");
        let tx = conn.transaction()?;
        NoteRepository::delete_by_path_in_tx(&tx, &rel_str)?;
        LinkRepository::resolve_all_in_tx(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Remove all documents under a folder prefix from SQLite without scanning the vault.
    pub fn delete_folder_prefix(&self, folder_rel: &Path) -> Result<(), StorageError> {
        let prefix = format!("{}/%", normalize_rel_path(folder_rel).trim_end_matches('/'));
        let mut conn = self.conn.lock().expect("SQLite mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM notes WHERE file_path LIKE ?1", params![prefix])?;
        LinkRepository::resolve_all_in_tx(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// List all indexed documents.
    pub fn list_notes(&self) -> Result<Vec<NoteSummary>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        NoteRepository::list_all(&conn)
    }

    /// Full-text search across indexed titles, paths, and document bodies using SQLite FTS5.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        NoteRepository::search_fts(&conn, query, limit)
    }

    /// Return all incoming WikiLinks (backlinks) pointing to the given document path.
    pub fn backlinks_for(&self, rel_path: &Path) -> Result<Vec<BacklinkRecord>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        LinkRepository::backlinks_for(&conn, &normalize_rel_path(rel_path))
    }

    /// Return all outgoing WikiLinks from the given document path.
    pub fn outgoing_links_for(
        &self,
        rel_path: &Path,
    ) -> Result<Vec<OutgoingLinkRecord>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        LinkRepository::outgoing_for(&conn, &normalize_rel_path(rel_path))
    }

    /// Return all resolved note-to-note edges for graph visualization.
    pub fn all_resolved_edges(&self) -> Result<Vec<GraphEdge>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        LinkRepository::all_resolved_edges(&conn)
    }

    /// Return all tags associated with the given document path.
    pub fn tags_for(&self, rel_path: &Path) -> Result<Vec<String>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        TagRepository::tags_for(&conn, &normalize_rel_path(rel_path))
    }

    /// Return all indexed tags across the vault with note counts.
    pub fn all_tags(&self) -> Result<Vec<TagCount>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        TagRepository::all_tags(&conn)
    }

    /// Return all notes carrying a specific tag.
    pub fn notes_with_tag(&self, tag: &str) -> Result<Vec<NoteSummary>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        TagRepository::notes_with_tag(&conn, tag)
    }

    /// Record that a note was opened in `recent_notes`.
    pub fn record_recent_note(&self, rel_path: &Path) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        NoteRepository::record_recent(&conn, &normalize_rel_path(rel_path))
    }

    /// Fetch recently opened notes.
    pub fn recent_notes(&self, limit: usize) -> Result<Vec<RecentNoteRecord>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        NoteRepository::recent_notes(&conn, limit)
    }

    /// Remove a note from `recent_notes` by relative path.
    pub fn remove_recent_note(&self, rel_path: &Path) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let norm = normalize_rel_path(rel_path);
        conn.execute(
            "DELETE FROM recent_notes
             WHERE note_id IN (SELECT id FROM notes WHERE file_path = ?1)",
            params![norm],
        )?;
        Ok(())
    }

    /// Read a persisted setting from SQLite.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        SettingsRepository::get(&conn, key)
    }

    /// Persist a setting in SQLite.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        SettingsRepository::set(&conn, key, value)
    }

    /// Record an opened vault in the `vaults` table.
    pub fn record_vault_open(&self, name: &str, root_path: &Path) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let path_str = root_path.to_string_lossy().replace('\\', "/");
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO vaults (id, name, root_path, last_opened_at)
             VALUES (?1, ?2, ?3, datetime('now'))
             ON CONFLICT(root_path) DO UPDATE SET
               name = excluded.name,
               last_opened_at = datetime('now')",
            params![id, name, path_str],
        )?;
        Ok(())
    }

    /// List all known vaults ordered by most recently opened.
    pub fn list_vaults(&self) -> Result<Vec<VaultEntry>, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let mut stmt =
            conn.prepare("SELECT id, name, root_path FROM vaults ORDER BY last_opened_at DESC")?;
        let rows = stmt.query_map([], |row| {
            let path_str: String = row.get(2)?;
            Ok(VaultEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                root_path: PathBuf::from(path_str),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Remove a folder from the known `vaults` list without deleting files on disk.
    pub fn remove_vault(&self, root_path: &Path) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let path_str = root_path.to_string_lossy().replace('\\', "/");
        conn.execute("DELETE FROM vaults WHERE root_path = ?1", params![path_str])?;
        Ok(())
    }

    /// Optimize SQLite query planner statistics and compact the database file.
    pub fn optimize(&self) -> Result<(), StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        conn.execute_batch("PRAGMA optimize; VACUUM;")?;
        Ok(())
    }

    /// Return aggregate SQLite index statistics.
    pub fn stats(&self) -> Result<VaultStats, StorageError> {
        let conn = self.conn.lock().expect("SQLite mutex poisoned");
        let notes_count: i64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?;
        let links_count: i64 = conn.query_row("SELECT COUNT(*) FROM links", [], |r| r.get(0))?;
        let tags_count: i64 = conn.query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))?;
        Ok(VaultStats {
            notes_count: notes_count as usize,
            links_count: links_count as usize,
            tags_count: tags_count as usize,
        })
    }
}

fn index_document_in_tx(
    tx: &Transaction<'_>,
    title: &str,
    rel_path: &str,
    kind: DocumentKind,
    content: &str,
) -> Result<bool, StorageError> {
    let hash = compute_hash(content);
    if NoteRepository::is_hash_unchanged_in_tx(tx, rel_path, &hash)? {
        return Ok(false);
    }

    let note_id = NoteRepository::upsert_in_tx(tx, title, rel_path, kind, &hash, content)?;

    let blocks = parse_document_blocks(kind, content);
    let mut extracted_tags: Vec<String> = Vec::new();
    let mut extracted_aliases: Vec<String> = Vec::new();
    let mut extracted_links: Vec<(String, Option<String>)> = Vec::new();

    for block in &blocks {
        match &block.kind {
            BlockKind::Frontmatter { entries } | BlockKind::YamlSection { entries } => {
                for entry in entries {
                    if entry.key.eq_ignore_ascii_case("tags") {
                        collect_yaml_list_or_csv(entry, true, &mut extracted_tags);
                    } else if entry.key.eq_ignore_ascii_case("aliases")
                        || entry.key.eq_ignore_ascii_case("alias")
                    {
                        collect_yaml_list_or_csv(entry, false, &mut extracted_aliases);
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

    TagRepository::replace_for_note_in_tx(tx, &note_id, extracted_tags)?;
    NoteRepository::replace_aliases_in_tx(tx, &note_id, &extracted_aliases)?;
    LinkRepository::replace_outgoing_in_tx(tx, &note_id, &extracted_links)?;

    Ok(true)
}

fn collect_yaml_list_or_csv(
    entry: &mindvault_core::YamlEntry,
    strip_hash: bool,
    out: &mut Vec<String>,
) {
    for item in &entry.items {
        let val = if strip_hash {
            item.trim().trim_start_matches('#')
        } else {
            item.trim()
        };
        if !val.is_empty() {
            out.push(val.to_string());
        }
    }
    if !entry.value.is_empty() {
        let raw = entry.value.trim().trim_matches(&['[', ']'][..]);
        for part in raw.split(',') {
            let val = if strip_hash {
                part.trim().trim_start_matches('#')
            } else {
                part.trim()
            };
            if !val.is_empty() {
                out.push(val.to_string());
            }
        }
    }
}

fn collect_wikilinks_from_spans(spans: &[InlineSpan], out: &mut Vec<(String, Option<String>)>) {
    for span in spans {
        let raw = match span {
            InlineSpan::WikiLink(r) | InlineSpan::Embed(r) => r,
            _ => continue,
        };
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

fn collect_inline_tags(spans: &[InlineSpan], out: &mut Vec<String>) {
    for span in spans {
        if let InlineSpan::Tag(tag) = span {
            if !tag.is_empty() {
                out.push(tag.clone());
            }
        } else if let InlineSpan::Text(t) = span {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn rebuild_indexes_notes_aliases_links_tags_and_graph_edges() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();

        fs::write(
            dir.path().join("Rust.md"),
            "---\ntags:\n  - programming\n  - rust\n---\n\n# Rust\n\nMemory safety with [[Borrow Checker]].\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("Ownership.md"),
            "---\naliases: [Borrow Checker]\n---\n\n# Ownership\n\nCore concept in [[Rust]] and #systems.\n",
        )
        .unwrap();

        let db = VaultDatabase::open(dir.path()).unwrap();
        let count = db.rebuild_index(dir.path()).unwrap();
        assert_eq!(count, 2);

        // Search via FTS5
        let hits = db.search("Memory", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust");

        // Backlinks resolved via alias [[Borrow Checker]] -> Ownership.md
        let backlinks = db.backlinks_for(Path::new("Ownership.md")).unwrap();
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_title, "Rust");

        // Graph edges
        let edges = db.all_resolved_edges().unwrap();
        assert_eq!(edges.len(), 2);

        // Tag filtering
        let rust_tagged = db.notes_with_tag("rust").unwrap();
        assert_eq!(rust_tagged.len(), 1);
        assert_eq!(rust_tagged[0].title, "Rust");

        // Stats
        let stats = db.stats().unwrap();
        assert_eq!(stats.notes_count, 2);
        assert_eq!(stats.links_count, 2);
        assert_eq!(stats.tags_count, 3);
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
