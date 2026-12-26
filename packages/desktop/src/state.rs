use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::{
    build_rag_prompt, collect_vault_docs, extract_citations, replace_block_raw, retrieve_context,
    send_chat_request, AiConfig, AiProviderConfig, AssistantScope, ChatMessage, DocumentKind,
    VaultInfo, VaultManager, VaultNode,
};
use mindvault_storage::{
    BacklinkRecord, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit, TagCount,
    VaultAppConfig, VaultAppearanceConfig, VaultDatabase, VaultEntry, VaultStats,
    VaultWorkspaceData,
};

pub const MIN_LEFT_SIDEBAR_WIDTH: f64 = 180.0;
pub const MAX_LEFT_SIDEBAR_WIDTH: f64 = 420.0;
pub const DEFAULT_LEFT_SIDEBAR_WIDTH: f64 = 256.0;
pub const DEFAULT_RIGHT_SIDEBAR_WIDTH: f64 = 264.0;

use crate::i18n::AppLanguage;

/// Events sent from the separate Settings window back to the main workspace window.
#[derive(Debug, Clone)]
pub enum SettingsEvent {
    DarkMode(bool),
    Language(AppLanguage),
    LeftSidebar(bool),
    RightSidebar(bool),
    EditorMode(EditorMode),
    EditorFontSize(u32),
    EditorLineWidth(u32),
    SearchLimit(usize),
    ShowInlineHint(bool),
    AutoReopenVault(bool),
    HardwareAcceleration(bool),
    NewNoteFolder(String),
    AttachmentFolder(String),
    ConfirmDelete(bool),
    DailyNotesFolder(String),
    DailyNotesFormat(String),
    TemplatesFolder(String),
    PluginBacklinks(bool),
    PluginCanvas(bool),
    PluginCommandPalette(bool),
    PluginDailyNotes(bool),
    PluginFileRecovery(bool),
    PluginQuickSwitcher(bool),
    PluginTemplates(bool),
    AiProvidersUpdated(Vec<AiProviderConfig>),
    AiActiveProvider(Option<String>),
    AiMaxChunks(usize),
    RebuildIndex,
    OptimizeDb,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingDelete {
    File(PathBuf),
    Folder(PathBuf),
}

/// Active top-level page in MindVault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePage {
    #[default]
    Workspace,
    Graph,
    Canvas,
    Assistant,
    DbBuilder,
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
    Assistant,
}

/// Represents a single tab in the Obsidian-style tab bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabItem {
    NewTab,
    Assistant,
    DbBuilder,
    Document { title: String, rel_path: PathBuf },
}

impl TabItem {
    pub fn label(&self) -> &str {
        match self {
            Self::NewTab => "New tab",
            Self::Assistant => "AI Assistant",
            Self::DbBuilder => "Database Builder",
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
    pub editor_font_size: Signal<u32>,
    pub editor_line_width: Signal<u32>,
    pub search_limit: Signal<usize>,
    pub show_inline_hint: Signal<bool>,
    pub auto_reopen_vault: Signal<bool>,
    /// Vault captured while building the state, consumed once by
    /// [`Self::restore_session`] on the first render.
    pub pending_vault_restore: Signal<Option<PathBuf>>,
    pub hardware_acceleration: Signal<bool>,
    pub status_message: Signal<Option<String>>,
    pub about_open: Signal<bool>,
    pub show_welcome_page: Signal<bool>,
    pub settings_tx: Signal<Option<tokio::sync::mpsc::UnboundedSender<SettingsEvent>>>,

    // Vault & Document state
    pub app_db: Signal<Option<VaultDatabase>>,
    pub vault: Signal<Option<VaultInfo>>,
    pub known_vaults: Signal<Vec<VaultEntry>>,
    pub db: Signal<Option<VaultDatabase>>,
    pub vault_stats: Signal<VaultStats>,
    pub vault_tree: Signal<Vec<VaultNode>>,
    pub collapsed_folders: Signal<HashSet<PathBuf>>,
    pub active_note_path: Signal<Option<PathBuf>>,
    pub active_note_content: Signal<String>,
    pub active_doc_kind: Signal<DocumentKind>,
    pub active_doc_editable: Signal<bool>,
    pub is_dirty: Signal<bool>,
    pub search_query: Signal<String>,
    pub new_note_dialog_open: Signal<bool>,
    pub new_canvas_dialog_open: Signal<bool>,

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

    // Command palette, in-note find, and bookmarks
    pub command_palette_open: Signal<bool>,
    pub find_in_note_open: Signal<bool>,
    pub find_in_note_query: Signal<String>,
    pub find_in_note_index: Signal<usize>,
    pub find_replace_open: Signal<bool>,
    pub find_replace_text: Signal<String>,
    pub find_match_case: Signal<bool>,
    pub find_focus_seq: Signal<u64>,
    pub note_undo_stack: Signal<Vec<Vec<u8>>>,
    pub note_redo_stack: Signal<Vec<Vec<u8>>>,
    pub vault_watcher_gen: Signal<u64>,
    pub secondary_note_path: Signal<Option<PathBuf>>,
    pub word_wrap: Signal<bool>,
    pub go_to_line_open: Signal<bool>,
    pub pending_goto_line: Signal<Option<usize>>,
    pub db_schema: Signal<mindvault_core::db_builder::DbSchemaDocument>,
    pub trigger_add_property: Signal<u64>,
    pub bookmarked_notes: Signal<HashSet<PathBuf>>,
    pub language: Signal<AppLanguage>,
    pub graph_split_open: Signal<bool>,
    pub nav_history: Signal<Vec<PathBuf>>,
    pub nav_index: Signal<Option<usize>>,
    pub pending_folder_rename: Signal<Option<PathBuf>>,
    pub pending_canvas_focus: Signal<Option<(PathBuf, String)>>,

    // Files & links + Core plugins settings
    pub new_note_folder: Signal<String>,
    pub attachment_folder: Signal<String>,
    pub confirm_delete: Signal<bool>,
    pub pending_delete: Signal<Option<PendingDelete>>,
    pub daily_notes_folder: Signal<String>,
    pub daily_notes_format: Signal<String>,
    pub templates_folder: Signal<String>,
    pub plugin_backlinks: Signal<bool>,
    pub plugin_canvas: Signal<bool>,
    pub plugin_command_palette: Signal<bool>,
    pub plugin_daily_notes: Signal<bool>,
    pub plugin_file_recovery: Signal<bool>,
    pub plugin_quick_switcher: Signal<bool>,
    pub plugin_templates: Signal<bool>,

    // AI Knowledge Assistant config & session state (fully user-defined providers)
    pub ai_providers: Signal<Vec<AiProviderConfig>>,
    pub ai_active_provider_id: Signal<Option<String>>,
    pub ai_max_chunks: Signal<usize>,
    pub assistant_messages: Signal<Vec<ChatMessage>>,
    pub assistant_scope: Signal<AssistantScope>,
    pub assistant_loading: Signal<bool>,
    pub assistant_error: Signal<Option<String>>,
    pub assistant_draft: Signal<String>,
    pub assistant_request_id: Signal<u64>,
    pub assistant_cancel: Signal<Option<std::sync::Arc<tokio::sync::Notify>>>,
}

impl WorkspaceState {
    pub fn new() -> Self {
        Self::new_with_vault(None)
    }

    pub fn new_with_vault(initial_vault: Option<PathBuf>) -> Self {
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
        let initial_font_size = app_db
            .as_ref()
            .and_then(|d| d.get_setting("editor_font_size").ok().flatten())
            .and_then(|v| v.parse::<u32>().ok())
            .map(|s| s.clamp(12, 22))
            .unwrap_or(16);
        let initial_line_width = app_db
            .as_ref()
            .and_then(|d| d.get_setting("editor_line_width").ok().flatten())
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(672);
        let initial_search_limit = app_db
            .as_ref()
            .and_then(|d| d.get_setting("search_limit").ok().flatten())
            .and_then(|v| v.parse::<usize>().ok())
            .map(|l| l.clamp(10, 250))
            .unwrap_or(50);
        let initial_inline_hint = app_db
            .as_ref()
            .and_then(|d| d.get_setting("show_inline_hint").ok().flatten())
            .map(|v| v != "false")
            .unwrap_or(true);
        let initial_auto_reopen = app_db
            .as_ref()
            .and_then(|d| d.get_setting("auto_reopen_vault").ok().flatten())
            .map(|v| v != "false")
            .unwrap_or(true);
        let initial_hw_accel = app_db
            .as_ref()
            .and_then(|d| d.get_setting("hardware_acceleration").ok().flatten())
            .map(|v| v != "false")
            .unwrap_or(true);
        let last_vault = if initial_auto_reopen {
            app_db
                .as_ref()
                .and_then(|d| d.get_setting("last_vault_path").ok().flatten())
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
        } else {
            None
        };

        let read_str = |key: &str, default: &str| -> String {
            app_db
                .as_ref()
                .and_then(|d| d.get_setting(key).ok().flatten())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| default.to_string())
        };
        let read_bool = |key: &str, default: bool| -> bool {
            app_db
                .as_ref()
                .and_then(|d| d.get_setting(key).ok().flatten())
                .map(|v| v != "false")
                .unwrap_or(default)
        };

        let init_new_note_folder = read_str("new_note_folder", "");
        let init_attachment_folder = read_str("attachment_folder", "Attachments");
        let init_confirm_delete = read_bool("confirm_delete", false);
        let init_daily_folder = read_str("daily_notes_folder", "Daily");
        let init_daily_format = read_str("daily_notes_format", "YYYY-MM-DD");
        let init_templates_folder = read_str("templates_folder", "Templates");
        let init_plug_backlinks = read_bool("plugin_backlinks", true);
        let init_plug_canvas = read_bool("plugin_canvas", true);
        let init_plug_cmd = read_bool("plugin_command_palette", true);
        let init_plug_daily = read_bool("plugin_daily_notes", true);
        let init_plug_recovery = read_bool("plugin_file_recovery", true);
        let init_plug_switcher = read_bool("plugin_quick_switcher", true);
        let init_plug_templates = read_bool("plugin_templates", true);

        let init_ai_providers: Vec<AiProviderConfig> = app_db
            .as_ref()
            .and_then(|d| d.get_setting("ai_providers").ok().flatten())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        let init_ai_active_id: Option<String> = app_db
            .as_ref()
            .and_then(|d| d.get_setting("ai_active_provider_id").ok().flatten())
            .filter(|id| !id.is_empty() && init_ai_providers.iter().any(|p| p.id == *id))
            .or_else(|| init_ai_providers.first().map(|p| p.id.clone()));
        let init_ai_max_chunks = app_db
            .as_ref()
            .and_then(|d| d.get_setting("ai_max_chunks").ok().flatten())
            .and_then(|v| v.parse::<usize>().ok())
            .map(|n| n.clamp(2, 24))
            .unwrap_or(8);

        let initial_lang = app_db
            .as_ref()
            .and_then(|d| d.get_setting("language").ok().flatten())
            .map(|v| AppLanguage::from_code(&v))
            .unwrap_or_default();

        let initial_vaults = app_db
            .as_ref()
            .and_then(|d| d.list_vaults().ok())
            .unwrap_or_default();

        let has_last_vault = last_vault.as_ref().is_some_and(|p| p.exists());
        let onboarding_done = initial_vault.is_some()
            || (app_db
                .as_ref()
                .and_then(|d| d.get_setting("onboarding_completed").ok().flatten())
                .map(|v| v == "true")
                .unwrap_or(false)
                && has_last_vault);

        // Captured here, but only *executed* by `restore_session` on the first
        // render. `new()` re-runs on every render because it builds this
        // component's hooks, so it must stay free of side effects — otherwise
        // re-opening the vault (and clearing `active_note_path`) fires whenever
        // anything `App` reads changes: theme toggle, dialogs, sidebar resize.
        let pending_restore = initial_vault.or_else(|| last_vault.filter(|p| p.exists()));

        Self {
            dark_mode: use_signal(|| initial_dark),
            left_sidebar_open: use_signal(|| false),
            left_sidebar_width: use_signal(|| initial_left_w),
            resizing_left_sidebar: use_signal(|| false),
            right_sidebar_open: use_signal(|| false),
            right_sidebar_width: use_signal(|| initial_right_w),
            resizing_right_sidebar: use_signal(|| false),
            left_panel: use_signal(LeftPanel::default),
            right_panel: use_signal(RightPanel::default),
            active_page: use_signal(ActivePage::default),
            editor_mode: use_signal(EditorMode::default),
            editor_font_size: use_signal(|| initial_font_size),
            editor_line_width: use_signal(|| initial_line_width),
            search_limit: use_signal(|| initial_search_limit),
            show_inline_hint: use_signal(|| initial_inline_hint),
            auto_reopen_vault: use_signal(|| initial_auto_reopen),
            pending_vault_restore: use_signal(move || pending_restore),
            hardware_acceleration: use_signal(|| initial_hw_accel),
            status_message: use_signal(|| None),
            about_open: use_signal(|| false),
            show_welcome_page: use_signal(move || !onboarding_done),
            settings_tx: use_signal(|| None),
            app_db: use_signal(|| app_db),
            vault: use_signal(|| None),
            known_vaults: use_signal(|| initial_vaults),
            db: use_signal(|| None),
            vault_stats: use_signal(VaultStats::default),
            vault_tree: use_signal(Vec::new),
            collapsed_folders: use_signal(HashSet::new),
            active_note_path: use_signal(|| None),
            active_note_content: use_signal(String::new),
            active_doc_kind: use_signal(|| DocumentKind::Markdown),
            active_doc_editable: use_signal(|| true),
            is_dirty: use_signal(|| false),
            search_query: use_signal(String::new),
            new_note_dialog_open: use_signal(|| false),
            new_canvas_dialog_open: use_signal(|| false),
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
            command_palette_open: use_signal(|| false),
            find_in_note_open: use_signal(|| false),
            find_in_note_query: use_signal(String::new),
            find_in_note_index: use_signal(|| 0),
            find_replace_open: use_signal(|| false),
            find_replace_text: use_signal(String::new),
            find_match_case: use_signal(|| false),
            find_focus_seq: use_signal(|| 0),
            note_undo_stack: use_signal(Vec::new),
            note_redo_stack: use_signal(Vec::new),
            vault_watcher_gen: use_signal(|| 0),
            secondary_note_path: use_signal(|| None),
            word_wrap: use_signal(|| true),
            go_to_line_open: use_signal(|| false),
            pending_goto_line: use_signal(|| None),
            db_schema: use_signal(mindvault_core::db_builder::DbSchemaDocument::default),
            trigger_add_property: use_signal(|| 0),
            bookmarked_notes: use_signal(HashSet::new),
            language: use_signal(|| initial_lang),
            graph_split_open: use_signal(|| false),
            nav_history: use_signal(Vec::new),
            nav_index: use_signal(|| None),
            pending_folder_rename: use_signal(|| None),
            pending_canvas_focus: use_signal(|| None),
            new_note_folder: use_signal(|| init_new_note_folder),
            attachment_folder: use_signal(|| init_attachment_folder),
            confirm_delete: use_signal(|| init_confirm_delete),
            pending_delete: use_signal(|| None),
            daily_notes_folder: use_signal(|| init_daily_folder),
            daily_notes_format: use_signal(|| init_daily_format),
            templates_folder: use_signal(|| init_templates_folder),
            plugin_backlinks: use_signal(|| init_plug_backlinks),
            plugin_canvas: use_signal(|| init_plug_canvas),
            plugin_command_palette: use_signal(|| init_plug_cmd),
            plugin_daily_notes: use_signal(|| init_plug_daily),
            plugin_file_recovery: use_signal(|| init_plug_recovery),
            plugin_quick_switcher: use_signal(|| init_plug_switcher),
            plugin_templates: use_signal(|| init_plug_templates),
            ai_providers: use_signal(|| init_ai_providers),
            ai_active_provider_id: use_signal(|| init_ai_active_id),
            ai_max_chunks: use_signal(|| init_ai_max_chunks),
            assistant_messages: use_signal(Vec::new),
            assistant_scope: use_signal(AssistantScope::default),
            assistant_loading: use_signal(|| false),
            assistant_error: use_signal(|| None),
            assistant_draft: use_signal(String::new),
            assistant_request_id: use_signal(|| 0),
            assistant_cancel: use_signal(|| None),
        }
    }

    /// Open the vault captured while building the state. Runs exactly once, on
    /// the first render — see `App` in `main.rs`.
    ///
    /// This cannot live in [`Self::new`]: that function re-executes on every
    /// render because it builds the component's hooks, so leaving it there
    /// re-opened the vault — resetting `active_note_path`, the tab strip and a
    /// full SQLite index rebuild — any time `App` re-rendered (theme toggle,
    /// opening a dialog, dragging a sidebar).
    pub fn restore_session(&mut self) {
        let pending: Option<PathBuf> = (*self.pending_vault_restore.peek()).clone();
        let Some(dir) = pending else {
            return;
        };
        self.pending_vault_restore.set(None);
        let _ = std::fs::create_dir_all(&dir);
        self.open_vault_path(dir);
    }

    /// Change the app interface language and persist it.
    pub fn set_language(&mut self, lang: AppLanguage) {
        self.language.set(lang);
        self.save_app_setting("language", lang.code());
    }

    /// Mark first-run onboarding as completed so future launches open directly into the workspace.
    pub fn complete_onboarding(&mut self) {
        self.show_welcome_page.set(false);
        self.save_app_setting("onboarding_completed", "true");
    }

    /// Return the app's own self-contained vault folder (`data/vault` in dev, `%LOCALAPPDATA%\Orynthia\vault` when installed).
    pub fn default_workspace_dir() -> PathBuf {
        if cfg!(debug_assertions) {
            return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("data")
                .join("vault");
        }
        installed_app_data_dir().join("vault")
    }

    /// Ensure a workspace directory is active, creating and opening the default workspace if needed.
    pub fn ensure_workspace(&mut self) -> bool {
        if (self.vault)().is_some() {
            return true;
        }
        let dir = Self::default_workspace_dir();
        let _ = std::fs::create_dir_all(&dir);
        self.open_vault_path(dir);
        (self.vault)().is_some()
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
            .set_title("Open Orynthia Vault")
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
                // Tabs belong to the vault they were opened from. Dropping them
                // here stops the strip from pointing at documents that are no
                // longer the active file after a vault switch.
                self.open_tabs.set(vec![TabItem::NewTab]);
                self.active_tab_index.set(0);
                self.active_doc_kind.set(DocumentKind::Markdown);
                self.active_doc_editable.set(true);
                self.editing_block_id.set(None);
                self.is_dirty.set(false);
                self.backlinks.set(Vec::new());
                self.outgoing_links.set(Vec::new());
                self.active_tags.set(Vec::new());
                self.recent_notes.set(Vec::new());
                self.left_sidebar_open.set(false);
                self.left_panel.set(LeftPanel::Explorer);
                self.active_page.set(ActivePage::Workspace);

                self.save_app_setting("last_vault_path", &root.to_string_lossy());
                if let Some(app_db) = (self.app_db)() {
                    let _ = app_db.record_vault_open(&name, &root);
                    if let Ok(list) = app_db.list_vaults() {
                        self.known_vaults.set(list);
                    }
                }
                match VaultDatabase::open(&root) {
                    Ok(database) => {
                        let cached = database.cached_tree();
                        if !cached.is_empty() {
                            self.vault_tree.set(cached);
                        }
                        let indexed = database.rebuild_index(&root).unwrap_or(0);
                        let fresh_tree = database.cached_tree();
                        if !fresh_tree.is_empty() {
                            self.vault_tree.set(fresh_tree);
                        } else {
                            self.refresh_tree();
                        }
                        self.collapse_all_folders();
                        crate::trim_process_memory();
                        let tags = database.all_tags().unwrap_or_default();
                        let recent = database.recent_notes(5).unwrap_or_default();
                        let stats = database.stats().unwrap_or_default();
                        let app_cfg = database.app_config();
                        let app_theme = database.appearance_config();
                        let ws_data = database.workspace_data();

                        self.editor_font_size.set(app_cfg.editor_font_size);
                        self.editor_line_width.set(app_cfg.editor_line_width);
                        self.show_inline_hint.set(app_cfg.show_inline_hint);
                        self.search_limit.set(app_cfg.search_limit);
                        self.editor_mode.set(match app_cfg.default_view_mode.as_str() {
                            "Source" => EditorMode::Source,
                            "Split" => EditorMode::Split,
                            _ => EditorMode::Hybrid,
                        });
                        self.dark_mode.set(app_theme.theme != "light");

                        self.left_sidebar_open.set(ws_data.left_open);
                        self.left_sidebar_width.set(ws_data.left_width.clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH));
                        self.right_sidebar_open.set(false);
                        self.right_sidebar_width.set(ws_data.right_width.clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH));
                        self.bookmarked_notes.set(
                            ws_data.bookmarks.iter().map(PathBuf::from).collect(),
                        );

                        self.all_tags.set(tags);
                        self.recent_notes.set(recent);
                        self.vault_stats.set(stats);
                        self.db.set(Some(database));
                        self.start_vault_watcher(root.clone());

                        // Restore vault tabs & active note from .oryntia/workspace.json
                        let mut restored_tabs: Vec<TabItem> = ws_data
                            .open_tabs
                            .iter()
                            .filter_map(|rel| {
                                let p = PathBuf::from(rel);
                                if root.join(&p).is_file() {
                                    let title = p
                                        .file_stem()
                                        .or_else(|| p.file_name())
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("Untitled")
                                        .to_string();
                                    Some(TabItem::Document { title, rel_path: p })
                                } else {
                                    None
                                }
                            })
                            .collect();
                        if restored_tabs.is_empty() {
                            restored_tabs.push(TabItem::NewTab);
                        }
                        self.open_tabs.set(restored_tabs);
                        if let Some(active_rel) = ws_data.active_file {
                            let active_p = PathBuf::from(active_rel);
                            if root.join(&active_p).is_file() {
                                self.open_note(active_p);
                            }
                        }
                        self.notify(format!("Opened vault: {name} ({indexed} indexed)"));
                    }
                    Err(err) => {
                        self.refresh_tree();
                        self.db.set(None);
                        self.vault_stats.set(VaultStats::default());
                        self.notify(format!("Opened vault: {name} (Index error: {err})"));
                    }
                }
            }
            Err(err) => {
                self.notify(format!("Failed to open vault: {err}"));
            }
        }
    }

    /// Remove a folder from the added/known vaults dropdown without deleting files on disk.
    pub fn remove_known_vault(&mut self, root_path: PathBuf) {
        if let Some(app_db) = (self.app_db)() {
            let _ = app_db.remove_vault(&root_path);
            if let Ok(list) = app_db.list_vaults() {
                self.known_vaults.set(list);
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

    /// Start a live recursive filesystem watcher for `root`, replacing any previous watcher.
    fn start_vault_watcher(&mut self, root: PathBuf) {
        let next_gen = (self.vault_watcher_gen)().wrapping_add(1);
        self.vault_watcher_gen.set(next_gen);

        let Ok((watcher, std_rx)) = mindvault_core::watcher::VaultWatcher::start(&root) else {
            return;
        };
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<PathBuf>>();
        let gen_sig = self.vault_watcher_gen;
        std::thread::spawn(move || {
            let _watcher = watcher;
            while let Ok(ev) = std_rx.recv() {
                if tx.send(ev.paths).is_err() {
                    break;
                }
            }
        });

        let mut st = *self;
        spawn(async move {
            while let Some(mut batch) = rx.recv().await {
                if gen_sig() != next_gen {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                while let Ok(more) = rx.try_recv() {
                    batch.extend(more);
                }
                if gen_sig() != next_gen {
                    break;
                }
                let Some(info) = (st.vault)() else {
                    break;
                };
                if info.root_path != root {
                    break;
                }
                st.refresh_tree();
                if let Some(database) = (st.db)() {
                    let _ = database.rebuild_index(&root);
                    if let Ok(stats) = database.stats() {
                        st.vault_stats.set(stats);
                    }
                    if let Ok(tags) = database.all_tags() {
                        st.all_tags.set(tags);
                    }
                }
                if !(st.is_dirty)() {
                    if let Some(active_rel) = (st.active_note_path)() {
                        let norm_active = active_rel.to_string_lossy().replace('\\', "/");
                        let touched = batch.iter().any(|p| {
                            p.to_string_lossy().replace('\\', "/") == norm_active
                        });
                        if touched {
                            if let Ok(doc) = VaultManager::read_document(&root, &active_rel) {
                                if doc.text != (st.active_note_content)() {
                                    st.active_note_content.set(doc.text);
                                    st.refresh_active_metadata();
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    pub fn is_folder_collapsed(&self, rel_path: &PathBuf) -> bool {
        self.collapsed_folders.read().contains(rel_path)
    }

    pub fn toggle_folder_collapsed(&mut self, rel_path: PathBuf) {
        let mut set = self.collapsed_folders.write();
        if !set.remove(&rel_path) {
            set.insert(rel_path);
        }
    }

    pub fn collapse_all_folders(&mut self) {
        fn collect_folders(nodes: &[VaultNode], out: &mut HashSet<PathBuf>) {
            for n in nodes {
                if let VaultNode::Folder {
                    relative_path,
                    children,
                    ..
                } = n
                {
                    out.insert(relative_path.clone());
                    collect_folders(children, out);
                }
            }
        }
        let tree = (self.vault_tree)();
        let mut next = HashSet::new();
        collect_folders(&tree, &mut next);
        self.collapsed_folders.set(next);
    }

    pub fn expand_all_folders(&mut self) {
        self.collapsed_folders.write().clear();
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

    /// Optimize and compact both the app SQLite DB and active vault SQLite DB.
    pub fn optimize_databases(&mut self) {
        if let Some(app) = (self.app_db)() {
            let _ = app.optimize();
        }
        if let Some(vault_db) = (self.db)() {
            let _ = vault_db.optimize();
        }
        self.notify("SQLite databases optimized & compacted");
    }

    /// Query SQLite FTS5 for full-text search hits across the entire vault.
    pub fn search_vault(&self, query: &str) -> Vec<SearchHit> {
        if query.trim().is_empty() {
            return Vec::new();
        }
        let Some(database) = (self.db)() else {
            return Vec::new();
        };
        database
            .search(query, (self.search_limit)())
            .unwrap_or_default()
    }

    /// Re-align the tab strip with the document that is actually open.
    ///
    /// Enforces the invariants that keep the workspace focused on the current
    /// file instead of dropping back to the empty "New tab" screen:
    ///
    /// 1. there is at most one `TabItem::NewTab`, and only ever as the selected tab;
    /// 2. `active_tab_index` is always inside the strip;
    /// 3. the selected tab is the one holding `active_note_path`.
    fn normalize_tabs(&mut self) {
        let tabs = (self.open_tabs)();
        if tabs.is_empty() {
            self.open_tabs.set(vec![TabItem::NewTab]);
            self.active_tab_index.set(0);
            return;
        }

        let original_len = tabs.len();
        let old_active = (self.active_tab_index)().min(original_len - 1);

        let mut kept: Vec<TabItem> = Vec::with_capacity(original_len);
        let mut new_active = 0usize;
        let mut pruned = false;
        for (i, tab) in tabs.into_iter().enumerate() {
            if matches!(tab, TabItem::NewTab) && i != old_active {
                pruned = true;
                continue;
            }
            if i == old_active {
                new_active = kept.len();
            }
            kept.push(tab);
        }

        // Pin the selection back onto the active page/file that is really open.
        if (self.active_page)() == ActivePage::Assistant {
            if !matches!(kept.get(new_active), Some(TabItem::Assistant)) {
                if let Some(idx) = kept.iter().position(|t| matches!(t, TabItem::Assistant)) {
                    new_active = idx;
                }
            }
        } else if let Some(active_path) = (self.active_note_path)() {
            let selected_is_active = matches!(
                kept.get(new_active),
                Some(TabItem::Document { rel_path, .. }) if *rel_path == active_path
            );
            if !selected_is_active {
                if let Some(idx) = kept.iter().position(
                    |t| matches!(t, TabItem::Document { rel_path, .. } if *rel_path == active_path),
                ) {
                    new_active = idx;
                }
            }
        }

        if pruned {
            self.open_tabs.set(kept);
        }
        if new_active != (self.active_tab_index)() {
            self.active_tab_index.set(new_active);
        }
    }

    /// Open a new empty tab.
    pub fn new_tab(&mut self) {
        let tabs = (self.open_tabs)();
        let active = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
        // Already sitting on an empty placeholder: don't stack a second one on
        // top of it (that is what used to leave stranded "New tab" entries in
        // the strip).
        if tabs
            .get(active)
            .is_some_and(|t| matches!(t, TabItem::NewTab))
        {
            return;
        }

        let mut tabs = tabs;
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
        self.normalize_tabs();
    }

    /// Open or focus the GUI Database Schema Builder tab.
    pub fn open_db_builder_tab(&mut self) {
        let mut tabs = (self.open_tabs)();
        if let Some(existing_idx) = tabs.iter().position(|t| matches!(t, TabItem::DbBuilder)) {
            self.select_tab(existing_idx);
            return;
        }
        let active = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
        let idx = if tabs
            .get(active)
            .is_some_and(|t| matches!(t, TabItem::NewTab))
        {
            tabs[active] = TabItem::DbBuilder;
            active
        } else {
            tabs.push(TabItem::DbBuilder);
            tabs.len() - 1
        };
        self.open_tabs.set(tabs);
        self.select_tab(idx);
    }

    /// Open or focus the AI Assistant tab in the tab bar.
    pub fn open_assistant_tab(&mut self) {
        let mut tabs = (self.open_tabs)();
        if let Some(existing_idx) = tabs.iter().position(|t| matches!(t, TabItem::Assistant)) {
            self.select_tab(existing_idx);
            return;
        }
        let active = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
        let idx = if tabs
            .get(active)
            .is_some_and(|t| matches!(t, TabItem::NewTab))
        {
            tabs[active] = TabItem::Assistant;
            active
        } else {
            tabs.push(TabItem::Assistant);
            tabs.len() - 1
        };
        self.open_tabs.set(tabs);
        self.select_tab(idx);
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
            TabItem::Assistant => {
                self.active_page.set(ActivePage::Assistant);
            }
            TabItem::DbBuilder => {
                self.active_page.set(ActivePage::DbBuilder);
            }
            TabItem::Document { rel_path, .. } => {
                self.push_nav_history(&rel_path);
                self.open_note_in_current_tab(rel_path);
            }
        }
        self.normalize_tabs();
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
        // Land on the tab that slid into this slot, but never on an empty
        // placeholder while a document tab is still open.
        let mut next_idx = idx.min(tabs.len() - 1);
        if matches!(tabs[next_idx], TabItem::NewTab) {
            if let Some(doc_idx) = tabs
                .iter()
                .position(|t| matches!(t, TabItem::Document { .. }))
            {
                next_idx = doc_idx;
            }
        }
        self.open_tabs.set(tabs);
        self.select_tab(next_idx);
    }

    /// Record a visited note in the Back/Forward navigation history.
    fn push_nav_history(&mut self, rel_path: &std::path::Path) {
        let mut history = (self.nav_history)();
        let curr_idx = (self.nav_index)();
        if let Some(idx) = curr_idx {
            if history.get(idx).is_some_and(|p| p == rel_path) {
                return;
            }
            history.truncate(idx + 1);
        }
        history.push(rel_path.to_path_buf());
        if history.len() > 50 {
            let excess = history.len() - 50;
            history.drain(0..excess);
        }
        let next_idx = history.len() - 1;
        self.nav_history.set(history);
        self.nav_index.set(Some(next_idx));
    }

    pub fn can_go_back(&self) -> bool {
        matches!((self.nav_index)(), Some(idx) if idx > 0)
    }

    pub fn can_go_forward(&self) -> bool {
        let len = (self.nav_history)().len();
        matches!((self.nav_index)(), Some(idx) if idx + 1 < len)
    }

    pub fn go_back(&mut self) {
        let Some(idx) = (self.nav_index)() else {
            return;
        };
        if idx == 0 {
            return;
        }
        let target = (self.nav_history)().get(idx - 1).cloned();
        if let Some(path) = target {
            self.nav_index.set(Some(idx - 1));
            self.open_note_with_history(path, false);
        }
    }

    pub fn go_forward(&mut self) {
        let Some(idx) = (self.nav_index)() else {
            return;
        };
        let target = (self.nav_history)().get(idx + 1).cloned();
        if let Some(path) = target {
            self.nav_index.set(Some(idx + 1));
            self.open_note_with_history(path, false);
        }
    }

    /// Open a document in a brand-new tab without replacing the current tab.
    pub fn open_in_new_tab(&mut self, rel_path: PathBuf) {
        let Some(info) = (self.vault)() else {
            return;
        };
        if !info.root_path.join(&rel_path).is_file() {
            return;
        }
        let mut tabs = (self.open_tabs)();
        if let Some(existing) = tabs
            .iter()
            .position(|t| matches!(t, TabItem::Document { rel_path: p, .. } if p == &rel_path))
        {
            self.select_tab(existing);
            return;
        }
        let title = rel_path
            .file_stem()
            .or_else(|| rel_path.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();
        tabs.push(TabItem::Document {
            title,
            rel_path: rel_path.clone(),
        });
        let new_idx = tabs.len() - 1;
        self.open_tabs.set(tabs);
        self.active_tab_index.set(new_idx);
        self.push_nav_history(&rel_path);
        self.open_note_in_current_tab(rel_path);
        self.normalize_tabs();
    }

    /// Duplicate an existing document on disk (`Name 1.ext`, `Name 2.ext`, ...) and open the copy.
    pub fn duplicate_document(&mut self, rel_path: PathBuf) -> bool {
        let Some(info) = (self.vault)() else {
            return false;
        };
        let src_full = info.root_path.join(&rel_path);
        if !src_full.is_file() {
            return false;
        }
        let stem = rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");
        let ext = rel_path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let parent = rel_path.parent().map(PathBuf::from).unwrap_or_default();

        let mut counter = 1usize;
        let dest_rel = loop {
            let candidate_name = if ext.is_empty() {
                format!("{stem} {counter}")
            } else {
                format!("{stem} {counter}.{ext}")
            };
            let cand = if parent.as_os_str().is_empty() {
                PathBuf::from(&candidate_name)
            } else {
                parent.join(&candidate_name)
            };
            if !info.root_path.join(&cand).exists() {
                break cand;
            }
            counter += 1;
        };

        let dest_full = info.root_path.join(&dest_rel);
        if let Err(err) = std::fs::copy(&src_full, &dest_full) {
            self.notify(format!("Could not copy file: {err}"));
            return false;
        }
        if let Some(database) = (self.db)() {
            let _ = database.rebuild_index(&info.root_path);
            self.vault_stats.set(database.stats().unwrap_or_default());
        }
        self.refresh_tree();
        self.open_note(dest_rel);
        true
    }

    /// Copy text to the OS clipboard reliably, with WebView clipboard API fallback.
    pub fn copy_to_clipboard(text: &str) {
        #[cfg(target_os = "windows")]
        {
            use std::io::Write;
            use std::os::windows::process::CommandExt;
            use std::process::{Command, Stdio};
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            if let Ok(mut child) = Command::new("clip")
                .stdin(Stdio::piped())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                let _ = child.wait();
            }
        }
        #[cfg(target_os = "macos")]
        {
            use std::io::Write;
            use std::process::{Command, Stdio};
            if let Ok(mut child) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                let _ = child.wait();
            }
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            use std::io::Write;
            use std::process::{Command, Stdio};
            let cmd = Command::new("wl-copy")
                .stdin(Stdio::piped())
                .spawn()
                .or_else(|_| {
                    Command::new("xclip")
                        .args(["-selection", "clipboard"])
                        .stdin(Stdio::piped())
                        .spawn()
                });
            if let Ok(mut child) = cmd {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                let _ = child.wait();
            }
        }
        if let Ok(json_text) = serde_json::to_string(text) {
            let _ = dioxus::document::eval(&format!(
                "navigator.clipboard && navigator.clipboard.writeText({json_text}).catch(() => {{}});"
            ));
        }
    }

    /// Read plain text from the OS clipboard.
    pub fn read_from_clipboard() -> Option<String> {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            use std::process::Command;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let out = Command::new("powershell")
                .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .ok()?;
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                let trimmed = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(&text);
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
            None
        }
        #[cfg(target_os = "macos")]
        {
            let out = std::process::Command::new("pbpaste").output().ok()?;
            if out.status.success() {
                return Some(String::from_utf8_lossy(&out.stdout).to_string());
            }
            None
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let out = std::process::Command::new("wl-paste")
                .arg("-n")
                .output()
                .or_else(|_| {
                    std::process::Command::new("xclip")
                        .args(["-o", "-selection", "clipboard"])
                        .output()
                })
                .ok()?;
            if out.status.success() {
                return Some(String::from_utf8_lossy(&out.stdout).to_string());
            }
            None
        }
    }

    /// Perform Cut, Copy, Paste, or Select All across focused inputs, CodeMirror, or active note.
    pub fn perform_edit_action(&mut self, action: &str) {
        match action {
            "copy" | "cut" => {
                let is_cut = action == "cut";
                let mut st = *self;
                spawn(async move {
                    let mut eval = dioxus::document::eval(&format!(
                        r#"
                        const isCut = {is_cut};
                        const el = document.activeElement;
                        let selected = '';
                        if (el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && typeof el.selectionStart === 'number'))) {{
                            const start = el.selectionStart ?? 0;
                            const end = el.selectionEnd ?? 0;
                            if (end > start) {{
                                selected = el.value.slice(start, end);
                                if (isCut && !el.readOnly && !el.disabled) {{
                                    el.setRangeText('', start, end, 'start');
                                    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
                                }}
                            }}
                        }} else {{
                            selected = window.getSelection ? window.getSelection().toString() : '';
                            if (isCut) {{
                                document.execCommand && document.execCommand('cut');
                            }} else {{
                                document.execCommand && document.execCommand('copy');
                            }}
                        }}
                        dioxus.send(selected);
                        "#
                    ));
                    if let Ok(text) = eval.recv::<String>().await {
                        if !text.is_empty() {
                            Self::copy_to_clipboard(&text);
                            if is_cut {
                                st.delete_selected_note_lines().await;
                            }
                        }
                    }
                });
            }
            "paste" => {
                let Some(clip) = Self::read_from_clipboard() else {
                    return;
                };
                let Ok(json_clip) = serde_json::to_string(&clip) else {
                    return;
                };
                let mut content_sig = self.active_note_content;
                let mut dirty_sig = self.is_dirty;
                let active_note_exists = (self.active_note_path)().is_some();
                let editable = (self.active_doc_editable)();
                spawn(async move {
                    let mut eval = dioxus::document::eval(&format!(
                        r#"
                        const text = {json_clip};
                        const el = document.activeElement;
                        if (el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && typeof el.selectionStart === 'number')) && !el.readOnly && !el.disabled) {{
                            const start = el.selectionStart ?? el.value.length;
                            const end = el.selectionEnd ?? el.value.length;
                            el.setRangeText(text, start, end, 'end');
                            el.dispatchEvent(new Event('input', {{ bubbles: true }}));
                            dioxus.send(true);
                        }} else if (el && (el.isContentEditable || el.closest?.('.cm-content'))) {{
                            document.execCommand && document.execCommand('insertText', false, text);
                            dioxus.send(true);
                        }} else {{
                            dioxus.send(false);
                        }}
                        "#
                    ));
                    let handled = eval.recv::<bool>().await.unwrap_or(false);
                    if !handled && active_note_exists && editable {
                        let mut cur = content_sig();
                        if !cur.is_empty() && !cur.ends_with('\n') {
                            cur.push('\n');
                        }
                        cur.push_str(&clip);
                        content_sig.set(cur);
                        dirty_sig.set(true);
                    }
                });
            }
            "select_all" => {
                let _ = dioxus::document::eval(
                    r#"
                    const el = document.activeElement;
                    if (el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && el.select))) {
                        el.select();
                    } else if (el && (el.isContentEditable || el.closest?.('.cm-content'))) {
                        document.execCommand && document.execCommand('selectAll');
                    } else {
                        const noteEl = document.querySelector('[data-print-note="true"]');
                        const sel = window.getSelection && window.getSelection();
                        if (noteEl && sel) {
                            const range = document.createRange();
                            range.selectNodeContents(noteEl);
                            sel.removeAllRanges();
                            sel.addRange(range);
                        } else {
                            document.execCommand && document.execCommand('selectAll');
                        }
                    }
                    "#,
                );
            }
            "undo" => {
                self.undo_note();
            }
            "redo" => {
                self.redo_note();
            }
            _ => {}
        }
    }

    /// Push a deflate-compressed snapshot of `active_note_content` onto the note undo stack.
    pub fn push_note_undo(&mut self) {
        let cur = (self.active_note_content)();
        let compressed = mindvault_core::compress_text(&cur);
        let mut stack = self.note_undo_stack.write();
        if stack.last().is_some_and(|last| last == &compressed) {
            return;
        }
        if stack.len() >= 40 {
            stack.remove(0);
        }
        stack.push(compressed);
        self.note_redo_stack.write().clear();
    }

    /// Undo the last edit to `active_note_content`.
    pub fn undo_note(&mut self) {
        if !(self.active_doc_editable)() {
            return;
        }
        let prev = { self.note_undo_stack.write().pop() };
        if let Some(prev_bytes) = prev {
            if let Some(prev_content) = mindvault_core::decompress_text(&prev_bytes) {
                let cur = (self.active_note_content)();
                self.note_redo_stack
                    .write()
                    .push(mindvault_core::compress_text(&cur));
                self.active_note_content.set(prev_content);
                self.is_dirty.set(true);
            }
        } else {
            let _ = dioxus::document::eval(
                "document.execCommand && document.execCommand('undo');",
            );
        }
    }

    /// Redo the last undone edit to `active_note_content`.
    pub fn redo_note(&mut self) {
        if !(self.active_doc_editable)() {
            return;
        }
        let next = { self.note_redo_stack.write().pop() };
        if let Some(next_bytes) = next {
            if let Some(next_content) = mindvault_core::decompress_text(&next_bytes) {
                let cur = (self.active_note_content)();
                self.note_undo_stack
                    .write()
                    .push(mindvault_core::compress_text(&cur));
                self.active_note_content.set(next_content);
                self.is_dirty.set(true);
            }
        } else {
            let _ = dioxus::document::eval(
                "document.execCommand && document.execCommand('redo');",
            );
        }
    }

    /// Delete lines covered by a non-collapsed DOM selection inside the Live Preview page.
    pub async fn delete_selected_note_lines(&mut self) {
        if !(self.active_doc_editable)() {
            return;
        }
        let mut eval = dioxus::document::eval(
            r#"
            const el = document.activeElement;
            if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable || el.closest?.('.cm-content'))) {
                dioxus.send(null);
                return;
            }
            const sel = window.getSelection && window.getSelection();
            if (!sel || sel.rangeCount === 0 || sel.isCollapsed) {
                dioxus.send(null);
                return;
            }
            const noteEl = document.querySelector('[data-print-note="true"]');
            if (!noteEl) {
                dioxus.send(null);
                return;
            }
            const range = sel.getRangeAt(0);
            if (!noteEl.contains(range.startContainer) && !noteEl.contains(range.endContainer)) {
                dioxus.send(null);
                return;
            }
            const findIdx = (node) => {
                let cur = node.nodeType === 1 ? node : node.parentElement;
                while (cur && cur !== noteEl) {
                    if (cur.hasAttribute && cur.hasAttribute('data-line-idx')) {
                        return parseInt(cur.getAttribute('data-line-idx'), 10);
                    }
                    cur = cur.parentElement;
                }
                return null;
            };
            let startIdx = findIdx(range.startContainer);
            let endIdx = findIdx(range.endContainer);
            const allLineEls = noteEl.querySelectorAll('[data-line-idx]');
            if (startIdx === null && allLineEls.length > 0) startIdx = 0;
            if (endIdx === null && allLineEls.length > 0) {
                const last = allLineEls[allLineEls.length - 1];
                endIdx = parseInt(last.getAttribute('data-line-idx'), 10);
            }
            const selectedText = sel.toString();
            sel.removeAllRanges();
            dioxus.send({ start: startIdx, end: endIdx, text: selectedText });
            "#,
        );
        #[derive(serde::Deserialize)]
        struct SelRange {
            start: Option<usize>,
            end: Option<usize>,
            text: String,
        }
        let Ok(Some(sel)) = eval.recv::<Option<SelRange>>().await else {
            return;
        };
        if sel.text.is_empty() {
            return;
        }
        let content = (self.active_note_content)();
        let (fm_raw, body) = if let Some(after) = content
            .strip_prefix("---\r\n")
            .or_else(|| content.strip_prefix("---\n"))
        {
            if let Some(end_idx) = after.find("\n---") {
                let split_at = (content.len() - after.len()) + end_idx + 4;
                let rest = &content[split_at..];
                let nl = if rest.starts_with("\r\n") {
                    2
                } else if rest.starts_with('\n') {
                    1
                } else {
                    0
                };
                (&content[..split_at + nl], &content[split_at + nl..])
            } else {
                ("", content.as_str())
            }
        } else {
            ("", content.as_str())
        };

        self.push_note_undo();
        let mut lines: Vec<String> = body
            .split('\n')
            .map(|s| s.trim_end_matches('\r').to_string())
            .collect();
        if lines.is_empty() {
            return;
        }
        if let (Some(s), Some(e)) = (sel.start, sel.end) {
            let lo = s.min(e).min(lines.len() - 1);
            let hi = s.max(e).min(lines.len() - 1);
            if lo == 0 && hi == lines.len() - 1 && sel.text.lines().count() >= lines.len().saturating_sub(1) {
                lines.clear();
            } else if lo == hi {
                if let Some(pos) = lines[lo].find(sel.text.trim()) {
                    let t = sel.text.trim();
                    lines[lo].replace_range(pos..pos + t.len(), "");
                } else {
                    lines.remove(lo);
                }
            } else {
                lines.drain(lo..=hi);
            }
        }
        let new_body = lines.join("\n");
        self.active_note_content.set(format!("{fm_raw}{new_body}"));
        self.is_dirty.set(true);
    }

    /// Adjust editor font size within `12..=28` px.
    pub fn adjust_font_size(&mut self, delta: i32) {
        let cur = (self.editor_font_size)() as i32;
        let next = (cur + delta).clamp(12, 28) as u32;
        self.editor_font_size.set(next);
        self.save_app_setting("editor_font_size", &next.to_string());
        self.notify(format!("Font size: {next}px"));
    }

    /// Reset editor font size to default (`16px`).
    pub fn reset_font_size(&mut self) {
        self.editor_font_size.set(16);
        self.save_app_setting("editor_font_size", "16");
        self.notify("Font size reset to 16px");
    }

    /// Open (or re-focus) the in-note Find / Find & Replace bar, seeding with any selected text.
    pub fn open_find_in_note(&mut self, with_replace: bool) {
        if (self.active_note_path)().is_none() {
            return;
        }
        self.find_in_note_open.set(true);
        if with_replace {
            self.find_replace_open.set(true);
        }
        let next_seq = (self.find_focus_seq)().wrapping_add(1);
        self.find_focus_seq.set(next_seq);

        let mut query_sig = self.find_in_note_query;
        let mut idx_sig = self.find_in_note_index;
        spawn(async move {
            let mut eval = dioxus::document::eval(
                r#"
                let selected = '';
                const el = document.activeElement;
                if (el && (el.tagName === 'TEXTAREA' || (el.tagName === 'INPUT' && typeof el.selectionStart === 'number'))) {
                    const start = el.selectionStart ?? 0;
                    const end = el.selectionEnd ?? 0;
                    if (end > start) {
                        selected = el.value.slice(start, end);
                    }
                } else if (window.getSelection) {
                    selected = window.getSelection().toString();
                }
                dioxus.send(selected.split('\n')[0].trim());
                "#,
            );
            if let Ok(sel) = eval.recv::<String>().await {
                if !sel.is_empty() && sel.len() <= 120 {
                    idx_sig.set(0);
                    query_sig.set(sel);
                }
            }
        });
    }

    /// Reveal a file or folder in the OS file manager (Windows Explorer / Finder / xdg-open).
    pub fn show_in_system_explorer(&self, rel_path: &std::path::Path) {
        let Some(info) = (self.vault)() else {
            return;
        };
        let full = info.root_path.join(rel_path);
        #[cfg(target_os = "windows")]
        {
            let full_str = full.to_string_lossy().replace('/', "\\");
            if full.is_dir() {
                let _ = std::process::Command::new("explorer").arg(&full_str).spawn();
            } else {
                let _ = std::process::Command::new("explorer")
                    .args(["/select,", &full_str])
                    .spawn();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let full_str = full.display().to_string();
            let _ = std::process::Command::new("open")
                .args(["-R", &full_str])
                .spawn();
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let dir = if full.is_dir() { full } else { full.parent().map(|p| p.to_path_buf()).unwrap_or(full) };
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    /// Open a file using the OS default application.
    pub fn open_in_default_app(&self, rel_path: &std::path::Path) {
        let Some(info) = (self.vault)() else {
            return;
        };
        let full = info.root_path.join(rel_path);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let full_str = full.to_string_lossy().replace('/', "\\");
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &full_str])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let full_str = full.display().to_string();
            let _ = std::process::Command::new("open").arg(&full_str).spawn();
        }
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let _ = std::process::Command::new("xdg-open").arg(&full).spawn();
        }
    }

    /// Open any supported document (Markdown, YAML, TXT, PDF) in the active tab or reuse existing tab.
    pub fn open_note(&mut self, rel_path: PathBuf) {
        self.open_note_with_history(rel_path, true);
    }

    fn open_note_with_history(&mut self, rel_path: PathBuf, record_history: bool) {
        // Never point a tab at a file we cannot actually show: otherwise the
        // strip highlights a document while the workspace falls back to the
        // empty "New tab" screen.
        let Some(info) = (self.vault)() else {
            return;
        };
        if !info.root_path.join(&rel_path).is_file() {
            self.notify(format!("File not found: {}", rel_path.display()));
            return;
        }

        if record_history {
            self.push_nav_history(&rel_path);
        }

        let mut tabs = (self.open_tabs)();
        if let Some(existing_idx) = tabs
            .iter()
            .position(|t| matches!(t, TabItem::Document { rel_path: p, .. } if p == &rel_path))
        {
            self.active_tab_index.set(existing_idx);
            self.open_note_in_current_tab(rel_path);
            self.normalize_tabs();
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
        self.normalize_tabs();
    }

    fn open_note_in_current_tab(&mut self, rel_path: PathBuf) {
        let Some(info) = (self.vault)() else {
            return;
        };
        if (self.is_dirty)() {
            self.save_active_note();
        }
        if let Some(kind) = DocumentKind::from_path(&rel_path).filter(|k| k.is_binary()) {
            let label = rel_path.display().to_string();
            if let Some(database) = (self.db)() {
                let _ = database.record_recent_note(&rel_path);
            }
            self.active_note_path.set(Some(rel_path));
            self.active_note_content.set(String::new());
            self.active_doc_kind.set(kind);
            self.active_doc_editable.set(false);
            self.editing_block_id.set(None);
            self.is_dirty.set(false);
            self.active_page.set(ActivePage::Workspace);
            self.refresh_active_metadata();
            self.notify(format!("Opened {label}"));
            return;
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
                self.note_undo_stack.write().clear();
                self.note_redo_stack.write().clear();
                self.is_dirty.set(false);
                if doc.kind == DocumentKind::Canvas {
                    self.active_page.set(ActivePage::Canvas);
                } else {
                    self.active_page.set(ActivePage::Workspace);
                }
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

    fn resolve_wikilink_path(
        &self,
        target: &str,
        prefer_canvas: bool,
    ) -> (Option<PathBuf>, String, Option<String>) {
        fn find_in_nodes(
            nodes: &[VaultNode],
            target_lower: &str,
            clean_target: &str,
            prefer_canvas: bool,
        ) -> Option<PathBuf> {
            let mut fallback: Option<PathBuf> = None;
            for node in nodes {
                match node {
                    VaultNode::Note { relative_path, .. } => {
                        let rel = relative_path
                            .to_string_lossy()
                            .replace('\\', "/")
                            .to_ascii_lowercase();
                        let file_name = relative_path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        let stem = relative_path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        let is_canvas = rel.ends_with(".canvas");
                        let is_db = rel.ends_with(".dbschema") || rel.ends_with(".erd");
                        let matches = stem == clean_target
                            || file_name == target_lower
                            || rel == target_lower
                            || rel == format!("{clean_target}.md")
                            || rel == format!("{clean_target}.canvas")
                            || rel == format!("{clean_target}.dbschema")
                            || rel == format!("{clean_target}.erd")
                            || rel.ends_with(&format!("/{clean_target}.md"))
                            || rel.ends_with(&format!("/{clean_target}.canvas"))
                            || rel.ends_with(&format!("/{clean_target}.dbschema"))
                            || rel.ends_with(&format!("/{clean_target}.erd"))
                            || rel.ends_with(&format!("/{target_lower}"));
                        if matches {
                            if !prefer_canvas || is_canvas || is_db {
                                return Some(relative_path.clone());
                            }
                            if fallback.is_none() {
                                fallback = Some(relative_path.clone());
                            }
                        }
                    }
                    VaultNode::Folder { children, .. } => {
                        if let Some(found) =
                            find_in_nodes(children, target_lower, clean_target, prefer_canvas)
                        {
                            let is_canvas = found
                                .extension()
                                .and_then(|s| s.to_str())
                                .is_some_and(|e| e.eq_ignore_ascii_case("canvas"));
                            if !prefer_canvas || is_canvas {
                                return Some(found);
                            }
                            if fallback.is_none() {
                                fallback = Some(found);
                            }
                        }
                    }
                }
            }
            fallback
        }

        fn find_canvas_with_fragment(
            nodes: &[VaultNode],
            root: &std::path::Path,
            frag_lower: &str,
        ) -> Option<PathBuf> {
            let mut first_canvas: Option<PathBuf> = None;
            for node in nodes {
                match node {
                    VaultNode::Note {
                        relative_path,
                        kind: DocumentKind::Canvas,
                        ..
                    } => {
                        if first_canvas.is_none() {
                            first_canvas = Some(relative_path.clone());
                        }
                        if let Ok(raw) = std::fs::read_to_string(root.join(relative_path)) {
                            let doc = mindvault_core::canvas::CanvasDocument::from_json(&raw);
                            if doc.nodes.iter().any(|n| {
                                n.id.eq_ignore_ascii_case(frag_lower)
                                    || n.title_or_text().trim().eq_ignore_ascii_case(frag_lower)
                                    || n.title_or_text()
                                        .lines()
                                        .next()
                                        .unwrap_or("")
                                        .trim()
                                        .eq_ignore_ascii_case(frag_lower)
                            }) {
                                return Some(relative_path.clone());
                            }
                        }
                    }
                    VaultNode::Folder { children, .. } => {
                        if let Some(found) = find_canvas_with_fragment(children, root, frag_lower) {
                            return Some(found);
                        }
                    }
                    _ => {}
                }
            }
            first_canvas
        }

        let base = target.split('|').next().unwrap_or(target).trim();
        let (note_name, fragment_opt) = match base.split_once('#') {
            Some((n, f)) => (
                n.trim(),
                Some(f.trim().to_string()).filter(|s| !s.is_empty()),
            ),
            None => (base, None),
        };
        if note_name.is_empty() {
            return (None, String::new(), fragment_opt);
        }
        let target_lower = note_name.replace('\\', "/").to_ascii_lowercase();
        let clean_target = target_lower
            .strip_suffix(".canvas")
            .or_else(|| target_lower.strip_suffix(".md"))
            .unwrap_or(&target_lower);
        let prefer = prefer_canvas || fragment_opt.is_some();

        let tree = (self.vault_tree)();
        let mut found = find_in_nodes(&tree, &target_lower, clean_target, prefer);

        // Fallback: if vault_tree was stale or incomplete, scan disk directly.
        if found.is_none() {
            if let Some(info) = (self.vault)() {
                if let Ok(disk_tree) = VaultManager::scan_tree(&info.root_path) {
                    found = find_in_nodes(&disk_tree, &target_lower, clean_target, prefer);
                    if found.is_none()
                        && (clean_target == "canvas" || target_lower.ends_with(".canvas"))
                    {
                        if let Some(frag) = fragment_opt.as_deref() {
                            found = find_canvas_with_fragment(
                                &disk_tree,
                                &info.root_path,
                                &frag.to_ascii_lowercase(),
                            );
                        }
                    }
                }
            }
        }

        (found, note_name.to_string(), fragment_opt)
    }

    /// Resolve a WikiLink or Embed target to a `.canvas` file path and optional `#fragment`.
    pub fn resolve_canvas_link(&self, target: &str) -> Option<(PathBuf, Option<String>)> {
        let (path_opt, _, fragment_opt) = self.resolve_wikilink_path(target, true);
        let path = path_opt?;
        let is_canvas = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("canvas"));
        if is_canvas {
            Some((path, fragment_opt))
        } else {
            None
        }
    }

    /// Resolve a WikiLink or Embed target to a `.dbschema` / `.erd` file and optional `#table`.
    pub fn resolve_database_link(&self, target: &str) -> Option<(PathBuf, Option<String>)> {
        let (path_opt, _, fragment_opt) = self.resolve_wikilink_path(target, true);
        let path = path_opt?;
        let is_db = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("dbschema") || e.eq_ignore_ascii_case("erd"));
        if is_db {
            Some((path, fragment_opt))
        } else {
            None
        }
    }

    /// Resolve a WikiLink or Embed target to a `.md` note path and optional `#heading`.
    pub fn resolve_note_link(&self, target: &str) -> Option<(PathBuf, Option<String>)> {
        let (path_opt, _, fragment_opt) = self.resolve_wikilink_path(target, false);
        let path = path_opt?;
        let is_md = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        if is_md {
            Some((path, fragment_opt))
        } else {
            None
        }
    }

    /// List `.md` templates in the configured `Templates/` folder.
    pub fn list_templates(&self) -> Vec<(String, PathBuf)> {
        let Some(info) = (self.vault)() else {
            return Vec::new();
        };
        let folder_name = (self.templates_folder)().trim().to_string();
        let folder = if folder_name.is_empty() {
            "Templates".to_string()
        } else {
            folder_name
        };
        let dir = info.root_path.join(&folder);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            {
                if let Ok(rel) = p.strip_prefix(&info.root_path) {
                    let name = p
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Template")
                        .to_string();
                    out.push((name, rel.to_path_buf()));
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Insert a template from `template_rel` into the active note, substituting `{{title}}` and `{{date}}`.
    pub fn insert_template(&mut self, template_rel: &std::path::Path) {
        if !(self.active_doc_editable)() {
            self.notify("Active document is read-only");
            return;
        }
        let Some(info) = (self.vault)() else {
            return;
        };
        let Ok(raw) = std::fs::read_to_string(info.root_path.join(template_rel)) else {
            self.notify("Could not read template file");
            return;
        };
        let title = (self.active_note_path)()
            .and_then(|p| p.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string()))
            .unwrap_or_else(|| "Untitled".to_string());
        let (y, m, d) = current_utc_ymd();
        let date = format!("{y:04}-{m:02}-{d:02}");
        let expanded = raw.replace("{{title}}", &title).replace("{{date}}", &date);

        self.push_note_undo();
        let mut cur = (self.active_note_content)();
        if !cur.is_empty() && !cur.ends_with('\n') {
            cur.push('\n');
        }
        cur.push_str(&expanded);
        self.active_note_content.set(cur);
        self.is_dirty.set(true);
        self.notify("Template inserted");
    }

    /// Navigate to a WikiLink target (opening an existing note or canvas, or creating a new `.md` note).
    /// Returns true if a WikiLink or Embed target refers to the Database Builder (`[[Schema]]`, `[[Schema#table]]`, `[[DB]]`, `[[DB#table]]`).
    pub fn is_schema_link(target: &str) -> bool {
        let base = target
            .split('|')
            .next()
            .unwrap_or(target)
            .split('#')
            .next()
            .unwrap_or("")
            .trim();
        base.eq_ignore_ascii_case("schema")
            || base.eq_ignore_ascii_case("db")
            || base.eq_ignore_ascii_case("database")
    }

    /// Add a Note or DB Schema node directly to the currently open Canvas (or create one if none is open).
    pub fn add_node_to_active_canvas(
        &mut self,
        kind: mindvault_core::canvas::CanvasNodeKind,
        width: f64,
        height: f64,
    ) {
        // If current active doc is not a Canvas, try to find an existing `.canvas` tab or create a new Canvas
        let is_cur_canvas = (self.active_doc_kind)() == DocumentKind::Canvas
            && (self.active_note_path)().is_some();
        if !is_cur_canvas {
            let canvas_tab_idx = (self.open_tabs)()
                .iter()
                .position(|t| matches!(t, TabItem::Document { rel_path, .. } if rel_path.extension().and_then(|s| s.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("canvas"))));
            if let Some(idx) = canvas_tab_idx {
                self.select_tab(idx);
            } else if !self.create_untitled_canvas() {
                return;
            }
        }

        let raw = (self.active_note_content)();
        let mut doc = mindvault_core::canvas::CanvasDocument::from_json(&raw);
        let offset = (doc.nodes.len() as f64) * 28.0;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let id = format!("node_{}_{}", doc.nodes.len() + 1, stamp);
        let mut node = mindvault_core::canvas::CanvasNode::new(id, kind, 120.0 + offset, 120.0 + offset, width, height);
        node.color = mindvault_core::canvas::CanvasColor::Indigo;
        doc.nodes.push(node);
        self.active_note_content.set(doc.to_json());
        self.is_dirty.set(true);
        self.save_active_note();
        self.editor_mode.set(EditorMode::Hybrid);
        self.active_page.set(ActivePage::Workspace);
        self.notify("Added item to Canvas");
    }

    pub fn open_wikilink(&mut self, target: &str) {
        if let Some((db_path, _)) = self.resolve_database_link(target) {
            self.editor_mode.set(EditorMode::Hybrid);
            self.open_note(db_path);
            return;
        }
        if Self::is_schema_link(target) {
            self.open_db_builder_tab();
            return;
        }
        let (existing, note_name, fragment_opt) = self.resolve_wikilink_path(target, false);
        if note_name.is_empty() {
            return;
        }
        if let Some(path) = existing {
            if let Some(frag) = fragment_opt {
                let is_canvas = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("canvas"));
                if is_canvas {
                    self.pending_canvas_focus.set(Some((path.clone(), frag)));
                    self.editor_mode.set(EditorMode::Hybrid);
                }
            }
            self.open_note(path);
        } else if note_name.to_ascii_lowercase().ends_with(".canvas") {
            self.create_new_canvas(note_name);
        } else if note_name.to_ascii_lowercase().ends_with(".dbschema")
            || note_name.to_ascii_lowercase().ends_with(".erd")
        {
            let stem = std::path::Path::new(&note_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Schema");
            self.create_named_db_schema(stem.to_string(), None);
        } else {
            self.create_new_note(note_name);
        }
    }

    /// Toggle a Markdown task list checkbox (`[ ]` <-> `[x]`) directly from Preview mode.
    pub fn toggle_task_checkbox(&mut self, raw_start: usize, raw_end: usize, item_index: usize) {
        if !(self.active_doc_editable)() {
            return;
        }
        let current = (self.active_note_content)();
        let start = raw_start.min(current.len());
        let end = raw_end.min(current.len()).max(start);
        let slice = &current[start..end];

        let mut seen = 0usize;
        let mut new_slice = String::with_capacity(slice.len());
        for line in slice.split_inclusive('\n') {
            let trimmed_start = line.trim_start();
            let indent_len = line.len() - trimmed_start.len();
            let is_task = trimmed_start.starts_with("- [ ] ")
                || trimmed_start.starts_with("* [ ] ")
                || trimmed_start.starts_with("- [x] ")
                || trimmed_start.starts_with("- [X] ")
                || trimmed_start.starts_with("* [x] ")
                || trimmed_start.starts_with("* [X] ");
            if is_task {
                if seen == item_index {
                    new_slice.push_str(&line[..indent_len]);
                    let bullet = &trimmed_start[..2];
                    let checked = trimmed_start.as_bytes()[3] != b' ';
                    new_slice.push_str(bullet);
                    new_slice.push_str(if checked { "[ ] " } else { "[x] " });
                    new_slice.push_str(&trimmed_start[6..]);
                } else {
                    new_slice.push_str(line);
                }
                seen += 1;
            } else {
                new_slice.push_str(line);
            }
        }

        let updated = replace_block_raw(&current, start, end, &new_slice);
        if updated != current {
            self.active_note_content.set(updated);
            self.is_dirty.set(true);
        }
    }

    /// Save the currently active document to disk and update `.oryntia/index.json`.
    pub fn save_active_note(&mut self) {
        self.save_active_note_inner(true);
    }

    /// Silently autosave the active document to disk without status notification spam.
    pub fn autosave_active_note(&mut self) {
        self.save_active_note_inner(false);
    }

    fn save_active_note_inner(&mut self, notify_success: bool) {
        if (self.editing_block_id)().is_some() {
            self.commit_block_edit();
        }
        let Some(info) = (self.vault)() else {
            if notify_success {
                self.notify("Open a vault first");
            }
            return;
        };
        if !(self.active_doc_editable)() {
            if notify_success {
                self.notify("Preview is read-only");
            }
            return;
        }
        let Some(rel_path) = (self.active_note_path)() else {
            if notify_success {
                self.notify("No active document to save");
            }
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
                if notify_success {
                    self.notify(format!("Saved {}", rel_path.display()));
                }
            }
            Err(err) => {
                self.notify(format!("Save failed: {err}"));
            }
        }
    }

    /// Create a new Markdown note in the current vault, index it in SQLite, and open it.
    pub fn create_new_note(&mut self, title: String) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        match VaultManager::create_note(&info.root_path, None, &title) {
            Ok(rel_path) => {
                if let Some(database) = (self.db)() {
                    if let Ok(content) = VaultManager::read_note(&info.root_path, &rel_path) {
                        let _ =
                            database.index_document(&rel_path, DocumentKind::Markdown, &content);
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

    /// Create a new `.canvas` vector document in the current vault, index it, and open it.
    pub fn create_new_canvas(&mut self, title: String) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        match VaultManager::create_canvas(&info.root_path, None, &title) {
            Ok(rel_path) => {
                if let Some(database) = (self.db)() {
                    if let Ok(content) = VaultManager::read_note(&info.root_path, &rel_path) {
                        let _ = database.index_document(&rel_path, DocumentKind::Canvas, &content);
                    }
                }
                self.refresh_tree();
                self.open_note(rel_path);
                true
            }
            Err(err) => {
                self.notify(format!("Could not create canvas: {err}"));
                false
            }
        }
    }

    /// Immediately create an untitled Markdown note (`Untitled.md`, `Untitled 1.md`, ...) in the configured default folder and open it.
    pub fn create_untitled_note(&mut self) -> bool {
        let dir_str = (self.new_note_folder)().trim().to_string();
        let dir = if dir_str.is_empty() {
            None
        } else {
            Some(PathBuf::from(dir_str))
        };
        self.create_untitled_note_in(dir)
    }

    /// Open or create today's Daily Note using the configured folder and date format (`YYYY-MM-DD`).
    pub fn open_today_daily_note(&mut self) -> bool {
        if !(self.plugin_daily_notes)() {
            self.notify("Daily notes plugin is disabled in Settings");
            return false;
        }
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let (year, month, day) = current_utc_ymd();
        let fmt = (self.daily_notes_format)();
        let formatted = fmt
            .replace("YYYY", &format!("{year:04}"))
            .replace("MM", &format!("{month:02}"))
            .replace("DD", &format!("{day:02}"));
        let title = if formatted.trim().is_empty() {
            format!("{year:04}-{month:02}-{day:02}")
        } else {
            formatted
        };
        let folder = (self.daily_notes_folder)().trim().to_string();
        let rel_path = if folder.is_empty() {
            PathBuf::from(format!("{title}.md"))
        } else {
            PathBuf::from(&folder).join(format!("{title}.md"))
        };
        let full_path = info.root_path.join(&rel_path);
        if !full_path.exists() {
            if let Some(parent) = full_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let initial = format!("# {title}\n\n");
            if let Err(err) = std::fs::write(&full_path, initial) {
                self.notify(format!("Could not create daily note: {err}"));
                return false;
            }
            if let Some(database) = (self.db)() {
                let _ = database.rebuild_index(&info.root_path);
                self.vault_stats.set(database.stats().unwrap_or_default());
            }
            self.refresh_tree();
        }
        self.open_note(rel_path);
        true
    }

    /// Immediately create an untitled Markdown note inside an optional relative folder.
    pub fn create_untitled_note_in(&mut self, dir: Option<PathBuf>) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let base_dir = match dir.as_deref() {
            Some(d) if !d.as_os_str().is_empty() => info.root_path.join(d),
            _ => info.root_path.clone(),
        };
        let mut idx = 0usize;
        let title = loop {
            let candidate = if idx == 0 {
                "Untitled".to_string()
            } else {
                format!("Untitled {idx}")
            };
            if !base_dir.join(format!("{candidate}.md")).exists() {
                break candidate;
            }
            idx += 1;
        };
        self.left_sidebar_open.set(true);
        self.left_panel.set(LeftPanel::Explorer);
        match VaultManager::create_note(&info.root_path, dir.as_deref(), &title) {
            Ok(rel_path) => {
                if let Some(database) = (self.db)() {
                    if let Ok(content) = VaultManager::read_note(&info.root_path, &rel_path) {
                        let _ =
                            database.index_document(&rel_path, DocumentKind::Markdown, &content);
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

    /// Immediately create a new `.dbschema` file (`Untitled.dbschema`, ...) and open it in DB Builder.
    pub fn create_untitled_db_schema(&mut self) -> bool {
        self.create_untitled_db_schema_in(None)
    }

    /// Immediately create a new `.dbschema` file inside an optional relative folder.
    pub fn create_untitled_db_schema_in(&mut self, dir: Option<PathBuf>) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let base_dir = match dir.as_deref() {
            Some(d) if !d.as_os_str().is_empty() => info.root_path.join(d),
            _ => info.root_path.clone(),
        };
        let mut idx = 0usize;
        let title = loop {
            let candidate = if idx == 0 {
                "Database".to_string()
            } else {
                format!("Database {idx}")
            };
            if !base_dir.join(format!("{candidate}.dbschema")).exists() {
                break candidate;
            }
            idx += 1;
        };
        self.create_named_db_schema(title, dir)
    }

    /// Create a named `.dbschema` file in the vault and open it in the Database Builder page.
    pub fn create_named_db_schema(&mut self, title: String, dir: Option<PathBuf>) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let rel_path = match dir.as_deref() {
            Some(d) if !d.as_os_str().is_empty() => d.join(format!("{title}.dbschema")),
            _ => PathBuf::from(format!("{title}.dbschema")),
        };
        let full_path = info.root_path.join(&rel_path);
        if let Some(parent) = full_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut doc = mindvault_core::db_builder::DbSchemaDocument::starter_blog();
        doc.name = title;
        let json = doc.to_json();
        if std::fs::write(&full_path, &json).is_err() {
            self.notify("Could not create database schema file");
            return false;
        }
        if let Some(database) = (self.db)() {
            let _ = database.index_document(&rel_path, DocumentKind::Database, &json);
        }
        self.refresh_tree();
        self.editor_mode.set(EditorMode::Hybrid);
        self.open_note(rel_path);
        true
    }

    /// Immediately create a blank untitled `.canvas` file (`Untitled.canvas`, ...) and open it.
    pub fn create_untitled_canvas(&mut self) -> bool {
        self.create_untitled_canvas_in(None)
    }

    /// Immediately create a blank untitled `.canvas` file inside an optional relative folder.
    pub fn create_untitled_canvas_in(&mut self, dir: Option<PathBuf>) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let base_dir = match dir.as_deref() {
            Some(d) if !d.as_os_str().is_empty() => info.root_path.join(d),
            _ => info.root_path.clone(),
        };
        let mut idx = 0usize;
        let title = loop {
            let candidate = if idx == 0 {
                "Untitled".to_string()
            } else {
                format!("Untitled {idx}")
            };
            if !base_dir.join(format!("{candidate}.canvas")).exists() {
                break candidate;
            }
            idx += 1;
        };
        self.left_sidebar_open.set(true);
        self.left_panel.set(LeftPanel::Explorer);
        match VaultManager::create_canvas(&info.root_path, dir.as_deref(), &title) {
            Ok(rel_path) => {
                if let Some(database) = (self.db)() {
                    if let Ok(content) = VaultManager::read_note(&info.root_path, &rel_path) {
                        let _ = database.index_document(&rel_path, DocumentKind::Canvas, &content);
                    }
                }
                self.refresh_tree();
                self.open_note(rel_path);
                true
            }
            Err(err) => {
                self.notify(format!("Could not create canvas: {err}"));
                false
            }
        }
    }

    /// Persist current vault's layout, tabs, active file, and bookmarks to `.oryntia/workspace.json`.
    pub fn save_vault_workspace(&self) {
        let Some(database) = (self.db)() else {
            return;
        };
        let open_tabs: Vec<String> = (self.open_tabs)()
            .into_iter()
            .filter_map(|t| match t {
                TabItem::Document { rel_path, .. } => {
                    Some(rel_path.to_string_lossy().replace('\\', "/"))
                }
                TabItem::NewTab | TabItem::Assistant | TabItem::DbBuilder => None,
            })
            .collect();
        let active_file = (self.active_note_path)()
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        let bookmarks: Vec<String> = self
            .bookmarked_notes
            .read()
            .iter()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .collect();
        let ws = VaultWorkspaceData {
            left_open: (self.left_sidebar_open)(),
            left_width: (self.left_sidebar_width)(),
            right_open: (self.right_sidebar_open)(),
            right_width: (self.right_sidebar_width)(),
            open_tabs,
            active_tab_index: (self.active_tab_index)(),
            active_file,
            last_open_files: Vec::new(),
            bookmarks,
        };
        let _ = database.save_workspace_data(ws);
    }

    /// Persist current vault's editor & appearance config to `.oryntia/app.json` and `.oryntia/appearance.json`.
    pub fn save_vault_configs(&self) {
        let Some(database) = (self.db)() else {
            return;
        };
        let _ = database.save_app_config(VaultAppConfig {
            default_view_mode: match (self.editor_mode)() {
                EditorMode::Source => "Source".to_string(),
                EditorMode::Split => "Split".to_string(),
                EditorMode::Hybrid => "Hybrid".to_string(),
            },
            editor_font_size: (self.editor_font_size)(),
            editor_line_width: (self.editor_line_width)(),
            show_inline_hint: (self.show_inline_hint)(),
            search_limit: (self.search_limit)(),
        });
        let _ = database.save_appearance_config(VaultAppearanceConfig {
            theme: if (self.dark_mode)() {
                "dark".to_string()
            } else {
                "light".to_string()
            },
            show_ribbon: false,
        });
    }

    /// Close the currently active tab.
    pub fn close_active_tab(&mut self) {
        let idx = (self.active_tab_index)();
        self.close_tab(idx);
    }

    /// Switch to the next open tab (wrapping around).
    pub fn next_tab(&mut self) {
        let len = (self.open_tabs)().len();
        if len > 1 {
            let next = ((self.active_tab_index)() + 1) % len;
            self.select_tab(next);
        }
    }

    /// Switch to the previous open tab (wrapping around).
    pub fn prev_tab(&mut self) {
        let len = (self.open_tabs)().len();
        if len > 1 {
            let cur = (self.active_tab_index)();
            let prev = if cur == 0 { len - 1 } else { cur - 1 };
            self.select_tab(prev);
        }
    }

    /// Check if a relative path is bookmarked in the active vault.
    pub fn is_bookmarked(&self, rel_path: &PathBuf) -> bool {
        self.bookmarked_notes.read().contains(rel_path)
    }

    /// Toggle bookmark status for a document and persist to app settings.
    pub fn toggle_bookmark(&mut self, rel_path: PathBuf) {
        let added = {
            let mut set = self.bookmarked_notes.write();
            if set.remove(&rel_path) {
                false
            } else {
                set.insert(rel_path.clone());
                true
            }
        };
        let list: Vec<String> = self
            .bookmarked_notes
            .read()
            .iter()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .collect();
        if let Ok(json) = serde_json::to_string(&list) {
            self.save_app_setting("bookmarks", &json);
        }
        self.save_vault_workspace();
        self.notify(if added {
            format!("Bookmarked {}", rel_path.display())
        } else {
            format!("Removed bookmark {}", rel_path.display())
        });
    }

    /// Expand all ancestor folders of `rel_path`, open the Explorer sidebar, and scroll it into view.
    pub fn reveal_in_navigation(&mut self, rel_path: &std::path::Path) {
        {
            let mut collapsed = self.collapsed_folders.write();
            let mut cur = rel_path.parent();
            while let Some(p) = cur {
                if !p.as_os_str().is_empty() {
                    collapsed.remove(p);
                }
                cur = p.parent();
            }
        }
        self.left_sidebar_open.set(true);
        self.left_panel.set(LeftPanel::Explorer);
        let _ = dioxus::document::eval(
            "requestAnimationFrame(() => requestAnimationFrame(() => document.querySelector('[data-active-nav=\"true\"]')?.scrollIntoView({ block: 'nearest', behavior: 'smooth' })));",
        );
    }

    /// Move the active document to another folder inside the current vault.
    pub fn move_active_document_dialog(&mut self) {
        let Some(info) = (self.vault)() else {
            return;
        };
        let Some(old_rel) = (self.active_note_path)() else {
            return;
        };
        let Some(dest_dir) = rfd::FileDialog::new()
            .set_title("Move File To Folder")
            .set_directory(&info.root_path)
            .pick_folder()
        else {
            return;
        };
        let Ok(rel_dest_dir) = dest_dir.strip_prefix(&info.root_path) else {
            self.notify("Destination folder must be inside the current vault");
            return;
        };
        let Some(file_name) = old_rel.file_name() else {
            return;
        };
        let new_rel = if rel_dest_dir.as_os_str().is_empty() {
            PathBuf::from(file_name)
        } else {
            rel_dest_dir.join(file_name)
        };
        if new_rel == old_rel {
            return;
        }
        let src = info.root_path.join(&old_rel);
        let dst = info.root_path.join(&new_rel);
        if dst.exists() {
            self.notify("A file with that name already exists in the destination");
            return;
        }
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::rename(&src, &dst) {
            Ok(()) => {
                self.active_note_path.set(Some(new_rel.clone()));
                let mut tabs = (self.open_tabs)();
                for tab in &mut tabs {
                    if let TabItem::Document { rel_path, .. } = tab {
                        if *rel_path == old_rel {
                            *rel_path = new_rel.clone();
                        }
                    }
                }
                self.open_tabs.set(tabs);
                if let Some(database) = (self.db)() {
                    let _ = database.delete_document(&old_rel);
                    let kind = DocumentKind::from_path(&new_rel).unwrap_or(DocumentKind::Markdown);
                    if !kind.is_binary() {
                        if let Ok(content) = VaultManager::read_note(&info.root_path, &new_rel) {
                            let _ = database.index_document(&new_rel, kind, &content);
                        }
                    }
                }
                self.refresh_tree();
                self.refresh_active_metadata();
                self.notify(format!("Moved to {}", new_rel.display()));
            }
            Err(err) => {
                self.notify(format!("Move failed: {err}"));
            }
        }
    }

    /// Rename any document by relative path, updating open tabs, SQLite, and the explorer tree.
    pub fn rename_document_at(&mut self, old_rel: PathBuf, new_title: String) -> bool {
        let Some(info) = (self.vault)() else {
            return false;
        };
        match VaultManager::rename_document(&info.root_path, &old_rel, &new_title) {
            Ok(new_rel) => {
                if new_rel != old_rel {
                    let display_title = new_rel
                        .file_stem()
                        .or_else(|| new_rel.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("Untitled")
                        .to_string();

                    if (self.active_note_path)().as_ref() == Some(&old_rel) {
                        self.active_note_path.set(Some(new_rel.clone()));
                    }

                    let mut tabs = (self.open_tabs)();
                    for tab in &mut tabs {
                        if let TabItem::Document { title, rel_path } = tab {
                            if *rel_path == old_rel {
                                *title = display_title.clone();
                                *rel_path = new_rel.clone();
                            }
                        }
                    }
                    self.open_tabs.set(tabs);

                    if let Some(database) = (self.db)() {
                        let _ = database.delete_document(&old_rel);
                        let kind =
                            DocumentKind::from_path(&new_rel).unwrap_or(DocumentKind::Markdown);
                        if !kind.is_binary() {
                            if let Ok(content) = VaultManager::read_note(&info.root_path, &new_rel)
                            {
                                let _ = database.index_document(&new_rel, kind, &content);
                            }
                        } else {
                            let _ = database.index_document(&new_rel, kind, &display_title);
                        }
                    }
                    self.refresh_tree();
                    self.refresh_active_metadata();
                }
                true
            }
            Err(err) => {
                self.notify(format!("Rename failed: {err}"));
                false
            }
        }
    }

    /// Delete a document from disk (prompting first if `confirm_delete` is enabled).
    pub fn delete_document(&mut self, rel_path: PathBuf) {
        if (self.confirm_delete)() {
            self.pending_delete.set(Some(PendingDelete::File(rel_path)));
            return;
        }
        self.delete_document_now(rel_path);
    }

    pub fn delete_document_now(&mut self, rel_path: PathBuf) {
        let Some(info) = (self.vault)() else {
            return;
        };
        if let Err(err) = VaultManager::delete_document(&info.root_path, &rel_path) {
            self.notify(format!("Delete failed: {err}"));
            return;
        }
        let mut tabs = (self.open_tabs)();
        tabs.retain(|t| !matches!(t, TabItem::Document { rel_path: p, .. } if p == &rel_path));
        if tabs.is_empty() {
            tabs.push(TabItem::NewTab);
        }
        let len = tabs.len();
        let active = (self.active_tab_index)().min(len.saturating_sub(1));
        let mut next_idx = active;
        if matches!(tabs.get(next_idx), Some(TabItem::NewTab)) {
            if let Some(doc_idx) = tabs
                .iter()
                .position(|t| matches!(t, TabItem::Document { .. }))
            {
                next_idx = doc_idx;
            }
        }
        self.open_tabs.set(tabs);
        if (self.active_note_path)().as_ref() == Some(&rel_path) {
            self.select_tab(next_idx);
        } else {
            self.normalize_tabs();
        }
        if let Some(database) = (self.db)() {
            let _ = database.delete_document(&rel_path);
        }
        self.refresh_tree();
        self.refresh_active_metadata();
        self.notify(format!("Deleted {}", rel_path.display()));
    }

    /// Delete a folder and its contents from disk (prompting first if `confirm_delete` is enabled).
    pub fn delete_folder(&mut self, rel_path: PathBuf) {
        if (self.confirm_delete)() {
            self.pending_delete.set(Some(PendingDelete::Folder(rel_path)));
            return;
        }
        self.delete_folder_now(rel_path);
    }

    pub fn delete_folder_now(&mut self, rel_path: PathBuf) {
        let Some(info) = (self.vault)() else {
            return;
        };
        if let Err(err) = VaultManager::delete_folder(&info.root_path, &rel_path) {
            self.notify(format!("Delete folder failed: {err}"));
            return;
        }
        let mut tabs = (self.open_tabs)();
        tabs.retain(
            |t| !matches!(t, TabItem::Document { rel_path: p, .. } if p.starts_with(&rel_path)),
        );
        if tabs.is_empty() {
            tabs.push(TabItem::NewTab);
        }
        let len = tabs.len();
        let active_idx = (self.active_tab_index)().min(len.saturating_sub(1));
        let mut next_idx = active_idx;
        if matches!(tabs.get(next_idx), Some(TabItem::NewTab)) {
            if let Some(doc_idx) = tabs
                .iter()
                .position(|t| matches!(t, TabItem::Document { .. }))
            {
                next_idx = doc_idx;
            }
        }
        self.open_tabs.set(tabs);
        if let Some(active) = (self.active_note_path)() {
            if active.starts_with(&rel_path) {
                self.select_tab(next_idx);
            } else {
                self.normalize_tabs();
            }
        } else {
            self.normalize_tabs();
        }
        if let Some(database) = (self.db)() {
            let _ = database.delete_folder_prefix(&rel_path);
        }
        self.refresh_tree();
        self.refresh_active_metadata();
        self.notify(format!("Deleted folder {}", rel_path.display()));
    }

    /// Rename the active document on disk, update tabs, and refresh the left explorer tree.
    /// Set `reindex_db = true` on commit (Enter/blur) to sync SQLite without slowing down live typing.
    pub fn rename_active_document(&mut self, new_title: String, reindex_db: bool) -> bool {
        let (Some(info), Some(old_rel)) = ((self.vault)(), (self.active_note_path)()) else {
            return false;
        };
        match VaultManager::rename_document(&info.root_path, &old_rel, &new_title) {
            Ok(new_rel) => {
                if new_rel != old_rel {
                    let display_title = new_rel
                        .file_stem()
                        .or_else(|| new_rel.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("Untitled")
                        .to_string();

                    self.active_note_path.set(Some(new_rel.clone()));

                    let mut tabs = (self.open_tabs)();
                    for tab in &mut tabs {
                        if let TabItem::Document { title, rel_path } = tab {
                            if *rel_path == old_rel {
                                *title = display_title.clone();
                                *rel_path = new_rel.clone();
                            }
                        }
                    }
                    self.open_tabs.set(tabs);
                    self.refresh_tree();
                }

                if reindex_db {
                    if let Some(database) = (self.db)() {
                        if let Some(cur_rel) = (self.active_note_path)() {
                            if cur_rel != old_rel {
                                let _ = database.delete_document(&old_rel);
                            }
                            let kind = (self.active_doc_kind)();
                            let content = (self.active_note_content)();
                            let _ = database.index_document(&cur_rel, kind, &content);
                        }
                    }
                    self.refresh_active_metadata();
                }
                true
            }
            Err(err) => {
                if reindex_db {
                    self.notify(format!("Rename failed: {err}"));
                }
                false
            }
        }
    }

    /// Immediately create an untitled folder on disk (optionally inside `parent`) and open inline rename.
    pub fn create_untitled_folder(&mut self) -> bool {
        self.create_untitled_folder_in(None)
    }

    pub fn create_untitled_folder_in(&mut self, parent: Option<PathBuf>) -> bool {
        if !self.ensure_workspace() {
            return false;
        }
        let Some(info) = (self.vault)() else {
            return false;
        };
        let base_dir = match &parent {
            Some(p) if !p.as_os_str().is_empty() => info.root_path.join(p),
            _ => info.root_path.clone(),
        };
        let mut candidate = "Untitled folder".to_string();
        let mut counter = 1usize;
        while base_dir.join(&candidate).exists() {
            candidate = format!("Untitled folder {counter}");
            counter += 1;
        }
        match VaultManager::create_folder(&info.root_path, parent.as_deref(), &candidate) {
            Ok(rel_path) => {
                if let Some(p) = parent {
                    self.collapsed_folders.write().remove(&p);
                }
                self.left_sidebar_open.set(false);
                self.left_panel.set(LeftPanel::Explorer);
                self.pending_folder_rename.set(Some(rel_path));
                self.refresh_tree();
                true
            }
            Err(err) => {
                self.notify(format!("Could not create folder: {err}"));
                false
            }
        }
    }

    /// Rename a folder on disk and update any open note/tab paths inside it.
    pub fn rename_folder(&mut self, old_rel: PathBuf, new_name: String) -> bool {
        let Some(info) = (self.vault)() else {
            return false;
        };
        let clean: String = new_name
            .trim()
            .chars()
            .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
            .collect();
        if clean.is_empty() {
            return false;
        }
        let new_rel = match old_rel.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.join(&clean),
            _ => PathBuf::from(&clean),
        };
        if new_rel == old_rel {
            return true;
        }
        let old_full = info.root_path.join(&old_rel);
        let new_full = info.root_path.join(&new_rel);
        if new_full.exists() {
            self.notify(format!("Folder already exists: {clean}"));
            return false;
        }
        if let Err(err) = std::fs::rename(&old_full, &new_full) {
            self.notify(format!("Could not rename folder: {err}"));
            return false;
        }

        if let Some(active) = (self.active_note_path)() {
            if let Ok(rest) = active.strip_prefix(&old_rel) {
                self.active_note_path.set(Some(new_rel.join(rest)));
            }
        }
        let mut tabs = (self.open_tabs)();
        for tab in &mut tabs {
            if let TabItem::Document { rel_path, .. } = tab {
                if let Ok(rest) = rel_path.strip_prefix(&old_rel) {
                    *rel_path = new_rel.join(rest);
                }
            }
        }
        self.open_tabs.set(tabs);

        let mut collapsed = (self.collapsed_folders)();
        if collapsed.remove(&old_rel) {
            collapsed.insert(new_rel);
        }
        self.collapsed_folders.set(collapsed);

        if let Some(database) = (self.db)() {
            let _ = database.rebuild_index(&info.root_path);
            self.vault_stats.set(database.stats().unwrap_or_default());
        }
        self.refresh_tree();
        self.refresh_active_metadata();
        true
    }

    /// Move a note or canvas file into `target_folder` (or vault root if `None`) via drag-and-drop.
    pub fn move_document_to_folder(
        &mut self,
        source_rel: PathBuf,
        target_folder: Option<PathBuf>,
    ) -> bool {
        let Some(info) = (self.vault)() else {
            return false;
        };
        let Some(file_name) = source_rel.file_name().map(|s| s.to_os_string()) else {
            return false;
        };
        let dest_rel = match &target_folder {
            Some(folder) if !folder.as_os_str().is_empty() => folder.join(&file_name),
            _ => PathBuf::from(&file_name),
        };
        if dest_rel == source_rel {
            return false;
        }
        let old_full = info.root_path.join(&source_rel);
        let new_full = info.root_path.join(&dest_rel);
        if !old_full.is_file() {
            return false;
        }
        if new_full.exists() {
            self.notify(format!("{} already exists in target folder", dest_rel.display()));
            return false;
        }
        if let Some(parent) = new_full.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(err) = std::fs::rename(&old_full, &new_full) {
            self.notify(format!("Move failed: {err}"));
            return false;
        }

        if let Some(folder) = target_folder {
            self.collapsed_folders.write().remove(&folder);
        }
        if (self.active_note_path)().as_ref() == Some(&source_rel) {
            self.active_note_path.set(Some(dest_rel.clone()));
        }
        let mut tabs = (self.open_tabs)();
        for tab in &mut tabs {
            if let TabItem::Document { rel_path, .. } = tab {
                if *rel_path == source_rel {
                    *rel_path = dest_rel.clone();
                }
            }
        }
        self.open_tabs.set(tabs);

        if let Some(database) = (self.db)() {
            let _ = database.rebuild_index(&info.root_path);
            self.vault_stats.set(database.stats().unwrap_or_default());
        }
        self.refresh_tree();
        self.refresh_active_metadata();
        true
    }

    /// Return the currently selected user-defined AI provider, if any.
    pub fn active_ai_provider(&self) -> Option<AiProviderConfig> {
        let providers = (self.ai_providers)();
        let active_id = (self.ai_active_provider_id)();
        active_id
            .as_deref()
            .and_then(|id| providers.iter().find(|p| p.id == id).cloned())
            .or_else(|| providers.into_iter().next())
    }

    /// Return the active AI request configuration, if the user has added a provider.
    pub fn active_ai_config(&self) -> Option<AiConfig> {
        self.active_ai_provider().map(|provider| AiConfig {
            provider,
            max_chunks: (self.ai_max_chunks)().clamp(2, 24),
        })
    }

    pub fn set_ai_providers(&mut self, providers: Vec<AiProviderConfig>) {
        if let Ok(json) = serde_json::to_string(&providers) {
            self.save_app_setting("ai_providers", &json);
        }
        let current_active = (self.ai_active_provider_id)();
        let valid_active = current_active
            .filter(|id| providers.iter().any(|p| p.id == *id))
            .or_else(|| providers.first().map(|p| p.id.clone()));
        self.ai_providers.set(providers);
        self.set_active_ai_provider(valid_active);
    }

    pub fn set_active_ai_provider(&mut self, id: Option<String>) {
        self.save_app_setting("ai_active_provider_id", id.as_deref().unwrap_or(""));
        self.ai_active_provider_id.set(id);
    }

    pub fn set_ai_max_chunks(&mut self, chunks: usize) {
        let clamped = chunks.clamp(2, 24);
        self.ai_max_chunks.set(clamped);
        self.save_app_setting("ai_max_chunks", &clamped.to_string());
    }

    /// Interrupt any in-flight AI assistant request immediately.
    pub fn stop_assistant(&mut self) {
        let next_id = (self.assistant_request_id)().wrapping_add(1);
        self.assistant_request_id.set(next_id);
        if let Some(notify) = self.assistant_cancel.write().take() {
            notify.notify_waiters();
        }
        self.assistant_loading.set(false);
    }

    pub fn clear_assistant_chat(&mut self) {
        self.stop_assistant();
        self.assistant_messages.set(Vec::new());
        self.assistant_error.set(None);
    }

    /// Ask the AI assistant a question, using RAG over the current vault scope when a vault is open.
    pub fn ask_assistant(&mut self, raw_prompt: String) {
        let prompt = raw_prompt.trim().to_string();
        if prompt.is_empty() || (self.assistant_loading)() {
            return;
        }
        let vault_opt = (self.vault)();
        let Some(config) = self.active_ai_config() else {
            self.assistant_error.set(Some(
                "No AI provider configured yet. Add one in Settings → AI Assistant.".to_string(),
            ));
            return;
        };
        if let Some(problem) = config.provider.validation_error() {
            self.assistant_error.set(Some(problem));
            return;
        }

        let scope = (self.assistant_scope)();
        let tree = (self.vault_tree)();
        let active_path = (self.active_note_path)();
        let active_content = (self.active_note_content)();
        let db = (self.db)();

        let mut tags_by_path: HashMap<PathBuf, Vec<String>> = HashMap::new();
        let mut links_by_path: HashMap<PathBuf, Vec<String>> = HashMap::new();
        if let Some(ref database) = db {
            if let Ok(notes) = database.list_notes() {
                for note in notes {
                    if let Ok(tags) = database.tags_for(&note.file_path) {
                        if !tags.is_empty() {
                            tags_by_path.insert(note.file_path.clone(), tags);
                        }
                    }
                    if let Ok(links) = database.outgoing_links_for(&note.file_path) {
                        if !links.is_empty() {
                            let targets = links.into_iter().map(|l| l.target_text).collect();
                            links_by_path.insert(note.file_path, targets);
                        }
                    }
                }
            }
        }

        self.assistant_draft.set(String::new());
        self.assistant_error.set(None);
        self.assistant_loading.set(true);

        let req_id = (self.assistant_request_id)().wrapping_add(1);
        self.assistant_request_id.set(req_id);
        let cancel_notify = std::sync::Arc::new(tokio::sync::Notify::new());
        if let Some(prev) = self.assistant_cancel.write().replace(cancel_notify.clone()) {
            prev.notify_waiters();
        }

        let mut history = (self.assistant_messages)();
        history.push(ChatMessage::user(prompt.clone()));
        self.assistant_messages.set(history.clone());

        let mut messages_sig = self.assistant_messages;
        let mut loading_sig = self.assistant_loading;
        let mut error_sig = self.assistant_error;
        let req_id_sig = self.assistant_request_id;
        let mut cancel_sig = self.assistant_cancel;

        spawn(async move {
            let (vault_name, docs) = if let Some(vault) = vault_opt {
                let name = vault.name.clone();
                let docs = tokio::task::spawn_blocking(move || {
                    collect_vault_docs(
                        &vault.root_path,
                        &tree,
                        active_path.as_deref(),
                        &active_content,
                        scope,
                        &tags_by_path,
                        &links_by_path,
                    )
                })
                .await
                .unwrap_or_default();
                (name, docs)
            } else {
                ("Workspace".to_string(), Vec::new())
            };

            if req_id_sig() != req_id {
                return;
            }

            let total_docs = docs.len();
            let (chunks, fallback_citations) = retrieve_context(&docs, &prompt, config.max_chunks);
            let system_prompt = build_rag_prompt(&vault_name, scope, total_docs, &chunks);
            let effective_model = config.provider.effective_model().to_string();
            let provider_name = config.provider.display_name().to_string();

            tokio::select! {
                _ = cancel_notify.notified() => {
                    return;
                }
                result = send_chat_request(&config, &system_prompt, &history) => {
                    if req_id_sig() != req_id {
                        return;
                    }
                    match result {
                        Ok(answer) => {
                            let citations = extract_citations(&answer, &fallback_citations);
                            messages_sig.write().push(ChatMessage::assistant(
                                answer,
                                citations,
                                provider_name,
                                effective_model,
                            ));
                        }
                        Err(err) => {
                            error_sig.set(Some(err.to_string()));
                        }
                    }
                    cancel_sig.set(None);
                    loading_sig.set(false);
                }
            }
        });
    }

    /// Save an assistant answer as a new Markdown note inside the active vault.
    pub fn save_assistant_reply_as_note(&mut self, content: String) {
        let Some(info) = (self.vault)() else {
            return;
        };
        let (y, m, d) = current_utc_ymd();
        let base_title = format!("AI Summary {y:04}-{m:02}-{d:02}");
        let folder = {
            let raw = (self.new_note_folder)().trim().to_string();
            if raw.is_empty() {
                None
            } else {
                Some(PathBuf::from(raw))
            }
        };

        let mut candidate = base_title.clone();
        let mut counter = 2usize;
        let rel_path = loop {
            match VaultManager::create_note(&info.root_path, folder.as_deref(), &candidate) {
                Ok(p) => break Some(p),
                Err(_) if counter <= 50 => {
                    candidate = format!("{base_title} {counter}");
                    counter += 1;
                }
                Err(err) => {
                    self.notify(format!("Could not save note: {err}"));
                    break None;
                }
            }
        };

        if let Some(rel) = rel_path {
            let full_content = format!("# {candidate}\n\n{content}\n");
            let _ = VaultManager::save_note(&info.root_path, &rel, &full_content);
            if let Some(database) = (self.db)() {
                let _ = database.rebuild_index(&info.root_path);
                self.vault_stats.set(database.stats().unwrap_or_default());
            }
            self.refresh_tree();
            self.open_note(rel);
            self.notify(format!("Saved reply as {candidate}"));
        }
    }
}

fn installed_app_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local_app_data).join("Orynthia");
    }
    #[cfg(not(target_os = "windows"))]
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("orynthia");
    } else if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local").join("share").join("orynthia");
    }
    PathBuf::from("data")
}

/// Single reusable WebView2 data directory (`%LOCALAPPDATA%\Orynthia\WebView2`) so launches and secondary windows don't create extra folders in LocalAppData.
pub fn webview_data_dir() -> PathBuf {
    let dir = installed_app_data_dir().join("WebView2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn open_app_settings_db() -> Option<VaultDatabase> {
    if cfg!(debug_assertions) {
        let manifest_db = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("orynthia_app.json");
        return VaultDatabase::open_at(&manifest_db).ok();
    }
    let dir = installed_app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let target_db = dir.join("orynthia_app.json");
    if !target_db.exists() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(exe_dir) = exe.parent() {
                let bundled_db = exe_dir.join("data").join("orynthia_app.json");
                if bundled_db.is_file() {
                    let _ = std::fs::copy(&bundled_db, &target_db);
                }
            }
        }
    }
    VaultDatabase::open_at(&target_db).ok()
}

fn current_utc_ymd() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m, d)
}
