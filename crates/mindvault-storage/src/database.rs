use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use mindvault_core::{
    parse_document_blocks, BlockKind, DocumentKind, InlineSpan, VaultManager, VaultNode,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::StorageError;
use crate::models::{
    BacklinkRecord, GraphEdge, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit,
    TagCount, VaultStats,
};

const ORYNTIA_DIR: &str = ".oryntia";
const INDEX_FILE: &str = "index.json";
const INDEX_BIN_FILE: &str = "index.bin";
const SETTINGS_FILE: &str = "settings.json";
const APP_CONFIG_FILE: &str = "app.json";
const APPEARANCE_FILE: &str = "appearance.json";
const CORE_PLUGINS_FILE: &str = "core-plugins.json";
const WORKSPACE_FILE: &str = "workspace.json";

/// Per-vault editor & behavior configuration stored in `.oryntia/app.json` (Obsidian-compatible).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VaultAppConfig {
    pub default_view_mode: String,
    pub editor_font_size: u32,
    pub editor_line_width: u32,
    pub show_inline_hint: bool,
    pub search_limit: usize,
}

impl Default for VaultAppConfig {
    fn default() -> Self {
        Self {
            default_view_mode: "Hybrid".to_string(),
            editor_font_size: 16,
            editor_line_width: 760,
            show_inline_hint: true,
            search_limit: 50,
        }
    }
}

/// Per-vault appearance configuration stored in `.oryntia/appearance.json` (Obsidian-compatible).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VaultAppearanceConfig {
    pub theme: String,
    pub show_ribbon: bool,
}

impl Default for VaultAppearanceConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            show_ribbon: false,
        }
    }
}

/// Per-vault layout, open tabs, active note, and bookmarks stored in `.oryntia/workspace.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VaultWorkspaceData {
    pub left_open: bool,
    pub left_width: f64,
    pub right_open: bool,
    pub right_width: f64,
    pub open_tabs: Vec<String>,
    pub active_tab_index: usize,
    pub active_file: Option<String>,
    pub last_open_files: Vec<String>,
    pub bookmarks: Vec<String>,
}

impl Default for VaultWorkspaceData {
    fn default() -> Self {
        Self {
            left_open: false,
            left_width: 260.0,
            right_open: false,
            right_width: 300.0,
            open_tabs: Vec::new(),
            active_tab_index: 0,
            active_file: None,
            last_open_files: Vec::new(),
            bookmarks: Vec::new(),
        }
    }
}

fn default_core_plugins() -> BTreeMap<String, bool> {
    [
        ("file-explorer", true),
        ("global-search", true),
        ("switcher", true),
        ("graph", true),
        ("backlink", true),
        ("canvas", true),
        ("outgoing-link", true),
        ("tag-pane", true),
        ("properties", true),
        ("command-palette", true),
        ("bookmarks", true),
        ("outline", true),
        ("word-count", true),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

/// Registered vault entry persisted in `.oryntia` / app JSON settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultEntry {
    pub name: String,
    pub root_path: PathBuf,
    pub last_opened: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IndexedNote {
    id: String,
    title: String,
    file_path: String,
    doc_kind: String,
    content_hash: String,
    #[serde(default)]
    searchable_text: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    outgoing_links: Vec<(String, Option<String>)>,
    #[serde(default)]
    updated_date: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct VaultIndexData {
    #[serde(default)]
    tree: Vec<VaultNode>,
    #[serde(default)]
    notes: BTreeMap<String, IndexedNote>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct VaultSettingsData {
    #[serde(default)]
    settings: BTreeMap<String, String>,
    #[serde(default)]
    recent_notes: Vec<RecentNoteRecord>,
    #[serde(default)]
    vaults: Vec<VaultEntry>,
}

struct JsonStoreInner {
    meta_dir: Option<PathBuf>,
    index_path: Option<PathBuf>,
    settings_path: Option<PathBuf>,
    index: VaultIndexData,
    settings: VaultSettingsData,
    app_config: VaultAppConfig,
    appearance: VaultAppearanceConfig,
    core_plugins: BTreeMap<String, bool>,
    workspace: VaultWorkspaceData,
}

/// JSON-backed vault index & metadata store living inside `<vault>/.oryntia/`.
#[derive(Clone)]
pub struct VaultDatabase {
    inner: Arc<Mutex<JsonStoreInner>>,
}

impl VaultDatabase {
    /// Open (or create) `<vault_root>/.oryntia/` and load `index.json`, `app.json`, `appearance.json`, `core-plugins.json`, `workspace.json`, and `settings.json`.
    pub fn open(vault_root: &Path) -> Result<Self, StorageError> {
        let meta_dir = vault_root.join(ORYNTIA_DIR);
        fs::create_dir_all(&meta_dir)?;
        let index_bin_path = meta_dir.join(INDEX_BIN_FILE);
        let index_legacy_path = meta_dir.join(INDEX_FILE);
        let settings_path = meta_dir.join(SETTINGS_FILE);
        let app_path = meta_dir.join(APP_CONFIG_FILE);
        let appearance_path = meta_dir.join(APPEARANCE_FILE);
        let plugins_path = meta_dir.join(CORE_PLUGINS_FILE);
        let workspace_path = meta_dir.join(WORKSPACE_FILE);

        let index: VaultIndexData = if index_bin_path.is_file() {
            load_compressed_json_or_default(&index_bin_path)?
        } else {
            load_json_or_default(&index_legacy_path)?
        };
        let settings = load_json_or_default(&settings_path)?;
        let app_config: VaultAppConfig = load_json_or_default(&app_path)?;
        let appearance: VaultAppearanceConfig = load_json_or_default(&appearance_path)?;
        let core_plugins: BTreeMap<String, bool> = if plugins_path.exists() {
            load_json_or_default(&plugins_path)?
        } else {
            default_core_plugins()
        };
        let workspace: VaultWorkspaceData = load_json_or_default(&workspace_path)?;

        if !index_bin_path.exists() {
            save_compressed_json(&index_bin_path, &index)?;
        }
        let index_path = index_bin_path;
        if !settings_path.exists() {
            save_json(&settings_path, &settings)?;
        }
        if !app_path.exists() {
            save_json(&app_path, &app_config)?;
        }
        if !appearance_path.exists() {
            save_json(&appearance_path, &appearance)?;
        }
        if !plugins_path.exists() {
            save_json(&plugins_path, &core_plugins)?;
        }
        if !workspace_path.exists() {
            save_json(&workspace_path, &workspace)?;
        }

        Ok(Self {
            inner: Arc::new(Mutex::new(JsonStoreInner {
                meta_dir: Some(meta_dir),
                index_path: Some(index_path),
                settings_path: Some(settings_path),
                index,
                settings,
                app_config,
                appearance,
                core_plugins,
                workspace,
            })),
        })
    }

    /// Open a standalone JSON settings file (used for app-wide preferences & known vaults).
    pub fn open_at(json_path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = json_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let settings = load_json_or_default(json_path)?;
        if !json_path.exists() {
            save_json(json_path, &settings)?;
        }
        Ok(Self {
            inner: Arc::new(Mutex::new(JsonStoreInner {
                meta_dir: None,
                index_path: None,
                settings_path: Some(json_path.to_path_buf()),
                index: VaultIndexData::default(),
                settings,
                app_config: VaultAppConfig::default(),
                appearance: VaultAppearanceConfig::default(),
                core_plugins: default_core_plugins(),
                workspace: VaultWorkspaceData::default(),
            })),
        })
    }

    /// Open an in-memory JSON store for isolated unit tests.
    pub fn open_in_memory() -> Result<Self, StorageError> {
        Ok(Self {
            inner: Arc::new(Mutex::new(JsonStoreInner {
                meta_dir: None,
                index_path: None,
                settings_path: None,
                index: VaultIndexData::default(),
                settings: VaultSettingsData::default(),
                app_config: VaultAppConfig::default(),
                appearance: VaultAppearanceConfig::default(),
                core_plugins: default_core_plugins(),
                workspace: VaultWorkspaceData::default(),
            })),
        })
    }

    pub fn app_config(&self) -> VaultAppConfig {
        self.inner
            .lock()
            .expect("JSON store mutex poisoned")
            .app_config
            .clone()
    }

    pub fn save_app_config(&self, cfg: VaultAppConfig) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard.app_config = cfg;
        if let Some(ref dir) = guard.meta_dir {
            save_json(&dir.join(APP_CONFIG_FILE), &guard.app_config)?;
        }
        Ok(())
    }

    pub fn appearance_config(&self) -> VaultAppearanceConfig {
        self.inner
            .lock()
            .expect("JSON store mutex poisoned")
            .appearance
            .clone()
    }

    pub fn save_appearance_config(&self, cfg: VaultAppearanceConfig) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard.appearance = cfg;
        if let Some(ref dir) = guard.meta_dir {
            save_json(&dir.join(APPEARANCE_FILE), &guard.appearance)?;
        }
        Ok(())
    }

    pub fn workspace_data(&self) -> VaultWorkspaceData {
        self.inner
            .lock()
            .expect("JSON store mutex poisoned")
            .workspace
            .clone()
    }

    pub fn save_workspace_data(&self, ws: VaultWorkspaceData) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard.workspace = ws;
        if let Some(ref dir) = guard.meta_dir {
            save_json(&dir.join(WORKSPACE_FILE), &guard.workspace)?;
        }
        Ok(())
    }

    pub fn core_plugins(&self) -> BTreeMap<String, bool> {
        self.inner
            .lock()
            .expect("JSON store mutex poisoned")
            .core_plugins
            .clone()
    }

    pub fn set_core_plugin(&self, id: &str, enabled: bool) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard.core_plugins.insert(id.to_string(), enabled);
        if let Some(ref dir) = guard.meta_dir {
            save_json(&dir.join(CORE_PLUGINS_FILE), &guard.core_plugins)?;
        }
        Ok(())
    }

    /// Return the cached vault folder/file tree loaded from `.oryntia/index.json`.
    pub fn cached_tree(&self) -> Vec<VaultNode> {
        self.inner
            .lock()
            .expect("JSON store mutex poisoned")
            .index
            .tree
            .clone()
    }

    /// Scan `vault_root`, update changed notes and cached tree in `.oryntia/index.json`.
    pub fn rebuild_index(&self, vault_root: &Path) -> Result<usize, StorageError> {
        let tree = VaultManager::scan_tree(vault_root)?;
        let mut docs: Vec<(String, PathBuf, DocumentKind)> = Vec::new();
        collect_docs(&tree, &mut docs);

        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        let mut seen = HashSet::with_capacity(docs.len());
        let mut any_changed = guard.index.tree != tree;
        guard.index.tree = tree;

        let mut indexed_count = 0usize;
        for (name, rel_path, kind) in &docs {
            let rel_str = normalize_rel_path(rel_path);
            seen.insert(rel_str.clone());

            let content = if kind.is_binary() {
                name.clone()
            } else {
                let full_path = vault_root.join(rel_path);
                let Ok(bytes) = fs::read(&full_path) else {
                    continue;
                };
                if bytes.len() > 2 * 1024 * 1024 {
                    continue;
                }
                String::from_utf8_lossy(&bytes).into_owned()
            };

            let title = display_title(rel_path, *kind);
            let hash = compute_content_hash(&content);
            let unchanged = guard
                .index
                .notes
                .get(&rel_str)
                .is_some_and(|n| n.content_hash == hash && n.title == title);

            if !unchanged {
                let note = build_indexed_note(
                    guard.index.notes.get(&rel_str).map(|n| n.id.clone()),
                    title,
                    rel_str.clone(),
                    *kind,
                    hash,
                    &content,
                );
                guard.index.notes.insert(rel_str, note);
                any_changed = true;
            }
            indexed_count += 1;
        }

        let before_len = guard.index.notes.len();
        guard.index.notes.retain(|k, _| seen.contains(k));
        if guard.index.notes.len() != before_len {
            any_changed = true;
        }

        if any_changed {
            persist_index(&guard)?;
        }
        Ok(indexed_count)
    }

    /// Index or update a single document in `.oryntia/index.json`.
    pub fn index_document(
        &self,
        rel_path: &Path,
        kind: DocumentKind,
        content: &str,
    ) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        let rel_str = normalize_rel_path(rel_path);
        let title = display_title(rel_path, kind);
        let hash = compute_content_hash(content);

        if guard
            .index
            .notes
            .get(&rel_str)
            .is_some_and(|n| n.content_hash == hash && n.title == title)
        {
            return Ok(());
        }

        let existing_id = guard.index.notes.get(&rel_str).map(|n| n.id.clone());
        let note = build_indexed_note(existing_id, title, rel_str.clone(), kind, hash, content);
        guard.index.notes.insert(rel_str, note);
        persist_index(&guard)
    }

    /// Remove a document from `.oryntia/index.json`.
    pub fn delete_document(&self, rel_path: &Path) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        let rel_str = normalize_rel_path(rel_path);
        let removed = guard.index.notes.remove(&rel_str).is_some();
        guard.settings.recent_notes.retain(|r| r.file_path != rel_path);
        if removed {
            persist_index(&guard)?;
        }
        persist_settings(&guard)
    }

    /// Remove all indexed documents under a deleted folder prefix.
    pub fn delete_folder_prefix(&self, folder_rel: &Path) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        let prefix = normalize_rel_path(folder_rel);
        let prefix_slash = format!("{prefix}/");
        let before = guard.index.notes.len();
        guard
            .index
            .notes
            .retain(|k, _| k != &prefix && !k.starts_with(&prefix_slash));
        if guard.index.notes.len() != before {
            persist_index(&guard)?;
        }
        Ok(())
    }

    pub fn list_notes(&self) -> Result<Vec<NoteSummary>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let mut list: Vec<NoteSummary> = guard
            .index
            .notes
            .values()
            .map(|n| NoteSummary {
                id: n.id.clone(),
                title: n.title.clone(),
                file_path: PathBuf::from(&n.file_path),
                doc_kind: n.doc_kind.clone(),
            })
            .collect();
        list.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        Ok(list)
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>, StorageError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let parsed = parse_search_query(trimmed);
        if parsed.is_empty() {
            return Ok(Vec::new());
        }
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let mut hits = Vec::new();

        for n in guard.index.notes.values() {
            if let Some(ref folder) = parsed.path_filter {
                let p_low = n.file_path.to_ascii_lowercase();
                if !p_low.contains(folder) {
                    continue;
                }
            }
            if !parsed.tag_filters.is_empty() {
                let has_all_tags = parsed.tag_filters.iter().all(|tf| {
                    n.tags
                        .iter()
                        .any(|t| t.to_ascii_lowercase() == *tf || t.to_ascii_lowercase().starts_with(&format!("{tf}/")))
                });
                if !has_all_tags {
                    continue;
                }
            }
            if let Some(ref after) = parsed.after_date {
                let day = n.updated_date.as_str();
                if day < after.as_str() {
                    continue;
                }
            }
            if let Some(ref before) = parsed.before_date {
                let day = n.updated_date.as_str();
                if !day.is_empty() && day > before.as_str() {
                    continue;
                }
            }

            let mut first_body_pos: Option<(usize, usize)> = None;
            let terms_match = parsed.terms.iter().all(|term| {
                let title_m = contains_ignore_case(&n.title, term);
                let tag_m = n.tags.iter().any(|t| contains_ignore_case(t, term));
                let alias_m = n.aliases.iter().any(|a| contains_ignore_case(a, term));
                let body_pos = find_ignore_case(&n.searchable_text, term);
                if first_body_pos.is_none() {
                    if let Some(p) = body_pos {
                        first_body_pos = Some((p, term.len()));
                    }
                }
                title_m || tag_m || alias_m || body_pos.is_some()
            });

            if terms_match {
                let snippet = if let Some((pos, len)) = first_body_pos {
                    extract_snippet(&n.searchable_text, pos, len)
                } else {
                    n.title.clone()
                };
                hits.push(SearchHit {
                    note_id: n.id.clone(),
                    title: n.title.clone(),
                    file_path: PathBuf::from(&n.file_path),
                    doc_kind: n.doc_kind.clone(),
                    snippet,
                });
                if hits.len() >= limit {
                    break;
                }
            }
        }
        Ok(hits)
    }

    pub fn backlinks_for(&self, rel_path: &Path) -> Result<Vec<BacklinkRecord>, StorageError> {
        let target_rel = normalize_rel_path(rel_path);
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let resolver = NoteResolver::from_notes(&guard.index.notes);

        let mut out = Vec::new();
        for note in guard.index.notes.values() {
            if note.file_path == target_rel {
                continue;
            }
            for (raw_target, _) in &note.outgoing_links {
                if resolver.resolve(raw_target).as_deref() == Some(target_rel.as_str()) {
                    out.push(BacklinkRecord {
                        source_title: note.title.clone(),
                        source_path: PathBuf::from(&note.file_path),
                        target_text: raw_target.clone(),
                    });
                }
            }
        }
        out.sort_by(|a, b| a.source_title.cmp(&b.source_title));
        Ok(out)
    }

    pub fn outgoing_links_for(
        &self,
        rel_path: &Path,
    ) -> Result<Vec<OutgoingLinkRecord>, StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let Some(note) = guard.index.notes.get(&rel_str) else {
            return Ok(Vec::new());
        };
        let resolver = NoteResolver::from_notes(&guard.index.notes);

        Ok(note
            .outgoing_links
            .iter()
            .map(|(raw_target, heading)| {
                let resolved_path = resolver.resolve(raw_target).map(PathBuf::from);
                OutgoingLinkRecord {
                    target_text: raw_target.clone(),
                    resolved: resolved_path.is_some(),
                    target_path: resolved_path,
                    heading: heading.clone(),
                }
            })
            .collect())
    }

    pub fn all_resolved_edges(&self) -> Result<Vec<GraphEdge>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let resolver = NoteResolver::from_notes(&guard.index.notes);
        let mut seen = HashSet::new();
        let mut edges = Vec::new();

        for source in guard.index.notes.values() {
            for (raw_target, _) in &source.outgoing_links {
                if let Some(target_rel) = resolver.resolve(raw_target) {
                    if target_rel == source.file_path {
                        continue;
                    }
                    if let Some(target) = guard.index.notes.get(&target_rel) {
                        let key = (source.file_path.clone(), target.file_path.clone());
                        if seen.insert(key) {
                            edges.push(GraphEdge {
                                source_title: source.title.clone(),
                                source_path: PathBuf::from(&source.file_path),
                                target_title: target.title.clone(),
                                target_path: PathBuf::from(&target.file_path),
                            });
                        }
                    }
                }
            }
        }
        Ok(edges)
    }

    pub fn tags_for(&self, rel_path: &Path) -> Result<Vec<String>, StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        Ok(guard
            .index
            .notes
            .get(&rel_str)
            .map(|n| n.tags.clone())
            .unwrap_or_default())
    }

    pub fn all_tags(&self) -> Result<Vec<TagCount>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for note in guard.index.notes.values() {
            for tag in &note.tags {
                *counts.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        let mut list: Vec<TagCount> = counts
            .into_iter()
            .map(|(name, count)| TagCount { name, count })
            .collect();
        list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
        Ok(list)
    }

    pub fn notes_with_tag(&self, tag: &str) -> Result<Vec<NoteSummary>, StorageError> {
        let tag_lower = tag.trim().trim_start_matches('#').to_ascii_lowercase();
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let mut out: Vec<NoteSummary> = guard
            .index
            .notes
            .values()
            .filter(|n| n.tags.iter().any(|t| t.to_ascii_lowercase() == tag_lower))
            .map(|n| NoteSummary {
                id: n.id.clone(),
                title: n.title.clone(),
                file_path: PathBuf::from(&n.file_path),
                doc_kind: n.doc_kind.clone(),
            })
            .collect();
        out.sort_by(|a, b| a.title.cmp(&b.title));
        Ok(out)
    }

    pub fn record_recent_note(&self, rel_path: &Path) -> Result<(), StorageError> {
        let rel_str = normalize_rel_path(rel_path);
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        let title = guard
            .index
            .notes
            .get(&rel_str)
            .map(|n| n.title.clone())
            .unwrap_or_else(|| {
                rel_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Untitled")
                    .to_string()
            });

        let now = unix_timestamp_string();
        let prev_count = guard
            .settings
            .recent_notes
            .iter()
            .find(|r| r.file_path == rel_path)
            .map(|r| r.open_count)
            .unwrap_or(0);

        guard
            .settings
            .recent_notes
            .retain(|r| r.file_path != rel_path);
        guard.settings.recent_notes.insert(
            0,
            RecentNoteRecord {
                title,
                file_path: rel_path.to_path_buf(),
                opened_at: now,
                open_count: prev_count + 1,
            },
        );
        guard.settings.recent_notes.truncate(20);
        persist_settings(&guard)
    }

    pub fn recent_notes(&self, limit: usize) -> Result<Vec<RecentNoteRecord>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        Ok(guard
            .settings
            .recent_notes
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    pub fn remove_recent_note(&self, rel_path: &Path) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard
            .settings
            .recent_notes
            .retain(|r| r.file_path != rel_path);
        persist_settings(&guard)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        Ok(guard.settings.settings.get(key).cloned())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard
            .settings
            .settings
            .insert(key.to_string(), value.to_string());
        persist_settings(&guard)
    }

    pub fn record_vault_open(&self, name: &str, root_path: &Path) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard
            .settings
            .vaults
            .retain(|v| v.root_path != root_path);
        guard.settings.vaults.insert(
            0,
            VaultEntry {
                name: name.to_string(),
                root_path: root_path.to_path_buf(),
                last_opened: unix_timestamp_string(),
            },
        );
        persist_settings(&guard)
    }

    pub fn list_vaults(&self) -> Result<Vec<VaultEntry>, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        Ok(guard
            .settings
            .vaults
            .iter()
            .filter(|v| v.root_path.exists())
            .cloned()
            .collect())
    }

    pub fn remove_vault(&self, root_path: &Path) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().expect("JSON store mutex poisoned");
        guard
            .settings
            .vaults
            .retain(|v| v.root_path != root_path);
        persist_settings(&guard)
    }

    pub fn optimize(&self) -> Result<(), StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        persist_index(&guard)?;
        persist_settings(&guard)
    }

    pub fn stats(&self) -> Result<VaultStats, StorageError> {
        let guard = self.inner.lock().expect("JSON store mutex poisoned");
        let notes_count = guard.index.notes.len();
        let links_count = guard
            .index
            .notes
            .values()
            .map(|n| n.outgoing_links.len())
            .sum();
        let mut uniq_tags = HashSet::new();
        for n in guard.index.notes.values() {
            for t in &n.tags {
                uniq_tags.insert(t.as_str());
            }
        }
        Ok(VaultStats {
            notes_count,
            links_count,
            tags_count: uniq_tags.len(),
        })
    }
}

struct NoteResolver {
    by_rel_lower: HashMap<String, String>,
    by_stem_lower: HashMap<String, String>,
    by_alias_lower: HashMap<String, String>,
}

impl NoteResolver {
    fn from_notes(notes: &BTreeMap<String, IndexedNote>) -> Self {
        let mut by_rel_lower = HashMap::with_capacity(notes.len());
        let mut by_stem_lower = HashMap::with_capacity(notes.len());
        let mut by_alias_lower = HashMap::new();

        for n in notes.values() {
            let rel_l = n.file_path.to_ascii_lowercase();
            by_rel_lower.insert(rel_l.clone(), n.file_path.clone());
            if let Some(stem) = Path::new(&n.file_path).file_stem().and_then(|s| s.to_str()) {
                by_stem_lower
                    .entry(stem.to_ascii_lowercase())
                    .or_insert_with(|| n.file_path.clone());
            }
            for alias in &n.aliases {
                by_alias_lower
                    .entry(alias.to_ascii_lowercase())
                    .or_insert_with(|| n.file_path.clone());
            }
        }

        Self {
            by_rel_lower,
            by_stem_lower,
            by_alias_lower,
        }
    }

    fn resolve(&self, raw_target: &str) -> Option<String> {
        let target_part = raw_target.split('|').next().unwrap_or(raw_target).trim();
        let note_part = target_part.split('#').next().unwrap_or(target_part).trim();
        if note_part.is_empty() {
            return None;
        }
        let lower = note_part.replace('\\', "/").to_ascii_lowercase();
        let md_suffix = format!("/{lower}.md");
        let raw_suffix = format!("/{lower}");
        self.by_rel_lower
            .get(&lower)
            .or_else(|| self.by_rel_lower.get(&format!("{lower}.md")))
            .or_else(|| self.by_stem_lower.get(&lower))
            .or_else(|| self.by_alias_lower.get(&lower))
            .or_else(|| {
                self.by_rel_lower
                    .iter()
                    .find(|(k, _)| k.ends_with(&md_suffix) || k.ends_with(&raw_suffix))
                    .map(|(_, v)| v)
            })
            .cloned()
    }
}

fn load_json_or_default<T: serde::de::DeserializeOwned + Default>(
    path: &Path,
) -> Result<T, StorageError> {
    if !path.exists() {
        return Ok(T::default());
    }
    let raw = fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(T::default());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

fn save_json<T: Serialize>(path: &Path, data: &T) -> Result<(), StorageError> {
    let json = serde_json::to_string_pretty(data)?;
    fs::write(path, json)?;
    Ok(())
}

fn load_compressed_json_or_default<T: for<'de> Deserialize<'de> + Default>(
    path: &Path,
) -> Result<T, StorageError> {
    if !path.exists() {
        return Ok(T::default());
    }
    let bytes = fs::read(path)?;
    if bytes.is_empty() {
        return Ok(T::default());
    }
    if let Some(json) = mindvault_core::decompress_text(&bytes) {
        if let Ok(parsed) = serde_json::from_str(&json) {
            return Ok(parsed);
        }
    }
    Ok(T::default())
}

fn save_compressed_json<T: Serialize>(path: &Path, data: &T) -> Result<(), StorageError> {
    let json = serde_json::to_string(data)?;
    let compressed = mindvault_core::compress_text(&json);
    fs::write(path, compressed)?;
    Ok(())
}

fn persist_index(guard: &JsonStoreInner) -> Result<(), StorageError> {
    if let Some(ref p) = guard.index_path {
        save_compressed_json(p, &guard.index)?;
    }
    Ok(())
}

fn persist_settings(guard: &JsonStoreInner) -> Result<(), StorageError> {
    if let Some(ref p) = guard.settings_path {
        save_json(p, &guard.settings)?;
    }
    Ok(())
}

fn build_indexed_note(
    existing_id: Option<String>,
    title: String,
    file_path: String,
    kind: DocumentKind,
    content_hash: String,
    content: &str,
) -> IndexedNote {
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

    let mut dedup_tags = Vec::new();
    let mut seen_tags = HashSet::new();
    for t in extracted_tags {
        let lower = t.to_ascii_lowercase();
        if seen_tags.insert(lower) {
            dedup_tags.push(t);
        }
    }

    let searchable_text: String = content
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(1_024)
        .collect();

    IndexedNote {
        id: existing_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
        title,
        file_path,
        doc_kind: kind.badge_label().to_string(),
        content_hash,
        searchable_text,
        tags: dedup_tags,
        aliases: extracted_aliases,
        outgoing_links: extracted_links,
        updated_date: today_ymd(),
    }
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
            VaultNode::Note {
                name,
                relative_path,
                kind,
            } => {
                out.push((name.clone(), relative_path.clone(), *kind));
            }
            VaultNode::Folder { children, .. } => collect_docs(children, out),
        }
    }
}

#[derive(Default)]
struct ParsedSearchQuery {
    terms: Vec<String>,
    tag_filters: Vec<String>,
    path_filter: Option<String>,
    after_date: Option<String>,
    before_date: Option<String>,
}

impl ParsedSearchQuery {
    fn is_empty(&self) -> bool {
        self.terms.is_empty()
            && self.tag_filters.is_empty()
            && self.path_filter.is_none()
            && self.after_date.is_none()
            && self.before_date.is_none()
    }
}

fn parse_search_query(raw: &str) -> ParsedSearchQuery {
    let mut parsed = ParsedSearchQuery::default();
    let mut tokens = Vec::new();
    let mut chars = raw.trim().chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        if c == '"' {
            chars.next();
            let mut phrase = String::new();
            for ch in chars.by_ref() {
                if ch == '"' {
                    break;
                }
                phrase.push(ch);
            }
            if !phrase.trim().is_empty() {
                tokens.push((true, phrase));
            }
        } else {
            let mut tok = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() {
                    break;
                }
                tok.push(ch);
                chars.next();
            }
            if !tok.is_empty() {
                tokens.push((false, tok));
            }
        }
    }

    for (quoted, tok) in tokens {
        if quoted {
            parsed.terms.push(tok.to_ascii_lowercase());
            continue;
        }
        let low = tok.to_ascii_lowercase();
        if let Some(tag) = low.strip_prefix("tag:") {
            let t = tag.trim_start_matches('#').trim();
            if !t.is_empty() {
                parsed.tag_filters.push(t.to_string());
            }
        } else if let Some(path) = low.strip_prefix("path:").or_else(|| low.strip_prefix("folder:")) {
            let p = path.trim().replace('\\', "/");
            if !p.is_empty() {
                parsed.path_filter = Some(p);
            }
        } else if let Some(d) = low.strip_prefix("after:") {
            if !d.trim().is_empty() {
                parsed.after_date = Some(d.trim().to_string());
            }
        } else if let Some(d) = low.strip_prefix("before:") {
            if !d.trim().is_empty() {
                parsed.before_date = Some(d.trim().to_string());
            }
        } else {
            parsed.terms.push(low);
        }
    }
    parsed
}

fn today_ymd() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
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

fn compute_content_hash(content: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in content.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

/// Zero-allocation ASCII case-insensitive substring search (safe for UTF-8 haystacks).
fn find_ignore_case(haystack: &str, needle_lower: &str) -> Option<usize> {
    if needle_lower.is_empty() {
        return Some(0);
    }
    if !needle_lower.is_ascii() {
        return haystack.to_ascii_lowercase().find(needle_lower);
    }
    let h = haystack.as_bytes();
    let n = needle_lower.as_bytes();
    if n.len() > h.len() {
        return None;
    }
    h.windows(n.len())
        .enumerate()
        .find(|&(i, w)| haystack.is_char_boundary(i) && w.eq_ignore_ascii_case(n))
        .map(|(i, _)| i)
}

fn contains_ignore_case(haystack: &str, needle_lower: &str) -> bool {
    find_ignore_case(haystack, needle_lower).is_some()
}

fn extract_snippet(text: &str, match_pos: usize, match_len: usize) -> String {
    let start = text[..match_pos]
        .char_indices()
        .rev()
        .nth(24)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let end = text[match_pos + match_len..]
        .char_indices()
        .nth(48)
        .map(|(i, _)| match_pos + match_len + i)
        .unwrap_or(text.len());
    text[start..end].replace('\n', " ").trim().to_string()
}

fn unix_timestamp_string() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rebuild_indexes_notes_aliases_links_tags_and_graph_edges() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();

        VaultManager::open_vault(root).expect("open vault");
        VaultManager::save_note(
            root,
            Path::new("Rust.md"),
            "---\ntags:\n  - systems\naliases: [RustLang]\n---\n# Rust\nSee [[Ownership|Memory Ownership]] and #programming.\n",
        )
        .expect("write Rust.md");
        VaultManager::save_note(
            root,
            Path::new("Ownership.md"),
            "# Ownership\nRelated: [[RustLang]] and [[MissingNote]].\n",
        )
        .expect("write Ownership.md");

        let db = VaultDatabase::open(root).expect("open json store");
        let count = db.rebuild_index(root).expect("rebuild");
        assert_eq!(count, 2);

        // Verify .oryntia JSON files exist and are valid JSON
        assert!(root.join(".oryntia").join("index.bin").is_file());
        assert!(root.join(".oryntia").join("settings.json").is_file());

        let backlinks = db.backlinks_for(Path::new("Ownership.md")).expect("backlinks");
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_title, "Rust");

        let alias_backlinks = db.backlinks_for(Path::new("Rust.md")).expect("alias backlinks");
        assert_eq!(alias_backlinks.len(), 1);
        assert_eq!(alias_backlinks[0].source_title, "Ownership");

        let outgoing = db.outgoing_links_for(Path::new("Ownership.md")).expect("outgoing");
        assert_eq!(outgoing.len(), 2);
        assert!(outgoing.iter().any(|l| l.resolved && l.target_text == "RustLang"));
        assert!(outgoing.iter().any(|l| !l.resolved && l.target_text == "MissingNote"));

        let edges = db.all_resolved_edges().expect("edges");
        assert_eq!(edges.len(), 2);

        let hits = db.search("Memory", 10).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust");

        let tags = db.all_tags().expect("tags");
        assert!(tags.iter().any(|t| t.name == "systems" && t.count == 1));
        assert!(tags.iter().any(|t| t.name == "programming" && t.count == 1));
    }

    #[test]
    fn settings_and_recent_notes_persist() {
        let db = VaultDatabase::open_in_memory().expect("in-memory store");
        db.set_setting("theme", "dark").expect("set setting");
        assert_eq!(db.get_setting("theme").expect("get").as_deref(), Some("dark"));

        db.record_recent_note(Path::new("Notes/Hello.md")).expect("recent 1");
        db.record_recent_note(Path::new("Notes/Hello.md")).expect("recent 2");
        let recents = db.recent_notes(5).expect("list recents");
        assert_eq!(recents.len(), 1);
        assert_eq!(recents[0].open_count, 2);
    }
}
