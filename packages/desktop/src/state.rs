use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::{
    DocumentKind, VaultInfo, VaultManager, VaultNode, replace_block_raw,
};
use mindvault_storage::{
    BacklinkRecord, OutgoingLinkRecord, SearchHit, TagCount, VaultDatabase,
};

/// Active top-level page in MindVault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePage {
    #[default]
    Workspace,
    Graph,
    Settings,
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
}

/// Centralized UI, vault, and SQLite index state for the MindVault desktop app.
#[derive(Clone, Copy)]
pub struct WorkspaceState {
    pub dark_mode: Signal<bool>,
    pub left_sidebar_open: Signal<bool>,
    pub right_sidebar_open: Signal<bool>,
    pub left_panel: Signal<LeftPanel>,
    pub right_panel: Signal<RightPanel>,
    pub active_page: Signal<ActivePage>,
    pub editor_mode: Signal<EditorMode>,
    pub status_message: Signal<Option<String>>,
    pub about_open: Signal<bool>,

    // Vault & Document state
    pub vault: Signal<Option<VaultInfo>>,
    pub db: Signal<Option<VaultDatabase>>,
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

    // Block-level inline editing state
    pub editing_block_id: Signal<Option<usize>>,
    pub editing_block_range: Signal<(usize, usize)>,
    pub editing_block_draft: Signal<String>,
}

impl WorkspaceState {
    pub fn new() -> Self {
        Self {
            dark_mode: use_signal(|| true),
            left_sidebar_open: use_signal(|| true),
            right_sidebar_open: use_signal(|| true),
            left_panel: use_signal(LeftPanel::default),
            right_panel: use_signal(RightPanel::default),
            active_page: use_signal(ActivePage::default),
            editor_mode: use_signal(EditorMode::default),
            status_message: use_signal(|| None),
            about_open: use_signal(|| false),
            vault: use_signal(|| None),
            db: use_signal(|| None),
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
            editing_block_id: use_signal(|| None),
            editing_block_range: use_signal(|| (0, 0)),
            editing_block_draft: use_signal(String::new),
        }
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
                self.left_sidebar_open.set(true);
                self.left_panel.set(LeftPanel::Explorer);
                self.active_page.set(ActivePage::Workspace);
                self.refresh_tree();

                match VaultDatabase::open(&root) {
                    Ok(database) => {
                        let indexed = database.rebuild_index(&root).unwrap_or(0);
                        let tags = database.all_tags().unwrap_or_default();
                        self.all_tags.set(tags);
                        self.db.set(Some(database));
                        self.notify(format!("Opened vault: {name} ({indexed} indexed)"));
                    }
                    Err(err) => {
                        self.db.set(None);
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

    /// Query SQLite FTS5 for full-text search hits.
    pub fn search_vault(&self, query: &str) -> Vec<SearchHit> {
        let Some(database) = (self.db)() else {
            return Vec::new();
        };
        database.search(query, 50).unwrap_or_default()
    }

    /// Open any supported document (Markdown, YAML, TXT, PDF) by its vault-relative path.
    pub fn open_note(&mut self, rel_path: PathBuf) {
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
