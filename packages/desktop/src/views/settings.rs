use dioxus::desktop::{use_window, Config, DesktopContext, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use mindvault_core::VaultInfo;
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
    CheckIcon, ChevronDownIcon, CommandIcon, FilePlusIcon, FolderOpenIcon, InfoIcon, NetworkIcon,
    PanelLeftIcon, SettingsIcon, SunIcon,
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
    Performance,
    FilesAndLinks,
    Hotkeys,
    About,
}

impl SettingsSection {
    const ALL: [Self; 8] = [
        Self::General,
        Self::Appearance,
        Self::Interface,
        Self::Editor,
        Self::Performance,
        Self::FilesAndLinks,
        Self::Hotkeys,
        Self::About,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Interface => "Interface",
            Self::Editor => "Editor",
            Self::Performance => "Performance",
            Self::FilesAndLinks => "Files and links",
            Self::Hotkeys => "Hotkeys",
            Self::About => "About",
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

/// Open the Obsidian-style Settings window as a separate native desktop window.
pub fn open_settings_window(state: &WorkspaceState, window: &DesktopContext) {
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

    let mut cfg = Config::new()
        .with_window(
            WindowBuilder::new()
                .with_title(vault_title)
                .with_decorations(false)
                .with_inner_size(LogicalSize::new(920.0, 680.0))
                .with_min_inner_size(LogicalSize::new(680.0, 480.0)),
        )
        .with_menu(None)
        .with_disable_context_menu(true)
        .with_windows_browser_args(crate::windows_gpu_args((state.hardware_acceleration)()));

    if let Some(icon) = crate::load_app_icon() {
        cfg = cfg.with_icon(icon);
    }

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

    let win_center = use_window();
    let did_center = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    if !did_center.get() {
        did_center.set(true);
        crate::center_window(&win_center, 920.0, 680.0);
    }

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
    let filtered_sections: Vec<SettingsSection> = SettingsSection::ALL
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
                "dark h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none border-2 border-border"
            } else {
                "h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none border-2 border-border"
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape {
                    win_esc.close();
                }
            },

            // Custom Frameless Titlebar & Windows Menu for Settings Window
            header { class: "h-9 w-full shrink-0 bg-muted/40 border-b border-border flex items-center justify-between select-none z-40 rounded-t-lg",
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
                            div { class: "px-2.5 py-1 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground",
                                "Options"
                            }
                            for item in filtered_sections {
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
                                                    div { class: "text-sm font-medium", "Orynthia Version 0.1.0" }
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
                                                    div { class: "text-sm font-medium", "Supported Formats" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Markdown (.md), YAML (.yaml/.yml), Text (.txt), and PDF (.pdf) preview."
                                                    }
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Hotkeys => rsx! {
                                        div { class: "rounded-lg border border-border/80 bg-card/40 divide-y divide-border/70 text-xs",
                                            HotkeyRow { label: "New Note", keys: "Ctrl + N" }
                                            HotkeyRow { label: "New Folder", keys: "Ctrl + Shift + N" }
                                            HotkeyRow { label: "Save Document", keys: "Ctrl + S" }
                                            HotkeyRow { label: "Search Vault / Quick Switcher", keys: "Ctrl + O" }
                                            HotkeyRow { label: "Open Settings Window", keys: "Ctrl + ," }
                                            HotkeyRow { label: "Commit Inline Block Edit", keys: "Ctrl + Enter" }
                                        }
                                    },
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

fn section_icon(section: SettingsSection) -> Element {
    match section {
        SettingsSection::General => rsx! { SettingsIcon { size: 16 } },
        SettingsSection::Appearance => rsx! { SunIcon { size: 16 } },
        SettingsSection::Interface => rsx! { PanelLeftIcon { size: 16 } },
        SettingsSection::Editor => rsx! { FilePlusIcon { size: 16 } },
        SettingsSection::Performance => rsx! { NetworkIcon { size: 16 } },
        SettingsSection::FilesAndLinks => rsx! { FolderOpenIcon { size: 16 } },
        SettingsSection::Hotkeys => rsx! { CommandIcon { size: 16 } },
        SettingsSection::About => rsx! { InfoIcon { size: 16 } },
    }
}
