use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::{
    DocumentKind, VaultInfo, VaultManager, VaultNode, replace_block_raw,
};
use mindvault_storage::{
    BacklinkRecord, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit, TagCount,
    VaultDatabase, VaultStats,
};

pub const MIN_LEFT_SIDEBAR_WIDTH: f64 = 180.0;
pub const MAX_LEFT_SIDEBAR_WIDTH: f64 = 420.0;
pub const DEFAULT_LEFT_SIDEBAR_WIDTH: f64 = 256.0;
pub const DEFAULT_RIGHT_SIDEBAR_WIDTH: f64 = 264.0;

/// Events sent from the separate Settings window back to the main workspace window.
#[derive(Debug, Clone)]
pub enum SettingsEvent {
    DarkMode(bool),
    LeftSidebar(bool),
    RightSidebar(bool),
    EditorMode(EditorMode),
    RebuildIndex,
}

/// Active top-level page in MindVault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePage {
    #[default]
    Workspace,
    Graph,
}

/// Editor presentation mode for the central workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorMode {
    /// Block-level preview where clicking any block switches only that block to raw editing.
    #[default]
    Hybrid,
    /// Full raw document source editor.
    Source,
    /// Side-by-side Source and Preview.
    Split,
}

/// Left sidebar active panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeftPanel {
    #[default]
    Explorer,
    Search,
    Tags,
}

/// Right sidebar active panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightPanel {
    #[default]
    Backlinks,
    Outgoing,
    Properties,
    Outline,
}

/// Represents a single tab in the Obsidian-style tab bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabItem {
    NewTab,
    Document { title: String, rel_path: PathBuf },
}

impl TabItem {
    pub fn label(&self) -> &str {
        match self {
            Self::NewTab => "New tab",
            Self::Document { title, .. } => title,
        }
    }
}

/// Centralized UI, vault, and SQLite index state for the MindVault desktop app.
#[derive(Clone, Copy)]
pub struct WorkspaceState {
    pub dark_mode: Signal<bool>,
    pub left_sidebar_open: Signal<bool>,
    pub left_sidebar_width: Signal<f64>,
    pub resizing_left_sidebar: Signal<bool>,
    pub right_sidebar_open: Signal<bool>,
    pub right_sidebar_width: Signal<f64>,
    pub resizing_right_sidebar: Signal<bool>,
    pub left_panel: Signal<LeftPanel>,
    pub right_panel: Signal<RightPanel>,
    pub active_page: Signal<ActivePage>,
    pub editor_mode: Signal<EditorMode>,
    pub status_message: Signal<Option<String>>,
    pub about_open: Signal<bool>,
    pub settings_tx: Signal<Option<tokio::sync::mpsc::UnboundedSender<SettingsEvent>>>,

    // Vault & Document state
    pub app_db: Signal<Option<VaultDatabase>>,
    pub vault: Signal<Option<VaultInfo>>,
    pub db: Signal<Option<VaultDatabase>>,
    pub vault_stats: Signal<VaultStats>,
    pub vault_tree: Signal<Vec<VaultNode>>,
    pub active_note_path: Signal<Option<PathBuf>>,
    pub active_note_content: Signal<String>,
    pub active_doc_kind: Signal<DocumentKind>,
    pub active_doc_editable: Signal<bool>,
    pub is_dirty: Signal<bool>,
    pub search_query: Signal<String>,
    pub new_note_dialog_open: Signal<bool>,
    pub new_folder_dialog_open: Signal<bool>,

    // Indexed metadata for active document & vault
    pub backlinks: Signal<Vec<BacklinkRecord>>,
    pub outgoing_links: Signal<Vec<OutgoingLinkRecord>>,
    pub active_tags: Signal<Vec<String>>,
    pub all_tags: Signal<Vec<TagCount>>,
    pub selected_tag: Signal<Option<String>>,
    pub tag_notes: Signal<Vec<NoteSummary>>,
    pub recent_notes: Signal<Vec<RecentNoteRecord>>,

    // Tabs state
    pub open_tabs: Signal<Vec<TabItem>>,
    pub active_tab_index: Signal<usize>,

    // Block-level inline editing state
    pub editing_block_id: Signal<Option<usize>>,
    pub editing_block_range: Signal<(usize, usize)>,
    pub editing_block_draft: Signal<String>,
}

impl WorkspaceState {
    pub fn new() -> Self {
        let app_db = open_app_settings_db();
        let initial_dark = app_db
            .as_ref()
            .and_then(|d| d.get_setting("dark_mode").ok().flatten())
            .map(|v| v != "false")
            .unwrap_or(true);
        let initial_left_w = app_db
            .as_ref()
            .and_then(|d| d.get_setting("left_sidebar_width").ok().flatten())
            .and_then(|v| v.parse::<f64>().ok())
            .map(|w| w.clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH))
            .unwrap_or(DEFAULT_LEFT_SIDEBAR_WIDTH);
        let initial_right_w = app_db
            .as_ref()
            .and_then(|d| d.get_setting("right_sidebar_width").ok().flatten())
            .and_then(|v| v.parse::<f64>().ok())
            .map(|w| w.clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH))
            .unwrap_or(DEFAULT_RIGHT_SIDEBAR_WIDTH);
        let last_vault = app_db
            .as_ref()
            .and_then(|d| d.get_setting("last_vault_path").ok().flatten())
            .map(PathBuf::from)
            .filter(|p| p.is_dir());

        let mut state = Self {
            dark_mode: use_signal(|| initial_dark),
            left_sidebar_open: use_signal(|| true),
            left_sidebar_width: use_signal(|| initial_left_w),
            resizing_left_sidebar: use_signal(|| false),
            right_sidebar_open: use_signal(|| false),
            right_sidebar_width: use_signal(|| initial_right_w),
            resizing_right_sidebar: use_signal(|| false),
            left_panel: use_signal(LeftPanel::default),
            right_panel: use_signal(RightPanel::default),
            active_page: use_signal(ActivePage::default),
            editor_mode: use_signal(EditorMode::default),
            status_message: use_signal(|| None),
            about_open: use_signal(|| false),
            settings_tx: use_signal(|| None),
            app_db: use_signal(|| app_db),
            vault: use_signal(|| None),
            db: use_signal(|| None),
            vault_stats: use_signal(VaultStats::default),
            vault_tree: use_signal(Vec::new),
            active_note_path: use_signal(|| None),
            active_note_content: use_signal(String::new),
            active_doc_kind: use_signal(|| DocumentKind::Markdown),
            active_doc_editable: use_signal(|| true),
            is_dirty: use_signal(|| false),
            search_query: use_signal(String::new),
            new_note_dialog_open: use_signal(|| false),
            new_folder_dialog_open: use_signal(|| false),
            backlinks: use_signal(Vec::new),
            outgoing_links: use_signal(Vec::new),
            active_tags: use_signal(Vec::new),
            all_tags: use_signal(Vec::new),
            selected_tag: use_signal(|| None),
            tag_notes: use_signal(Vec::new),
            recent_notes: use_signal(Vec::new),
            open_tabs: use_signal(|| vec![TabItem::NewTab]),
            active_tab_index: use_signal(|| 0),
            editing_block_id: use_signal(|| None),
            editing_block_range: use_signal(|| (0, 0)),
            editing_block_draft: use_signal(String::new),
        };

        if let Some(vault_path) = last_vault {
            state.open_vault_path(vault_path);
        }

        state
    }

    /// Persist a global app setting in `app.sqlite`.
    pub fn save_app_setting(&self, key: &str, value: &str) {
        if let Some(db) = (self.app_db)() {
            let _ = db.set_setting(key, value);
        }
    }

    /// Toggle and persist dark mode.
    pub fn set_dark_mode(&mut self, dark: bool) {
        self.dark_mode.set(dark);
        self.save_app_setting("dark_mode", if dark { "true" } else { "false" });
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.status_message.set(Some(msg.into()));
    }

    /// Open a native folder picker and load the selected directory as a MindVault vault.
    pub fn open_vault_dialog(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Open MindVault Folder")
            .pick_folder()
        {
            self.open_vault_path(folder);
        }
    }

    /// Open a vault at the given path, initialize `.mindvault/database.sqlite`, and index its documents.
    pub fn open_vault_path(&mut self, path: PathBuf) {
        match VaultManager::open_vault(&path) {
            Ok(info) => {
                let name = info.name.clone();
                let root = info.root_path.clone();
                self.vault.set(Some(info));
                self.active_note_path.set(None);
                self.active_note_content.set(String::new());
                self.active_doc_kind.set(DocumentKind::Markdown);
                self.active_doc_editable.set(true);
                self.editing_block_id.set(None);
                self.is_dirty.set(false);
                self.backlinks.set(Vec::new());
                self.outgoing_links.set(Vec::new());
                self.active_tags.set(Vec::new());
                self.recent_notes.set(Vec::new());
                self.left_sidebar_open.set(true);
                self.left_panel.set(LeftPanel::Explorer);
                self.active_page.set(ActivePage::Workspace);
                self.refresh_tree();

                self.save_app_setting("last_vault_path", &root.to_string_lossy());
                if let Some(app_db) = (self.app_db)() {
                    let _ = app_db.record_vault_open(&name, &root);
                }
                match VaultDatabase::open(&root) {
                    Ok(database) => {
                        let indexed = database.rebuild_index(&root).unwrap_or(0);
                        let tags = database.all_tags().unwrap_or_default();
                        let recent = database.recent_notes(5).unwrap_or_default();
                        let stats = database.stats().unwrap_or_default();
                        self.all_tags.set(tags);
                        self.recent_notes.set(recent);
                        self.vault_stats.set(stats);
                        self.db.set(Some(database));
                        self.notify(format!("Opened vault: {name} ({indexed} indexed)"));
                    }
                    Err(err) => {
                        self.db.set(None);
                        self.vault_stats.set(VaultStats::default());
                        self.notify(format!("Opened vault: {name} (DB error: {err})"));
                    }
                }
            }
            Err(err) => {
                self.notify(format!("Failed to open vault: {err}"));
            }
        }
    }

    /// Rescan the currently opened vault's folder and document tree.
    pub fn refresh_tree(&mut self) {
        if let Some(info) = (self.vault)() {
            match VaultManager::scan_tree(&info.root_path) {
                Ok(tree) => self.vault_tree.set(tree),
                Err(err) => self.notify(format!("Scan error: {err}")),
            }
        }
    }

    /// Refresh backlinks, outgoing links, and tags for the active document from SQLite.
    pub fn refresh_active_metadata(&mut self) {
        let Some(database) = (self.db)() else {
            return;
        };
        if let Ok(tags) = database.all_tags() {
            self.all_tags.set(tags);
        }
        if let Ok(recent) = database.recent_notes(5) {
            self.recent_notes.set(recent);
        }
        if let Ok(stats) = database.stats() {
            self.vault_stats.set(stats);
        }
        if let Some(tag) = (self.selected_tag)() {
            self.tag_notes
                .set(database.notes_with_tag(&tag).unwrap_or_default());
        }
        if let Some(rel_path) = (self.active_note_path)() {
            self.backlinks
                .set(database.backlinks_for(&rel_path).unwrap_or_default());
            self.outgoing_links
                .set(database.outgoing_links_for(&rel_path).unwrap_or_default());
            self.active_tags
                .set(database.tags_for(&rel_path).unwrap_or_default());
        } else {
            self.backlinks.set(Vec::new());
            self.outgoing_links.set(Vec::new());
            self.active_tags.set(Vec::new());
        }
    }

    /// Select or clear a tag filter in the Tags panel.
    pub fn select_tag(&mut self, tag: Option<String>) {
        match (&tag, (self.db)()) {
            (Some(t), Some(database)) => {
                self.tag_notes
                    .set(database.notes_with_tag(t).unwrap_or_default());
            }
            _ => {
                self.tag_notes.set(Vec::new());
            }
        }
        self.selected_tag.set(tag);
    }

    /// Manually rebuild the SQLite index from files on disk.
    pub fn rebuild_database_index(&mut self) {
        let (Some(info), Some(database)) = ((self.vault)(), (self.db)()) else {
            self.notify("Open a vault first");
            return;
        };
        match database.rebuild_index(&info.root_path) {
            Ok(count) => {
                self.refresh_tree();
                self.refresh_active_metadata();
                self.notify(format!("Rebuilt SQLite index ({count} documents)"));
            }
            Err(err) => {
                self.notify(format!("Rebuild failed: {err}"));
            }
        }
    }

    /// Query SQLite FTS5 for full-text search hits.
    pub fn search_vault(&self, query: &str) -> Vec<SearchHit> {
        let Some(database) = (self.db)() else {
            return Vec::new();
        };
        database.search(query, 50).unwrap_or_default()
    }

    /// Open a new empty tab.
    pub fn new_tab(&mut self) {
        let mut tabs = (self.open_tabs)();
        tabs.push(TabItem::NewTab);
        let idx = tabs.len() - 1;
        self.open_tabs.set(tabs);
        self.active_tab_index.set(idx);
        self.active_note_path.set(None);
        self.active_note_content.set(String::new());
        self.is_dirty.set(false);
        self.editing_block_id.set(None);
        self.active_page.set(ActivePage::Workspace);
        self.refresh_active_metadata();
    }

    /// Select an existing tab by index.
    pub fn select_tab(&mut self, idx: usize) {
        let tabs = (self.open_tabs)();
        let Some(tab) = tabs.get(idx).cloned() else {
            return;
        };
        self.active_tab_index.set(idx);
        match tab {
            TabItem::NewTab => {
                self.active_note_path.set(None);
                self.active_note_content.set(String::new());
                self.is_dirty.set(false);
                self.editing_block_id.set(None);
                self.active_page.set(ActivePage::Workspace);
                self.refresh_active_metadata();
            }
            TabItem::Document { rel_path, .. } => {
                self.open_note_in_current_tab(rel_path);
            }
        }
    }

    /// Close a tab by index (always keeps at least one NewTab).
    pub fn close_tab(&mut self, idx: usize) {
        let mut tabs = (self.open_tabs)();
        if idx >= tabs.len() {
            return;
        }
        tabs.remove(idx);
        if tabs.is_empty() {
            tabs.push(TabItem::NewTab);
        }
        let next_idx = idx.min(tabs.len() - 1);
        self.open_tabs.set(tabs);
        self.select_tab(next_idx);
    }

    /// Open any supported document (Markdown, YAML, TXT, PDF) in the active tab or reuse existing tab.
    pub fn open_note(&mut self, rel_path: PathBuf) {
        let mut tabs = (self.open_tabs)();
        if let Some(existing_idx) = tabs.iter().position(|t| matches!(t, TabItem::Document { rel_path: p, .. } if p == &rel_path)) {
            self.active_tab_index.set(existing_idx);
            self.open_note_in_current_tab(rel_path);
            return;
        }

        let title = rel_path
            .file_stem()
            .or_else(|| rel_path.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        let idx = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
        if tabs.is_empty() {
            tabs.push(TabItem::Document {
                title,
                rel_path: rel_path.clone(),
            });
            self.active_tab_index.set(0);
        } else {
            tabs[idx] = TabItem::Document {
                title,
                rel_path: rel_path.clone(),
            };
        }
        self.open_tabs.set(tabs);
        self.open_note_in_current_tab(rel_path);
    }

    fn open_note_in_current_tab(&mut self, rel_path: PathBuf) {
        let Some(info) = (self.vault)() else {
            return;
        };
        if (self.is_dirty)() {
            self.save_active_note();
        }
        match VaultManager::read_document(&info.root_path, &rel_path) {
            Ok(doc) => {
                let label = rel_path.display().to_string();
                if let Some(database) = (self.db)() {
                    let _ = database.record_recent_note(&rel_path);
                }
                self.active_note_path.set(Some(rel_path));
                self.active_note_content.set(doc.text);
                self.active_doc_kind.set(doc.kind);
                self.active_doc_editable.set(doc.editable);
                self.editing_block_id.set(None);
                self.is_dirty.set(false);
                self.active_page.set(ActivePage::Workspace);
                self.refresh_active_metadata();
                self.notify(format!("Opened {label}"));
            }
            Err(err) => {
                self.notify(format!("Failed to read document: {err}"));
            }
        }
    }

    /// Enter raw editing mode for a single block in the document.
    pub fn start_editing_block(&mut self, block_id: usize, start: usize, end: usize, raw: String) {
        if !(self.active_doc_editable)() {
            self.notify("PDF preview is read-only");
            return;
        }
        if (self.editing_block_id)().is_some() {
            self.commit_block_edit();
        }
        self.editing_block_id.set(Some(block_id));
        self.editing_block_range.set((start, end));
        self.editing_block_draft.set(raw);
    }

    /// Splice the edited block back into the document and return to preview mode.
    pub fn commit_block_edit(&mut self) {
        if (self.editing_block_id)().is_none() {
            return;
        }
        let (start, end) = (self.editing_block_range)();
        let draft = (self.editing_block_draft)();
        let current = (self.active_note_content)();
        let updated = replace_block_raw(&current, start, end, &draft);
        if updated != current {
            self.active_note_content.set(updated);
            self.is_dirty.set(true);
        }
        self.editing_block_id.set(None);
    }

    /// Discard the current inline block edit and return to preview mode.
    pub fn cancel_block_edit(&mut self) {
        self.editing_block_id.set(None);
    }

    /// Save the currently active document to disk and update SQLite index.
    pub fn save_active_note(&mut self) {
        if (self.editing_block_id)().is_some() {
            self.commit_block_edit();
        }
        let Some(info) = (self.vault)() else {
            self.notify("Open a vault first");
            return;
        };
        if !(self.active_doc_editable)() {
            self.notify("PDF preview is read-only");
            return;
        }
        let Some(rel_path) = (self.active_note_path)() else {
            self.notify("No active document to save");
            return;
        };
        let content = (self.active_note_content)();
        let kind = (self.active_doc_kind)();
        match VaultManager::save_note(&info.root_path, &rel_path, &content) {
            Ok(()) => {
                self.is_dirty.set(false);
                if let Some(database) = (self.db)() {
                    let _ = database.index_document(&rel_path, kind, &content);
                }
                self.refresh_active_metadata();
                self.notify(format!("Saved {}", rel_path.display()));
            }
            Err(err) => {
                self.notify(format!("Save failed: {err}"));
            }
        }
    }

    /// Create a new Markdown note in the current vault, index it in SQLite, and open it.
    pub fn create_new_note(&mut self, title: String) -> bool {
        if (self.vault)().is_none() {
            self.open_vault_dialog();
            if (self.vault)().is_none() {
                return false;
            }
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        match VaultManager::create_note(&info.root_path, None, &title) {
            Ok(rel_path) => {
                if let Some(database) = (self.db)() {
                    if let Ok(content) = VaultManager::read_note(&info.root_path, &rel_path) {
                        let _ = database.index_document(&rel_path, DocumentKind::Markdown, &content);
                    }
                }
                self.refresh_tree();
                self.open_note(rel_path);
                true
            }
            Err(err) => {
                self.notify(format!("Could not create note: {err}"));
                false
            }
        }
    }

    /// Create a new folder in the current vault.
    pub fn create_new_folder(&mut self, name: String) -> bool {
        if (self.vault)().is_none() {
            self.open_vault_dialog();
            if (self.vault)().is_none() {
                return false;
            }
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        match VaultManager::create_folder(&info.root_path, None, &name) {
            Ok(rel_path) => {
                self.refresh_tree();
                self.notify(format!("Created folder {}", rel_path.display()));
                true
            }
            Err(err) => {
                self.notify(format!("Could not create folder: {err}"));
                false
            }
        }
    }
}

fn open_app_settings_db() -> Option<VaultDatabase> {
    let manifest_db = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("mindvault.sqlite");
    if manifest_db.parent().is_some_and(|p| p.exists()) || cfg!(debug_assertions) {
        return VaultDatabase::open_at(&manifest_db).ok();
    }
    VaultDatabase::open_at(&PathBuf::from("data").join("mindvault.sqlite")).ok()
}
