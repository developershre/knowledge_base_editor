use dioxus::desktop::{use_window, Config, DesktopContext, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use mindvault_core::VaultInfo;
use mindvault_storage::{VaultDatabase, VaultStats};
use tokio::sync::mpsc::UnboundedSender;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::input::Input;
use ui::components::ui::kbd::Kbd;
use ui::components::ui::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarTrigger,
};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::components::ui::switch::Switch;
use ui::icons::{
    CommandIcon, FilePlusIcon, FolderOpenIcon, InfoIcon, MindVaultLogo, PanelLeftIcon,
    SettingsIcon, SunIcon,
};

use crate::components::titlebar::WindowCaptionControls;
use crate::state::{EditorMode, SettingsEvent, WorkspaceState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    General,
    Appearance,
    Interface,
    Editor,
    FilesAndLinks,
    Hotkeys,
    About,
}

impl SettingsSection {
    const ALL: [Self; 7] = [
        Self::General,
        Self::Appearance,
        Self::Interface,
        Self::Editor,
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
        .map(|v| format!("Settings - {} - MindVault", v.name))
        .unwrap_or_else(|| "Settings - MindVault".to_string());

    let props = SettingsWindowProps {
        initial_dark: (state.dark_mode)(),
        initial_left_open: (state.left_sidebar_open)(),
        initial_right_open: (state.right_sidebar_open)(),
        initial_editor_mode: (state.editor_mode)(),
        vault,
        stats: (state.vault_stats)(),
        app_db: (state.app_db)(),
        tx,
    };

    let cfg = Config::new()
        .with_window(
            WindowBuilder::new()
                .with_title(vault_title)
                .with_decorations(false)
                .with_inner_size(LogicalSize::new(920.0, 680.0))
                .with_min_inner_size(LogicalSize::new(680.0, 480.0)),
        )
        .with_menu(None);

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
    let mut rebuild_status = use_signal(|| None::<String>);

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
    let tx_left = props.tx.clone();
    let tx_right = props.tx.clone();
    let tx_mode_h = props.tx.clone();
    let tx_mode_s = props.tx.clone();
    let tx_mode_src = props.tx.clone();
    let tx_rebuild = props.tx.clone();

    rsx! {
            document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
            document::Link { rel: "stylesheet", href: crate::MAIN_CSS }

            div {
                tabindex: 0,
                class: if dark() {
                    "dark h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none"
                } else {
                    "h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground select-none outline-none"
                },
                onkeydown: move |e: KeyboardEvent| {
                    if e.key() == Key::Escape {
                        win_esc.close();
                    }
                },

                // Custom Frameless Titlebar & Windows Menu for Settings Window
                header { class: "h-9 w-full shrink-0 bg-muted/40 border-b border-border flex items-center justify-between select-none z-40",
                div { class: "flex-1"}
                    div { class: "flex items-center gap-2 pl-2.5",
                        MindVaultLogo { size: 16, class: "text-primary" }
                        span {
    class: "text-xs font-medium tracking-tight text-foreground/90",
                            ""{window_title}" -"{}" - MindVault "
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

                div { class: "flex-1 flex min-h-0 overflow-hidden",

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
                            div { class: "max-w-2xl mx-auto space-y-6",
                                h1 { class: "text-lg font-semibold tracking-tight",
                                    "{section().label()}"
                                }

                                match section() {
                                    SettingsSection::General => rsx! {
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border",
                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "MindVault Version 0.1.0" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Built with Rust, Dioxus 0.7, Tailwind CSS v4, and SQLite."
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Secondary, "Desktop" }
                                            }

                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Codebase SQLite Database" }
                                                    div { class: "text-xs text-muted-foreground font-mono",
                                                        "data/mindvault.sqlite"
                                                    }
                                                }
                                                Badge { variant: BadgeVariant::Outline, "Connected" }
                                            }

                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Vault Index" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        if let Some(v) = &props.vault {
                                                            "{v.name}: {props.stats.notes_count} notes · {props.stats.links_count} links · {props.stats.tags_count} tags"
                                                        } else {
                                                            "No vault currently opened."
                                                        }
                                                    }
                                                    if let Some(msg) = rebuild_status() {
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
                                                        rebuild_status.set(Some("Index rebuild triggered.".to_string()));
                                                    },
                                                    "Rebuild Index"
                                                }
                                            }
                                        }
                                    },
                                    SettingsSection::Appearance => rsx! {
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border",
                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Dark Theme" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Use dark color palette across MindVault windows."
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

                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Accent Color" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "MindVault Indigo-Violet theme token."
                                                    }
                                                }
                                                div { class: "h-6 w-6 rounded-full bg-primary border border-border" }
                                            }
                                        }
                                    },
                                    SettingsSection::Interface => rsx! {
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border",
                                            div { class: "p-4 flex items-center justify-between gap-4",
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

                                            div { class: "p-4 flex items-center justify-between gap-4",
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
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border",
                                            div { class: "p-4 flex items-center justify-between gap-4",
                                                div { class: "space-y-0.5",
                                                    div { class: "text-sm font-medium", "Default Editing Mode" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Choose how Markdown documents open in the workspace."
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
                                        }
                                    },
                                    SettingsSection::FilesAndLinks => rsx! {
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border",
                                            div { class: "p-4 flex items-center justify-between gap-4",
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
                                            div { class: "p-4 flex items-center justify-between gap-4",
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
                                        div { class: "rounded-xl border border-border bg-card/60 divide-y divide-border text-xs",
                                            HotkeyRow { label: "New Note", keys: "Ctrl + N" }
                                            HotkeyRow { label: "New Folder", keys: "Ctrl + Shift + N" }
                                            HotkeyRow { label: "Save Document", keys: "Ctrl + S" }
                                            HotkeyRow { label: "Search Vault / Quick Switcher", keys: "Ctrl + O" }
                                            HotkeyRow { label: "Open Settings Window", keys: "Ctrl + ," }
                                        }
                                    },
                                    SettingsSection::About => rsx! {
                                        div { class: "rounded-xl border border-border bg-card/60 p-5 space-y-3",
                                            div { class: "flex items-center gap-3",
                                                div { class: "h-10 w-10 rounded-xl bg-primary/15 text-primary flex items-center justify-center",
                                                    MindVaultLogo { size: 22 }
                                                }
                                                div {
                                                    div { class: "text-sm font-semibold", "MindVault" }
                                                    div { class: "text-xs text-muted-foreground",
                                                        "Local-first Markdown knowledge management application"
                                                    }
                                                }
                                            }
                                            p { class: "text-xs text-muted-foreground leading-relaxed",
                                                "Markdown files remain the source of truth on disk, while SQLite + FTS5 indexes relationships, backlinks, aliases, tags, and search."
                                            }
                                        }
                                    },
                                }
                            }
                        }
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
        SettingsSection::General => rsx! { SettingsIcon { size: 14 } },
        SettingsSection::Appearance => rsx! { SunIcon { size: 14 } },
        SettingsSection::Interface => rsx! { PanelLeftIcon { size: 14 } },
        SettingsSection::Editor => rsx! { FilePlusIcon { size: 14 } },
        SettingsSection::FilesAndLinks => rsx! { FolderOpenIcon { size: 14 } },
        SettingsSection::Hotkeys => rsx! { CommandIcon { size: 14 } },
        SettingsSection::About => rsx! { InfoIcon { size: 14 } },
    }
}
