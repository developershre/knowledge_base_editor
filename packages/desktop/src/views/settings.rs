use dioxus::desktop::{use_window, DesktopContext, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use mindvault_core::{AiProviderConfig, ApiProtocol, VaultInfo};
use mindvault_storage::{VaultDatabase, VaultStats};
use tokio::sync::mpsc::UnboundedSender;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuShortcut,
    ContextMenuTrigger,
};
use ui::components::ui::dropdown::{
    Dropdown, DropdownContent, DropdownItem, DropdownTrigger, OverlayAlign, OverlaySide,
};
use ui::components::ui::input::Input;
use ui::components::ui::kbd::Kbd;
use ui::components::ui::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarTrigger,
};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::components::ui::switch::Switch;
use ui::icons::{
    CheckIcon, ChevronDownIcon, CommandIcon, CopyIcon, FilePlusIcon, FolderOpenIcon, GridIcon,
    InfoIcon, LinkIcon, NetworkIcon, PanelLeftIcon, RestoreIcon, SearchIcon, SettingsIcon,
    SparklesIcon, SunIcon, TagIcon,
};

use crate::components::titlebar::WindowCaptionControls;
use crate::i18n::{strings, AppLanguage};
use crate::state::{EditorMode, SettingsEvent, WorkspaceState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    General,
    Appearance,
    Interface,
    Editor,
    FilesAndLinks,
    Hotkeys,
    Assistant,
    Performance,
    CorePlugins,
    About,
    // Core plugins
    PluginBacklinks,
    PluginCanvas,
    PluginCommandPalette,
    PluginDailyNotes,
    PluginFileRecovery,
    PluginQuickSwitcher,
    PluginTemplates,
}

impl SettingsSection {
    const OPTIONS: [Self; 10] = [
        Self::General,
        Self::Appearance,
        Self::Interface,
        Self::Editor,
        Self::FilesAndLinks,
        Self::Hotkeys,
        Self::Assistant,
        Self::Performance,
        Self::CorePlugins,
        Self::About,
    ];

    const CORE_PLUGINS: [Self; 7] = [
        Self::PluginBacklinks,
        Self::PluginCanvas,
        Self::PluginCommandPalette,
        Self::PluginDailyNotes,
        Self::PluginFileRecovery,
        Self::PluginQuickSwitcher,
        Self::PluginTemplates,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Interface => "Interface",
            Self::Editor => "Editor",
            Self::FilesAndLinks => "Files and links",
            Self::Hotkeys => "Hotkeys",
            Self::Assistant => "AI Assistant",
            Self::Performance => "Performance",
            Self::CorePlugins => "Core plugins",
            Self::About => "About",
            Self::PluginBacklinks => "Backlinks",
            Self::PluginCanvas => "Canvas",
            Self::PluginCommandPalette => "Command palette",
            Self::PluginDailyNotes => "Daily notes",
            Self::PluginFileRecovery => "File recovery",
            Self::PluginQuickSwitcher => "Quick switcher",
            Self::PluginTemplates => "Templates",
        }
    }
}

#[derive(Props, Clone)]
pub struct SettingsWindowProps {
    pub initial_dark: bool,
    pub initial_left_open: bool,
    pub initial_right_open: bool,
    pub initial_editor_mode: EditorMode,
    pub initial_font_size: u32,
    pub initial_line_width: u32,
    pub initial_search_limit: usize,
    pub initial_show_hint: bool,
    pub initial_auto_reopen: bool,
    pub initial_hw_accel: bool,
    pub initial_language: AppLanguage,
    pub vault: Option<VaultInfo>,
    pub stats: VaultStats,
    pub app_db: Option<VaultDatabase>,
    pub tx: UnboundedSender<SettingsEvent>,
}

impl PartialEq for SettingsWindowProps {
    fn eq(&self, other: &Self) -> bool {
        self.initial_dark == other.initial_dark
            && self.initial_left_open == other.initial_left_open
            && self.initial_right_open == other.initial_right_open
            && self.initial_editor_mode == other.initial_editor_mode
            && self.initial_font_size == other.initial_font_size
            && self.initial_line_width == other.initial_line_width
            && self.initial_search_limit == other.initial_search_limit
            && self.initial_show_hint == other.initial_show_hint
            && self.initial_auto_reopen == other.initial_auto_reopen
            && self.initial_hw_accel == other.initial_hw_accel
            && self.initial_language == other.initial_language
            && self.vault == other.vault
            && self.stats == other.stats
    }
}

thread_local! {
    static SETTINGS_WINDOW: std::cell::RefCell<Option<DesktopContext>> =
        const { std::cell::RefCell::new(None) };
}

/// Open the Obsidian-style Settings window as a separate native desktop window (reusing if already open).
pub fn open_settings_window(state: &WorkspaceState, window: &DesktopContext) {
    let existing = SETTINGS_WINDOW.with(|slot| slot.borrow().clone());
    if let Some(win) = existing {
        win.set_minimized(false);
        win.set_focus();
        return;
    }
    let Some(tx) = (state.settings_tx)() else {
        return;
    };
    let vault = (state.vault)();
    let vault_title = vault
        .as_ref()
        .map(|v| format!("Settings - {} - Orynthia", v.name))
        .unwrap_or_else(|| "Settings - Orynthia".to_string());

    let props = SettingsWindowProps {
        initial_dark: (state.dark_mode)(),
        initial_left_open: (state.left_sidebar_open)(),
        initial_right_open: (state.right_sidebar_open)(),
        initial_editor_mode: (state.editor_mode)(),
        initial_font_size: (state.editor_font_size)(),
        initial_line_width: (state.editor_line_width)(),
        initial_search_limit: (state.search_limit)(),
        initial_show_hint: (state.show_inline_hint)(),
        initial_auto_reopen: (state.auto_reopen_vault)(),
        initial_hw_accel: (state.hardware_acceleration)(),
        initial_language: (state.language)(),
        vault,
        stats: (state.vault_stats)(),
        app_db: (state.app_db)(),
        tx,
    };

    let wb = crate::with_centered_window_bounds(
        WindowBuilder::new()
            .with_title(vault_title)
            .with_decorations(false)
            .with_min_inner_size(LogicalSize::new(680.0, 480.0)),
        window,
        920.0,
        680.0,
    );
    let cfg = crate::desktop_window_config(wb, (state.hardware_acceleration)());

    window.new_window(VirtualDom::new_with_props(SettingsWindow, props), cfg);
}

/// Standalone Obsidian-style Settings window root component.
#[component]
pub fn SettingsWindow(props: SettingsWindowProps) -> Element {
    let mut section = use_signal(|| SettingsSection::General);
    let mut search = use_signal(String::new);
    let mut dark = use_signal(|| props.initial_dark);
    let mut left_open = use_signal(|| props.initial_left_open);
    let mut right_open = use_signal(|| props.initial_right_open);
    let mut editor_mode = use_signal(|| props.initial_editor_mode);
    let mut font_size = use_signal(|| props.initial_font_size);
    let mut line_width = use_signal(|| props.initial_line_width);
    let mut search_limit = use_signal(|| props.initial_search_limit);
    let mut show_hint = use_signal(|| props.initial_show_hint);
    let mut auto_reopen = use_signal(|| props.initial_auto_reopen);
    let mut hw_accel = use_signal(|| props.initial_hw_accel);
    let mut language = use_signal(|| props.initial_language);
    let mut gpu_renderer = use_signal(|| "Detecting GPU...".to_string());
    let mut status_note = use_signal(|| None::<String>);
    let mut hotkey_query = use_signal(String::new);

    let read_str = |key: &str, default: &str| -> String {
        props
            .app_db
            .as_ref()
            .and_then(|d| d.get_setting(key).ok().flatten())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| default.to_string())
    };
    let read_bool = |key: &str, default: bool| -> bool {
        props
            .app_db
            .as_ref()
            .and_then(|d| d.get_setting(key).ok().flatten())
            .map(|v| v != "false")
            .unwrap_or(default)
    };

    let mut new_note_folder = use_signal(|| read_str("new_note_folder", ""));
    let mut attachment_folder = use_signal(|| read_str("attachment_folder", "Attachments"));
    let mut confirm_delete = use_signal(|| read_bool("confirm_delete", false));
    let mut daily_folder = use_signal(|| read_str("daily_notes_folder", "Daily"));
    let mut daily_format = use_signal(|| read_str("daily_notes_format", "YYYY-MM-DD"));
    let mut templates_folder = use_signal(|| read_str("templates_folder", "Templates"));

    let mut plug_backlinks = use_signal(|| read_bool("plugin_backlinks", true));
    let mut plug_canvas = use_signal(|| read_bool("plugin_canvas", true));
    let mut plug_cmd = use_signal(|| read_bool("plugin_command_palette", true));
    let mut plug_daily = use_signal(|| read_bool("plugin_daily_notes", true));
    let mut plug_recovery = use_signal(|| read_bool("plugin_file_recovery", true));
    let mut plug_switcher = use_signal(|| read_bool("plugin_quick_switcher", true));
    let mut plug_templates = use_signal(|| read_bool("plugin_templates", true));

    let init_providers: Vec<AiProviderConfig> = props
        .app_db
        .as_ref()
        .and_then(|d| d.get_setting("ai_providers").ok().flatten())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    let init_active_id: Option<String> = props
        .app_db
        .as_ref()
        .and_then(|d| d.get_setting("ai_active_provider_id").ok().flatten())
        .filter(|id| !id.is_empty() && init_providers.iter().any(|p| p.id == *id))
        .or_else(|| init_providers.first().map(|p| p.id.clone()));

    let mut ai_providers = use_signal(|| init_providers);
    let mut ai_active_id = use_signal(|| init_active_id);
    let mut ai_form_open = use_signal(|| false);
    let mut ai_editing_id = use_signal(|| Option::<String>::None);
    let mut ai_form_name = use_signal(String::new);
    let mut ai_form_protocol = use_signal(ApiProtocol::default);
    let mut ai_form_base_url = use_signal(String::new);
    let mut ai_form_model = use_signal(String::new);
    let mut ai_form_api_key = use_signal(String::new);
    let mut ai_form_requires_key = use_signal(|| true);
    let mut ai_form_error = use_signal(|| Option::<String>::None);
    let mut ai_max_chunks = use_signal(|| {
        props
            .app_db
            .as_ref()
            .and_then(|d| d.get_setting("ai_max_chunks").ok().flatten())
            .and_then(|v| v.parse::<usize>().ok())
            .map(|n| n.clamp(2, 24))
            .unwrap_or(8)
    });

    let win_center = use_window();
    let did_center = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    if !did_center.get() {
        did_center.set(true);
        let win_reg = win_center.clone();
        SETTINGS_WINDOW.with(|slot| {
            *slot.borrow_mut() = Some(win_reg);
        });
        crate::schedule_center_window(win_center, 920.0, 680.0);
    }
    use_drop(move || {
        SETTINGS_WINDOW.with(|slot| {
            *slot.borrow_mut() = None;
        });
    });

    use_effect(move || {
        let mut eval = document::eval(
            r#"
            const c = document.createElement("canvas");
            const gl = c.getContext("webgl2") || c.getContext("webgl");
            if (!gl) { dioxus.send("Software (WebGL unavailable)"); return; }
            const ext = gl.getExtension("WEBGL_debug_renderer_info");
            const r = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
            dioxus.send(String(r || "Hardware GPU"));
            "#,
        );
        spawn(async move {
            if let Ok(info) = eval.recv::<String>().await {
                gpu_renderer.set(info);
            }
        });
    });

    let query = search().to_lowercase();
    let filtered_options: Vec<SettingsSection> = SettingsSection::OPTIONS
        .into_iter()
        .filter(|s| query.is_empty() || s.label().to_lowercase().contains(&query))
        .collect();
    let filtered_plugins: Vec<SettingsSection> = SettingsSection::CORE_PLUGINS
        .into_iter()
        .filter(|s| query.is_empty() || s.label().to_lowercase().contains(&query))
        .collect();

    let window = use_window();
    let win_drag = window.clone();
    let win_dbl = window.clone();
    let win_min = window.clone();
    let win_max = window.clone();
    let win_close = window.clone();
    let win_close_ctx = window.clone();
    let win_esc = window.clone();
    let win_devtools = window.clone();
    let window_title = props
        .vault
        .as_ref()
        .map(|v| format!("Settings — {}", v.name))
        .unwrap_or_else(|| "Settings".to_string());

    let tx_dark = props.tx.clone();
    let db_dark = props.app_db.clone();
    let tx_dark_menu = props.tx.clone();
    let db_dark_menu = props.app_db.clone();
    let tx_dark_ctx = props.tx.clone();
    let db_dark_ctx = props.app_db.clone();
    let tx_left = props.tx.clone();
    let tx_right = props.tx.clone();
    let tx_mode_h = props.tx.clone();
    let tx_mode_s = props.tx.clone();
    let tx_mode_src = props.tx.clone();
    let tx_hint = props.tx.clone();
    let tx_reopen = props.tx.clone();
    let tx_hw = props.tx.clone();
    let tx_rebuild = props.tx.clone();
    let tx_rebuild_ctx = props.tx.clone();
    let tx_optimize = props.tx.clone();
    let tx_optimize_ctx = props.tx.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: crate::MAIN_CSS }

        div {
            tabindex: 0,
            class: if dark() {
                "dark h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none border border-border"
            } else {
                "h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none border border-border"
            },
            onkeydown: move |e: KeyboardEvent| {
                if crate::is_devtools_shortcut(&e) {
                    e.prevent_default();
                    crate::toggle_devtools(&win_devtools);
                    return;
                }
                if e.key() == Key::Escape {
                    win_esc.close();
                }
            },

            // Custom Frameless Titlebar & Windows Menu for Settings Window
            header { class: "h-9 w-full shrink-0 bg-muted/40 border-b border-border flex items-center justify-between select-none z-40",
                div { class: "flex items-center gap-2 pl-2.5",
                    img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-4 w-4 rounded-sm" }
                    span { class: "text-xs font-semibold text-foreground", "{window_title}" }

                    Menubar { class: "h-7 border-none bg-transparent p-0 gap-0.5 shadow-none ml-1",
                        MenubarMenu {
                            value: "window",
                            MenubarTrigger { class: "h-6 px-2 text-xs font-normal text-foreground/85 hover:bg-accent/80",
                                "Window"
                            }
                            MenubarContent { class: "min-w-44",
                                MenubarItem {
                                    onclick: move |_| win_min.set_minimized(true),
                                    "Minimize"
                                }
                                MenubarItem {
                                    onclick: move |_| {
                                        let next = !win_max.is_maximized();
                                        win_max.set_maximized(next);
                                    },
                                    "Toggle Maximize"
                                }
                                MenubarSeparator {}
                                MenubarItem {
                                    destructive: true,
                                    onclick: move |_| win_close.close(),
                                    "Close Settings"
                                    MenubarShortcut { "Esc" }
                                }
                            }
                        }
                        MenubarMenu {
                            value: "view",
                            MenubarTrigger { class: "h-6 px-2 text-xs font-normal text-foreground/85 hover:bg-accent/80",
                                "View"
                            }
                            MenubarContent { class: "min-w-44",
                                MenubarItem {
                                    onclick: move |_| {
                                        let next = !dark();
                                        dark.set(next);
                                        if let Some(ref db) = db_dark_menu {
                                            let _ = db.set_setting("dark_mode", if next { "true" } else { "false" });
                                        }
                                        let _ = tx_dark_menu.send(SettingsEvent::DarkMode(next));
                                    },
                                    if dark() { "Switch to Light Theme" } else { "Switch to Dark Theme" }
                                }
                            }
                        }
                    }
                }

                // Draggable titlebar space
                div {
                    class: "flex-1 h-full cursor-default",
                    onmousedown: move |_| {
                        win_drag.drag();
                    },
                    ondoubleclick: move |_| {
                        let next = !win_dbl.is_maximized();
                        win_dbl.set_maximized(next);
                    },
                }

                WindowCaptionControls {}
            }

            ContextMenu {
                ContextMenuTrigger { class: "flex-1 flex min-h-0 overflow-hidden",
                    // Left Settings Navigation Sidebar
                aside { class: "w-56 shrink-0 border-r border-sidebar-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0",
                    div { class: "p-3 border-b border-sidebar-border",
                        Input {
                            value: search(),
                            placeholder: "Search settings...",
                            class: "h-8 text-xs bg-background rounded-lg",
                            on_value_change: move |v| search.set(v),
                        }
                    }

                    ScrollArea {
                        orientation: ScrollAreaOrientation::Vertical,
                        class: "flex-1 min-h-0",
                        ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-2 space-y-1",
                            if !filtered_options.is_empty() {
                                div { class: "px-2.5 py-1 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground",
                                    "Options"
                                }
                                for item in filtered_options {
                                    {
                                        let is_active = section() == item;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_active {
                                                    "w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-sidebar-accent text-sidebar-accent-foreground"
                                                } else {
                                                    "w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-xs text-sidebar-foreground/85 hover:bg-sidebar-accent/60"
                                                },
                                                onclick: move |_| section.set(item),
                                                {section_icon(item)}
                                                span { "{item.label()}" }
                                            }
                                        }
                                    }
                                }
                            }

                            if !filtered_plugins.is_empty() {
                                div { class: "px-2.5 pt-3 pb-1 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground",
                                    "Core plugins"
                                }
                                for item in filtered_plugins {
                                    {
                                        let is_active = section() == item;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_active {
                                                    "w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-sidebar-accent text-sidebar-accent-foreground"
                                                } else {
                                                    "w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-xs text-sidebar-foreground/85 hover:bg-sidebar-accent/60"
                                                },
                                                onclick: move |_| section.set(item),
                                                {section_icon(item)}
                                                span { "{item.label()}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Right Settings Content Area
                main { class: "flex-1 flex flex-col min-w-0 min-h-0 bg-background",
                    ScrollArea {
                        orientation: ScrollAreaOrientation::Vertical,
                        class: "flex-1 min-h-0",
                        ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-8",
                            div { class: "max-w-2xl mx-auto space-y-5",
                                h1 { class: "text-lg font-semibold tracking-tight",
                                    "{section().label()}"
                                }

                                match section() {
                                    SettingsSection::General => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Orynthia Version {crate::APP_VERSION}" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Rust · Dioxus 0.7 · Tailwind CSS v4 · .oryntia JSON"
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Secondary, "Desktop" }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium",
                                                        "{strings(language()).language}"
                                                    }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "{strings(language()).language_desc}"
                                                    }
                                                }
                                                Dropdown {
                                                    DropdownTrigger {
                                                        class: "h-8 min-w-36 rounded-md border border-border bg-background px-3 text-xs text-foreground flex items-center justify-between gap-2 hover:bg-accent/50 transition-colors cursor-pointer outline-none focus:ring-1 focus:ring-primary",
                                                        span { "{language().label()}" }
                                                        ChevronDownIcon { size: 14, class: "text-muted-foreground" }
                                                    }
                                                    DropdownContent {
                                                        side: OverlaySide::Bottom,
                                                        align: OverlayAlign::End,
                                                        class: "w-48 max-h-64 overflow-y-auto",
                                                        for lang in AppLanguage::ALL {
                                                            DropdownItem {
                                                                class: "text-xs flex items-center justify-between cursor-pointer",
                                                                onclick: {
                                                                    let tx_lang = props.tx.clone();
                                                                    move |_| {
                                                                        language.set(lang);
                                                                        let _ = tx_lang.send(SettingsEvent::Language(lang));
                                                                    }
                                                                },
                                                                span { "{lang.label()}" }
                                                                if language() == lang {
                                                                    CheckIcon { size: 13, class: "text-primary" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "App JSON Store" }
                                                    div { class: "text-xs text-muted-foreground font-mono",
                                                        "data/orynthia_app.json"
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Outline, "JSON" }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Vault Index" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        if let Some(v) = &props.vault {
                                                            "{v.name}: {props.stats.notes_count} notes · {props.stats.links_count} links · {props.stats.tags_count} tags"
                                                        } else {
                                                            "No vault currently opened."
                                                        }
                                                    }
                                                    if let Some(msg) = status_note() {
                                                        div { class: "text-xs text-primary pt-1", "{msg}" }
                                                    }
                                                }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    class: "text-xs",
                                                    disabled: props.vault.is_none(),
                                                    onclick: move |_| {
                                                        let _ = tx_rebuild.send(SettingsEvent::RebuildIndex);
                                                        status_note.set(Some("Index rebuild triggered.".to_string()));
                                                    },
                                                    "Rebuild Index"
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Appearance => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Dark Theme" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Use dark color palette across Orynthia windows."
                                                    }
                                                }
                                                Switch {
                                                    checked: dark(),
                                                    on_checked_change: move |next: bool| {
                                                        dark.set(next);
                                                        if let Some(ref db) = db_dark {
                                                            let _ = db.set_setting("dark_mode", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_dark.send(SettingsEvent::DarkMode(next));
                                                    },
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Editor Font Size" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Base text size for document preview and source editor."
                                                    }
                                                }
                                                div { class: "flex items-center gap-1",
                                                    for sz in [13u32, 14, 15, 16, 18] {
                                                        {
                                                            let tx_sz = props.tx.clone();
                                                            rsx! {
                                                                Button {
                                                                    variant: if font_size() == sz { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                                    size: ButtonSize::Sm,
                                                                    class: "h-7 px-2 text-xs",
                                                                    onclick: move |_| {
                                                                        font_size.set(sz);
                                                                        let _ = tx_sz.send(SettingsEvent::EditorFontSize(sz));
                                                                    },
                                                                    "{sz}px"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Readable Line Width" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Constrain document reading column width for focus."
                                                    }
                                                }
                                                div { class: "flex items-center gap-1",
                                                    for (label, w) in [("Narrow", 600u32), ("Default", 672), ("Wide", 840), ("Full", 0)] {
                                                        {
                                                            let tx_w = props.tx.clone();
                                                            rsx! {
                                                                Button {
                                                                    variant: if line_width() == w { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                                    size: ButtonSize::Sm,
                                                                    class: "h-7 px-2 text-xs",
                                                                    onclick: move |_| {
                                                                        line_width.set(w);
                                                                        let _ = tx_w.send(SettingsEvent::EditorLineWidth(w));
                                                                    },
                                                                    "{label}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Interface => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Left Sidebar" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Show vault explorer, search, and tags panel."
                                                    }
                                                }
                                                Switch {
                                                    checked: left_open(),
                                                    on_checked_change: move |next: bool| {
                                                        left_open.set(next);
                                                        let _ = tx_left.send(SettingsEvent::LeftSidebar(next));
                                                    },
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Right Panel" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Show backlinks, outgoing links, properties, and outline."
                                                    }
                                                }
                                                Switch {
                                                    checked: right_open(),
                                                    on_checked_change: move |next: bool| {
                                                        right_open.set(next);
                                                        let _ = tx_right.send(SettingsEvent::RightSidebar(next));
                                                    },
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Editor => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Default Editing Mode" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Choose how documents open in the workspace."
                                                    }
                                                }
                                                div { class: "flex items-center gap-1",
                                                    Button {
                                                        variant: if editor_mode() == EditorMode::Hybrid { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                        size: ButtonSize::Sm,
                                                        class: "h-7 text-xs",
                                                        onclick: move |_| {
                                                            editor_mode.set(EditorMode::Hybrid);
                                                            let _ = tx_mode_h.send(SettingsEvent::EditorMode(EditorMode::Hybrid));
                                                        },
                                                        "Preview"
                                                    }
                                                    Button {
                                                        variant: if editor_mode() == EditorMode::Split { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                        size: ButtonSize::Sm,
                                                        class: "h-7 text-xs",
                                                        onclick: move |_| {
                                                            editor_mode.set(EditorMode::Split);
                                                            let _ = tx_mode_s.send(SettingsEvent::EditorMode(EditorMode::Split));
                                                        },
                                                        "Split"
                                                    }
                                                    Button {
                                                        variant: if editor_mode() == EditorMode::Source { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                        size: ButtonSize::Sm,
                                                        class: "h-7 text-xs",
                                                        onclick: move |_| {
                                                            editor_mode.set(EditorMode::Source);
                                                            let _ = tx_mode_src.send(SettingsEvent::EditorMode(EditorMode::Source));
                                                        },
                                                        "Source"
                                                    }
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Show Inline Editing Hint" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Display the click-to-edit block hint above preview documents."
                                                    }
                                                }
                                                Switch {
                                                    checked: show_hint(),
                                                    on_checked_change: move |next: bool| {
                                                        show_hint.set(next);
                                                        let _ = tx_hint.send(SettingsEvent::ShowInlineHint(next));
                                                    },
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Performance => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5 min-w-0",
                                                    div { class: "text-sm font-medium", "Hardware Acceleration (GPU)" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Use GPU rasterization, compositor layers, and hardware canvas (restart required)."
                                                    }
                                                    div { class: "text-[11px] text-primary/90 font-mono truncate pt-0.5",
                                                        "Renderer: {gpu_renderer()}"
                                                    }
                                                }
                                                Switch {
                                                    checked: hw_accel(),
                                                    on_checked_change: move |next: bool| {
                                                        hw_accel.set(next);
                                                        let _ = tx_hw.send(SettingsEvent::HardwareAcceleration(next));
                                                        status_note.set(Some(
                                                            if next {
                                                                "GPU acceleration enabled. Restart Orynthia to apply."
                                                            } else {
                                                                "GPU acceleration disabled (software mode). Restart Orynthia to apply."
                                                            }
                                                            .to_string(),
                                                        ));
                                                    },
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", ".oryntia JSON Index" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "WAL mode, NORMAL sync, 16 MB page cache, and hash-based incremental indexing."
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Secondary, "Active" }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Search Result Limit" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Maximum FTS5 search hits returned per query."
                                                    }
                                                }
                                                div { class: "flex items-center gap-1",
                                                    for lim in [20usize, 50, 100, 200] {
                                                        {
                                                            let tx_lim = props.tx.clone();
                                                            rsx! {
                                                                Button {
                                                                    variant: if search_limit() == lim { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                                    size: ButtonSize::Sm,
                                                                    class: "h-7 px-2 text-xs",
                                                                    onclick: move |_| {
                                                                        search_limit.set(lim);
                                                                        let _ = tx_lim.send(SettingsEvent::SearchLimit(lim));
                                                                    },
                                                                    "{lim}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Optimize & Compact Databases" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Compact and rewrite .oryntia/index.json and settings.json."
                                                    }
                                                    if let Some(msg) = status_note() {
                                                        div { class: "text-xs text-primary pt-1", "{msg}" }
                                                    }
                                                }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    class: "text-xs",
                                                    onclick: move |_| {
                                                        let _ = tx_optimize.send(SettingsEvent::OptimizeDb);
                                                        status_note.set(Some("Databases optimized & compacted.".to_string()));
                                                    },
                                                    "Optimize Now"
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::FilesAndLinks => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Auto-Reopen Last Vault" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Automatically open your last workspace folder on startup."
                                                    }
                                                }
                                                Switch {
                                                    checked: auto_reopen(),
                                                    on_checked_change: move |next: bool| {
                                                        auto_reopen.set(next);
                                                        let _ = tx_reopen.send(SettingsEvent::AutoReopenVault(next));
                                                    },
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5 min-w-0",
                                                    div { class: "text-sm font-medium", "Active Vault Folder" }
                                                    div { class: "text-xs text-muted-foreground truncate",
                                                        if let Some(v) = &props.vault {
                                                            "{v.root_path.display()}"
                                                        } else {
                                                            "No vault opened"
                                                        }
                                                    }
                                                }
                                            }

                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Default location for new notes" }
                                                    div { class: "text-xs text-muted-foreground", "Leave empty for vault root, or enter a folder (e.g. Notes)." }
                                                }
                                                Input {
                                                    value: new_note_folder(),
                                                    placeholder: "Vault root",
                                                    class: "h-8 w-44 text-xs",
                                                    on_value_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |v: String| {
                                                            new_note_folder.set(v.clone());
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("new_note_folder", &v);
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::NewNoteFolder(v));
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Default attachment folder" }
                                                    div { class: "text-xs text-muted-foreground", "Folder for images, PDFs, and media files." }
                                                }
                                                Input {
                                                    value: attachment_folder(),
                                                    placeholder: "Attachments",
                                                    class: "h-8 w-44 text-xs",
                                                    on_value_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |v: String| {
                                                            attachment_folder.set(v.clone());
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("attachment_folder", &v);
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::AttachmentFolder(v));
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Confirm file deletion" }
                                                    div { class: "text-xs text-muted-foreground", "Prompt before permanently deleting notes or folders." }
                                                }
                                                Switch {
                                                    checked: confirm_delete(),
                                                    on_checked_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |next| {
                                                            confirm_delete.set(next);
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("confirm_delete", if next { "true" } else { "false" });
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::ConfirmDelete(next));
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Supported Formats" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Markdown (.md), Canvas (.canvas), YAML (.yaml/.yml), TXT, PDF, and Media."
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Outline, "Local-first" }
                                            }
                                        }
                                    },
                                    SettingsSection::Hotkeys => {
                                        let hq = hotkey_query().trim().to_ascii_lowercase();
                                        let hotkeys: Vec<(&'static str, &'static str)> = vec![
                                            ("New note", "Ctrl + N"),
                                            ("New folder (inline in sidebar)", "Ctrl + Shift + N"),
                                            ("New tab", "Ctrl + T"),
                                            ("Switch to tab 1–9", "Ctrl + 1..9"),
                                            ("Next tab", "Ctrl + Tab"),
                                            ("Previous tab", "Ctrl + Shift + Tab"),
                                            ("Close current tab", "Ctrl + W"),
                                            ("Save active note", "Ctrl + S"),
                                            ("Navigate back", "Alt + Left"),
                                            ("Navigate forward", "Alt + Right"),
                                            ("Search vault / Quick switcher", "Ctrl + O"),
                                            ("Global search", "Ctrl + Shift + F"),
                                            ("Find in current note", "Ctrl + F"),
                                            ("Command palette", "Ctrl + P"),
                                            ("Toggle Reading / Source mode", "Ctrl + E"),
                                            ("Toggle Knowledge Graph", "Ctrl + G"),
                                            ("Toggle Left Sidebar", "Ctrl + \\"),
                                            ("Toggle Right Sidebar", "Ctrl + Shift + \\"),
                                            ("Open Settings window", "Ctrl + ,"),
                                            ("Commit inline block edit", "Ctrl + Enter"),
                                            ("Close overlay / modal", "Esc"),
                                        ];
                                        let filtered_hk: Vec<_> = hotkeys
                                            .into_iter()
                                            .filter(|(label, keys)| {
                                                hq.is_empty()
                                                    || label.to_ascii_lowercase().contains(&hq)
                                                    || keys.to_ascii_lowercase().contains(&hq)
                                            })
                                            .collect();
                                        rsx! {
                                            div { class: "space-y-3",
                                                Input {
                                                    value: hotkey_query(),
                                                    placeholder: "Filter hotkeys...",
                                                    class: "h-8 text-xs",
                                                    on_value_change: move |v| hotkey_query.set(v),
                                                }
                                                div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70 text-xs",
                                                    for (label, keys) in filtered_hk {
                                                        HotkeyRow { label, keys }
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::CorePlugins => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            CorePluginToggleRow {
                                                name: "Backlinks",
                                                desc: "Show incoming and outgoing note links in the right sidebar.",
                                                enabled: plug_backlinks(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_backlinks.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_backlinks", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginBacklinks(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginBacklinks),
                                            }
                                            CorePluginToggleRow {
                                                name: "Canvas",
                                                desc: "Infinite vector whiteboard for shapes, text cards, images, and connectors.",
                                                enabled: plug_canvas(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_canvas.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_canvas", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginCanvas(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginCanvas),
                                            }
                                            CorePluginToggleRow {
                                                name: "Command palette",
                                                desc: "Quick keyboard access to app actions via Ctrl + P.",
                                                enabled: plug_cmd(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_cmd.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_command_palette", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginCommandPalette(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginCommandPalette),
                                            }
                                            CorePluginToggleRow {
                                                name: "Daily notes",
                                                desc: "Configure folder and date format for daily journal notes.",
                                                enabled: plug_daily(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_daily.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_daily_notes", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginDailyNotes(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginDailyNotes),
                                            }
                                            CorePluginToggleRow {
                                                name: "File recovery",
                                                desc: "Automatic debounced autosave and local vault index recovery.",
                                                enabled: plug_recovery(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_recovery.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_file_recovery", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginFileRecovery(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginFileRecovery),
                                            }
                                            CorePluginToggleRow {
                                                name: "Quick switcher",
                                                desc: "Fast vault-wide note and tag lookup.",
                                                enabled: plug_switcher(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_switcher.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_quick_switcher", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginQuickSwitcher(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginQuickSwitcher),
                                            }
                                            CorePluginToggleRow {
                                                name: "Templates",
                                                desc: "Store reusable Markdown note templates in a dedicated vault folder.",
                                                enabled: plug_templates(),
                                                on_toggle: {
                                                    let db_p = props.app_db.clone();
                                                    let tx_p = props.tx.clone();
                                                    move |next| {
                                                        plug_templates.set(next);
                                                        if let Some(ref db) = db_p {
                                                            let _ = db.set_setting("plugin_templates", if next { "true" } else { "false" });
                                                        }
                                                        let _ = tx_p.send(SettingsEvent::PluginTemplates(next));
                                                    }
                                                },
                                                on_open: move |_| section.set(SettingsSection::PluginTemplates),
                                            }
                                        }
                                    },
                                    SettingsSection::PluginBacklinks => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Enable Backlinks" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Track incoming [[WikiLinks]] and display them in the right sidebar."
                                                    }
                                                }
                                                Switch {
                                                    checked: plug_backlinks(),
                                                    on_checked_change: {
                                                        let db_p = props.app_db.clone();
                                                        move |next| {
                                                            plug_backlinks.set(next);
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("plugin_backlinks", if next { "true" } else { "false" });
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Indexed Links in Vault" }
                                                    div { class: "text-xs text-muted-foreground", "Total resolved relationships in .oryntia/index.json" }
                                                }
                                                Badge { variant: BadgeVariant::Secondary, "{props.stats.links_count} links" }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginCanvas => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Enable Canvas" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Create and edit .canvas files with shapes, connectors, and images."
                                                    }
                                                }
                                                Switch {
                                                    checked: plug_canvas(),
                                                    on_checked_change: {
                                                        let db_p = props.app_db.clone();
                                                        move |next| {
                                                            plug_canvas.set(next);
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("plugin_canvas", if next { "true" } else { "false" });
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Canvas Engine" }
                                                    div { class: "text-xs text-muted-foreground", "Native Rust vector geometry with Bezier routing & viewport culling." }
                                                }
                                                Badge { variant: BadgeVariant::Outline, "Built-in" }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginCommandPalette => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Enable Command Palette" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Open the searchable command launcher anytime with Ctrl + P."
                                                    }
                                                }
                                                Switch {
                                                    checked: plug_cmd(),
                                                    on_checked_change: {
                                                        let db_p = props.app_db.clone();
                                                        move |next| {
                                                            plug_cmd.set(next);
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("plugin_command_palette", if next { "true" } else { "false" });
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginDailyNotes => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "New file location" }
                                                    div { class: "text-xs text-muted-foreground", "Folder inside vault for daily notes." }
                                                }
                                                Input {
                                                    value: daily_folder(),
                                                    placeholder: "Daily",
                                                    class: "h-8 w-44 text-xs",
                                                    on_value_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |v: String| {
                                                            daily_folder.set(v.clone());
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("daily_notes_folder", &v);
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::DailyNotesFolder(v));
                                                        }
                                                    },
                                                }
                                            }
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Date format" }
                                                    div { class: "text-xs text-muted-foreground", "Filename pattern for daily notes." }
                                                }
                                                Input {
                                                    value: daily_format(),
                                                    placeholder: "YYYY-MM-DD",
                                                    class: "h-8 w-44 text-xs font-mono",
                                                    on_value_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |v: String| {
                                                            daily_format.set(v.clone());
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("daily_notes_format", &v);
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::DailyNotesFormat(v));
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginFileRecovery => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Debounced Autosave" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Changes are written to Markdown files automatically and indexed into .oryntia/index.json."
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Secondary, "Active" }
                                            }
                                            if props.vault.is_some() {
                                                div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                    div { class: "space-y-0.5",
                                                        div { class: "text-sm font-medium", "Rebuild Vault Index" }
                                                        div { class: "text-xs text-muted-foreground", "Rescan all Markdown files without modifying content." }
                                                    }
                                                    Button {
                                                        variant: ButtonVariant::Outline,
                                                        size: ButtonSize::Sm,
                                                        onclick: {
                                                            let tx_r = props.tx.clone();
                                                            move |_| {
                                                                let _ = tx_r.send(SettingsEvent::RebuildIndex);
                                                                status_note.set(Some("Vault index rebuilt.".to_string()));
                                                            }
                                                        },
                                                        "Rebuild now"
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginQuickSwitcher => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Search Result Limit" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Maximum results returned by Ctrl + O / Ctrl + Shift + F."
                                                    }
                                                }
                                                div { class: "flex items-center gap-1.5",
                                                    for lim in [25usize, 50, 100, 200] {
                                                        Button {
                                                            variant: if search_limit() == lim { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                            size: ButtonSize::Sm,
                                                            class: "h-7 px-2 text-xs",
                                                            onclick: {
                                                                let tx_lim = props.tx.clone();
                                                                move |_| {
                                                                    search_limit.set(lim);
                                                                    let _ = tx_lim.send(SettingsEvent::SearchLimit(lim));
                                                                }
                                                            },
                                                            "{lim}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::PluginTemplates => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                            div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Template folder location" }
                                                    div { class: "text-xs text-muted-foreground", "Files in this folder can be reused as note templates." }
                                                }
                                                Input {
                                                    value: templates_folder(),
                                                    placeholder: "Templates",
                                                    class: "h-8 w-44 text-xs",
                                                    on_value_change: {
                                                        let db_p = props.app_db.clone();
                                                        let tx_p = props.tx.clone();
                                                        move |v: String| {
                                                            templates_folder.set(v.clone());
                                                            if let Some(ref db) = db_p {
                                                                let _ = db.set_setting("templates_folder", &v);
                                                            }
                                                            let _ = tx_p.send(SettingsEvent::TemplatesFolder(v));
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Assistant => {
                                        let providers = ai_providers();
                                        let active_id = ai_active_id();
                                        let tx_save = props.tx.clone();
                                        let db_save = props.app_db.clone();
                                        rsx! {
                                            div { class: "space-y-4",
                                                // Saved user-defined providers
                                                div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70",
                                                    div { class: "px-4 py-3 flex items-center justify-between gap-4",
                                                        div { class: "space-y-0.5",
                                                            div { class: "text-sm font-medium", "Your AI Providers" }
                                                            div { class: "text-xs text-muted-foreground",
                                                                "Add any cloud or local endpoint (OpenAI-compatible, Gemini API, or Anthropic API). Stored locally in app settings."
                                                            }
                                                        }
                                                        Button {
                                                            variant: ButtonVariant::Primary,
                                                            size: ButtonSize::Sm,
                                                            class: "h-7 px-2.5 text-xs shrink-0",
                                                            onclick: move |_| {
                                                                ai_editing_id.set(None);
                                                                ai_form_name.set(String::new());
                                                                ai_form_protocol.set(ApiProtocol::OpenAiCompatible);
                                                                ai_form_base_url.set(ApiProtocol::OpenAiCompatible.base_url_placeholder().to_string());
                                                                ai_form_model.set(String::new());
                                                                ai_form_api_key.set(String::new());
                                                                ai_form_requires_key.set(true);
                                                                ai_form_error.set(None);
                                                                ai_form_open.set(true);
                                                            },
                                                            "+ Add Provider"
                                                        }
                                                    }

                                                    if providers.is_empty() && !ai_form_open() {
                                                        div { class: "px-4 py-6 text-center space-y-1",
                                                            div { class: "text-xs font-medium text-foreground",
                                                                "No AI providers added yet"
                                                            }
                                                            div { class: "text-xs text-muted-foreground",
                                                                "Click \"+ Add Provider\" to connect your preferred model, proxy, or local server."
                                                            }
                                                        }
                                                    } else {
                                                        for item in providers {
                                                            {
                                                                let item_id = item.id.clone();
                                                                let use_id = item.id.clone();
                                                                let edit_item = item.clone();
                                                                let del_id = item.id.clone();
                                                                let is_active = active_id.as_deref() == Some(item_id.as_str());
                                                                let tx_use = props.tx.clone();
                                                                let db_use = props.app_db.clone();
                                                                let tx_del = props.tx.clone();
                                                                let db_del = props.app_db.clone();
                                                                rsx! {
                                                                    div { class: "px-4 py-3 flex items-center justify-between gap-3",
                                                                        div { class: "min-w-0 space-y-0.5",
                                                                            div { class: "flex items-center gap-2",
                                                                                span { class: "text-sm font-medium text-foreground truncate",
                                                                                    "{item.display_name()}"
                                                                                }
                                                                                Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                                                                    "{item.protocol.label()}"
                                                                                }
                                                                                if is_active {
                                                                                    Badge { variant: BadgeVariant::Default, class: "text-[10px] px-1.5 py-0",
                                                                                        "Active"
                                                                                    }
                                                                                }
                                                                            }
                                                                            div { class: "text-xs text-muted-foreground font-mono truncate",
                                                                                "{item.effective_model()} · {item.effective_base_url()}"
                                                                            }
                                                                        }
                                                                        div { class: "flex items-center gap-1.5 shrink-0",
                                                                            if !is_active {
                                                                                Button {
                                                                                    variant: ButtonVariant::Outline,
                                                                                    size: ButtonSize::Sm,
                                                                                    class: "h-7 px-2 text-xs",
                                                                                    onclick: move |_| {
                                                                                        let chosen = Some(use_id.clone());
                                                                                        ai_active_id.set(chosen.clone());
                                                                                        if let Some(ref db) = db_use {
                                                                                            let _ = db.set_setting("ai_active_provider_id", &use_id);
                                                                                        }
                                                                                        let _ = tx_use.send(SettingsEvent::AiActiveProvider(chosen));
                                                                                    },
                                                                                    "Use"
                                                                                }
                                                                            }
                                                                            Button {
                                                                                variant: ButtonVariant::Ghost,
                                                                                size: ButtonSize::Sm,
                                                                                class: "h-7 px-2 text-xs",
                                                                                onclick: move |_| {
                                                                                    ai_editing_id.set(Some(edit_item.id.clone()));
                                                                                    ai_form_name.set(edit_item.name.clone());
                                                                                    ai_form_protocol.set(edit_item.protocol);
                                                                                    ai_form_base_url.set(edit_item.base_url.clone());
                                                                                    ai_form_model.set(edit_item.model.clone());
                                                                                    ai_form_api_key.set(edit_item.api_key.clone());
                                                                                    ai_form_requires_key.set(edit_item.requires_api_key);
                                                                                    ai_form_error.set(None);
                                                                                    ai_form_open.set(true);
                                                                                },
                                                                                "Edit"
                                                                            }
                                                                            Button {
                                                                                variant: ButtonVariant::Ghost,
                                                                                size: ButtonSize::Sm,
                                                                                class: "h-7 px-2 text-xs text-destructive",
                                                                                onclick: move |_| {
                                                                                    let mut next = ai_providers();
                                                                                    next.retain(|p| p.id != del_id);
                                                                                    let next_active = ai_active_id()
                                                                                        .filter(|id| next.iter().any(|p| p.id == *id))
                                                                                        .or_else(|| next.first().map(|p| p.id.clone()));
                                                                                    if let Some(ref db) = db_del {
                                                                                        if let Ok(json) = serde_json::to_string(&next) {
                                                                                            let _ = db.set_setting("ai_providers", &json);
                                                                                        }
                                                                                        let _ = db.set_setting(
                                                                                            "ai_active_provider_id",
                                                                                            next_active.as_deref().unwrap_or(""),
                                                                                        );
                                                                                    }
                                                                                    ai_providers.set(next.clone());
                                                                                    ai_active_id.set(next_active.clone());
                                                                                    let _ = tx_del.send(SettingsEvent::AiProvidersUpdated(next));
                                                                                    let _ = tx_del.send(SettingsEvent::AiActiveProvider(next_active));
                                                                                    if ai_editing_id().as_deref() == Some(del_id.as_str()) {
                                                                                        ai_form_open.set(false);
                                                                                        ai_editing_id.set(None);
                                                                                    }
                                                                                },
                                                                                "Delete"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }

                                                // Add / Edit custom provider form
                                                if ai_form_open() {
                                                    div { class: "rounded-lg border border-primary/40 bg-card/60 p-4 space-y-3",
                                                        div { class: "flex items-center justify-between gap-2",
                                                            div { class: "text-sm font-semibold text-foreground",
                                                                if ai_editing_id().is_some() { "Edit Provider" } else { "Add Provider" }
                                                            }
                                                            div { class: "text-[11px] text-muted-foreground",
                                                                "All values are defined by you"
                                                            }
                                                        }

                                                        div { class: "space-y-1.5",
                                                            div { class: "text-xs font-medium text-foreground", "Quick Presets" }
                                                            div { class: "flex items-center gap-1.5 flex-wrap",
                                                                for (pname, pproto, purl, pmodel, preq_key) in [
                                                                    ("OpenAI", ApiProtocol::OpenAiCompatible, "https://api.openai.com/v1", "gpt-4o-mini", true),
                                                                    ("OpenRouter", ApiProtocol::OpenAiCompatible, "https://openrouter.ai/api/v1", "openai/gpt-4o-mini", true),
                                                                    ("Gemini", ApiProtocol::Gemini, "https://generativelanguage.googleapis.com/v1beta", "gemini-3.5-flash-lite", true),
                                                                    ("Anthropic", ApiProtocol::Anthropic, "https://api.anthropic.com/v1", "claude-sonnet-4-20250514", true),
                                                                    ("Local Ollama", ApiProtocol::OpenAiCompatible, "http://localhost:11434/v1", "llama3.2", false),
                                                                ] {
                                                                    Button {
                                                                        variant: ButtonVariant::Secondary,
                                                                        size: ButtonSize::Sm,
                                                                        class: "h-7 px-2.5 text-xs",
                                                                        onclick: move |_| {
                                                                            ai_form_name.set(pname.to_string());
                                                                            ai_form_protocol.set(pproto);
                                                                            ai_form_base_url.set(purl.to_string());
                                                                            ai_form_model.set(pmodel.to_string());
                                                                            ai_form_requires_key.set(preq_key);
                                                                            ai_form_error.set(None);
                                                                        },
                                                                        "{pname}"
                                                                    }
                                                                }
                                                            }
                                                        }

                                                        div { class: "space-y-1",
                                                            div { class: "text-xs font-medium text-foreground", "Display Name" }
                                                            Input {
                                                                value: ai_form_name(),
                                                                placeholder: "e.g. OpenRouter, Local Ollama, Work GPT",
                                                                class: "h-8 text-xs",
                                                                on_value_change: move |v| ai_form_name.set(v),
                                                            }
                                                        }

                                                        div { class: "space-y-1.5",
                                                            div { class: "text-xs font-medium text-foreground", "API Protocol" }
                                                            div { class: "flex items-center gap-1.5 flex-wrap",
                                                                for proto in ApiProtocol::ALL {
                                                                    Button {
                                                                        variant: if ai_form_protocol() == proto { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                                        size: ButtonSize::Sm,
                                                                        class: "h-7 px-2.5 text-xs",
                                                                        onclick: move |_| {
                                                                            let cur_url = ai_form_base_url().trim().to_string();
                                                                            let is_default_url = cur_url.is_empty()
                                                                                || ApiProtocol::ALL
                                                                                    .iter()
                                                                                    .any(|p| p.base_url_placeholder() == cur_url);
                                                                            if is_default_url {
                                                                                ai_form_base_url.set(proto.base_url_placeholder().to_string());
                                                                            }
                                                                            ai_form_protocol.set(proto);
                                                                        },
                                                                        "{proto.label()}"
                                                                    }
                                                                }
                                                            }
                                                        }

                                                        div { class: "space-y-1",
                                                            div { class: "text-xs font-medium text-foreground", "Base URL" }
                                                            Input {
                                                                value: ai_form_base_url(),
                                                                placeholder: ai_form_protocol().base_url_placeholder().to_string(),
                                                                class: "h-8 text-xs font-mono",
                                                                on_value_change: move |v| ai_form_base_url.set(v),
                                                            }
                                                        }

                                                        div { class: "space-y-1",
                                                            div { class: "text-xs font-medium text-foreground", "Model" }
                                                            Input {
                                                                value: ai_form_model(),
                                                                placeholder: ai_form_protocol().model_placeholder().to_string(),
                                                                class: "h-8 text-xs font-mono",
                                                                on_value_change: move |v| ai_form_model.set(v),
                                                            }
                                                        }

                                                        div { class: "flex items-center justify-between gap-4 pt-0.5",
                                                            div { class: "space-y-0.5",
                                                                div { class: "text-xs font-medium text-foreground", "Requires API Key" }
                                                                div { class: "text-[11px] text-muted-foreground",
                                                                    "Turn off for keyless local servers (e.g. Ollama, LM Studio, vLLM)."
                                                                }
                                                            }
                                                            Switch {
                                                                checked: ai_form_requires_key(),
                                                                on_checked_change: move |v: bool| ai_form_requires_key.set(v),
                                                            }
                                                        }

                                                        div { class: "space-y-1",
                                                            div { class: "text-xs font-medium text-foreground",
                                                                if ai_form_requires_key() { "API Key" } else { "API Key (Optional)" }
                                                            }
                                                            Input {
                                                                r#type: "password",
                                                                value: ai_form_api_key(),
                                                                placeholder: "Paste API key...",
                                                                class: "h-8 text-xs font-mono",
                                                                on_value_change: move |v| ai_form_api_key.set(v),
                                                            }
                                                        }

                                                        if let Some(err) = ai_form_error() {
                                                            div { class: "text-xs text-destructive", "{err}" }
                                                        }

                                                        div { class: "flex items-center justify-end gap-2 pt-1",
                                                            Button {
                                                                variant: ButtonVariant::Outline,
                                                                size: ButtonSize::Sm,
                                                                class: "h-7 px-3 text-xs",
                                                                onclick: move |_| {
                                                                    ai_form_open.set(false);
                                                                    ai_editing_id.set(None);
                                                                    ai_form_error.set(None);
                                                                },
                                                                "Cancel"
                                                            }
                                                            Button {
                                                                variant: ButtonVariant::Primary,
                                                                size: ButtonSize::Sm,
                                                                class: "h-7 px-3 text-xs",
                                                                onclick: move |_| {
                                                                    let proto = ai_form_protocol();
                                                                    let name = {
                                                                        let raw = ai_form_name().trim().to_string();
                                                                        if raw.is_empty() { proto.label().to_string() } else { raw }
                                                                    };
                                                                    let base_url = {
                                                                        let raw = ai_form_base_url().trim().trim_end_matches('/').to_string();
                                                                        if raw.is_empty() { proto.base_url_placeholder().to_string() } else { raw }
                                                                    };
                                                                    let model = ai_form_model().trim().to_string();
                                                                    let api_key = ai_form_api_key().trim().to_string();
                                                                    let requires_api_key = ai_form_requires_key();
                                                                    if model.is_empty() {
                                                                        ai_form_error.set(Some("Enter the model name to use.".to_string()));
                                                                        return;
                                                                    }
                                                                    if requires_api_key && api_key.is_empty() {
                                                                        ai_form_error.set(Some("Enter an API key or disable \"Requires API Key\".".to_string()));
                                                                        return;
                                                                    }

                                                                    let mut list = ai_providers();
                                                                    let editing = ai_editing_id();
                                                                    let saved_id = match editing {
                                                                        Some(id) => {
                                                                            if let Some(existing) = list.iter_mut().find(|p| p.id == id) {
                                                                                existing.name = name;
                                                                                existing.protocol = ai_form_protocol();
                                                                                existing.base_url = base_url;
                                                                                existing.model = model;
                                                                                existing.api_key = api_key;
                                                                                existing.requires_api_key = requires_api_key;
                                                                            }
                                                                            id
                                                                        }
                                                                        None => {
                                                                            let secs = std::time::SystemTime::now()
                                                                                .duration_since(std::time::UNIX_EPOCH)
                                                                                .map(|d| d.as_millis())
                                                                                .unwrap_or(0);
                                                                            let id = format!("provider-{secs}");
                                                                            list.push(AiProviderConfig {
                                                                                id: id.clone(),
                                                                                name,
                                                                                protocol: ai_form_protocol(),
                                                                                base_url,
                                                                                model,
                                                                                api_key,
                                                                                requires_api_key,
                                                                            });
                                                                            id
                                                                        }
                                                                    };

                                                                    let next_active = Some(saved_id);
                                                                    if let Some(ref db) = db_save {
                                                                        if let Ok(json) = serde_json::to_string(&list) {
                                                                            let _ = db.set_setting("ai_providers", &json);
                                                                        }
                                                                        let _ = db.set_setting(
                                                                            "ai_active_provider_id",
                                                                            next_active.as_deref().unwrap_or(""),
                                                                        );
                                                                    }
                                                                    ai_providers.set(list.clone());
                                                                    ai_active_id.set(next_active.clone());
                                                                    let _ = tx_save.send(SettingsEvent::AiProvidersUpdated(list));
                                                                    let _ = tx_save.send(SettingsEvent::AiActiveProvider(next_active));
                                                                    ai_form_open.set(false);
                                                                    ai_editing_id.set(None);
                                                                    ai_form_error.set(None);
                                                                },
                                                                "Save Provider"
                                                            }
                                                        }
                                                    }
                                                }

                                                // RAG context chunk setting
                                                div { class: "rounded-lg border border-border/80 bg-card/40 px-4 py-3 flex items-center justify-between gap-4",
                                                    div { class: "space-y-0.5",
                                                        div { class: "text-sm font-medium", "Context Chunks" }
                                                        div { class: "text-xs text-muted-foreground",
                                                            "Maximum ranked vault excerpts sent per question (RAG)."
                                                        }
                                                    }
                                                    div { class: "flex items-center gap-1",
                                                        for n in [4usize, 8, 12, 16] {
                                                            {
                                                                let tx_n = props.tx.clone();
                                                                rsx! {
                                                                    Button {
                                                                        variant: if ai_max_chunks() == n { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                                        size: ButtonSize::Sm,
                                                                        class: "h-7 px-2 text-xs",
                                                                        onclick: move |_| {
                                                                            ai_max_chunks.set(n);
                                                                            let _ = tx_n.send(SettingsEvent::AiMaxChunks(n));
                                                                        },
                                                                        "{n}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    SettingsSection::About => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 p-5 space-y-3",
                                            div { class: "flex items-center gap-3",
                                                img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-10 w-10 rounded-lg" }
                                                div {
                                                    div { class: "text-sm font-semibold", "Orynthia" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Local-first Markdown knowledge management application"
                                                    }
                                                }
                                            }
                                            p { class: "text-xs text-muted-foreground leading-relaxed",
                                                "Markdown files remain the source of truth on disk, while .oryntia/index.json caches vault structure, relationships, backlinks, aliases, tags, and search."
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
                }
                ContextMenuContent { class: "min-w-48",
                    ContextMenuItem {
                        onclick: move |_| {
                            let next = !dark();
                            dark.set(next);
                            if let Some(ref db) = db_dark_ctx {
                                let _ = db.set_setting("dark_mode", if next { "true" } else { "false" });
                            }
                            let _ = tx_dark_ctx.send(SettingsEvent::DarkMode(next));
                        },
                        if dark() { "Switch to Light Theme" } else { "Switch to Dark Theme" }
                    }
                    ContextMenuItem {
                        onclick: move |_| {
                            let _ = tx_optimize_ctx.send(SettingsEvent::OptimizeDb);
                            status_note.set(Some("Databases optimized & compacted.".to_string()));
                        },
                        "Optimize & Compact DB"
                    }
                    if props.vault.is_some() {
                        ContextMenuItem {
                            onclick: move |_| {
                                let _ = tx_rebuild_ctx.send(SettingsEvent::RebuildIndex);
                                status_note.set(Some("Index rebuild triggered.".to_string()));
                            },
                            "Rebuild Vault Index"
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem {
                        destructive: true,
                        onclick: move |_| win_close_ctx.close(),
                        "Close Settings"
                        ContextMenuShortcut { "Esc" }
                    }
                }
            }
        }
    }
}

#[component]
fn HotkeyRow(label: &'static str, keys: &'static str) -> Element {
    rsx! {
        div { class: "px-4 py-3 flex items-center justify-between",
            span { class: "text-sm text-foreground", "{label}" }
            Kbd { "{keys}" }
        }
    }
}

#[component]
fn CorePluginToggleRow(
    name: &'static str,
    desc: &'static str,
    enabled: bool,
    on_toggle: EventHandler<bool>,
    on_open: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div { class: "px-4 py-3 flex items-center justify-between gap-4",
            div { class: "space-y-0.5 min-w-0",
                div { class: "text-sm font-medium text-foreground", "{name}" }
                div { class: "text-xs text-muted-foreground", "{desc}" }
            }
            div { class: "flex items-center gap-2.5 shrink-0",
                if enabled {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs text-muted-foreground",
                        onclick: move |e| on_open.call(e),
                        SettingsIcon { size: 14 }
                    }
                }
                Switch {
                    checked: enabled,
                    on_checked_change: move |v| on_toggle.call(v),
                }
            }
        }
    }
}

fn section_icon(section: SettingsSection) -> Element {
    match section {
        SettingsSection::General => rsx! { SettingsIcon { size: 15 } },
        SettingsSection::Appearance => rsx! { SunIcon { size: 15 } },
        SettingsSection::Interface => rsx! { PanelLeftIcon { size: 15 } },
        SettingsSection::Editor => rsx! { FilePlusIcon { size: 15 } },
        SettingsSection::Performance => rsx! { NetworkIcon { size: 15 } },
        SettingsSection::FilesAndLinks => rsx! { FolderOpenIcon { size: 15 } },
        SettingsSection::Hotkeys => rsx! { CommandIcon { size: 15 } },
        SettingsSection::Assistant => rsx! { SparklesIcon { size: 15 } },
        SettingsSection::CorePlugins => rsx! { TagIcon { size: 15 } },
        SettingsSection::About => rsx! { InfoIcon { size: 15 } },
        SettingsSection::PluginBacklinks => rsx! { LinkIcon { size: 15 } },
        SettingsSection::PluginCanvas => rsx! { GridIcon { size: 15 } },
        SettingsSection::PluginCommandPalette => rsx! { CommandIcon { size: 15 } },
        SettingsSection::PluginDailyNotes => rsx! { FilePlusIcon { size: 15 } },
        SettingsSection::PluginFileRecovery => rsx! { RestoreIcon { size: 15 } },
        SettingsSection::PluginQuickSwitcher => rsx! { SearchIcon { size: 15 } },
        SettingsSection::PluginTemplates => rsx! { CopyIcon { size: 15 } },
    }
}
