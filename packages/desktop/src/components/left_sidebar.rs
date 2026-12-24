use dioxus::desktop::use_window;
use dioxus::prelude::*;
use mindvault_core::VaultNode;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::input::Input;
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{
    ChevronsUpDownIcon, FilePlusIcon, FolderOpenIcon, FolderPlusIcon, HelpCircleIcon, SearchIcon,
    SettingsIcon,
};

use crate::state::{LeftPanel, WorkspaceState};
use crate::views::open_settings_window;

/// Obsidian-style collapsible left sidebar with Files, Search, Tags, and bottom Vault Footer.
#[component]
pub fn LeftSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let active = (state.left_panel)();
    let vault = (state.vault)();
    let tree = (state.vault_tree)();
    let query = (state.search_query)();
    let width = (state.left_sidebar_width)();
    let resizing = (state.resizing_left_sidebar)();

    let vault_label = vault
        .as_ref()
        .map(|v| v.name.clone())
        .unwrap_or_else(|| "Open Vault".to_string());

    rsx! {
        div { class: "relative flex shrink-0 min-h-0",
            aside {
                style: "width: {width}px;",
                class: "shrink-0 border-r border-sidebar-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",
            // Panel body
            match active {
                LeftPanel::Explorer => {
                    rsx! {
                        // Compact explorer action bar
                        div { class: "h-9 px-2.5 flex items-center justify-between text-xs text-muted-foreground",
                            span { class: "font-medium text-foreground/80 truncate",
                                if let Some(v) = &vault {
                                    "{v.name}"
                                } else {
                                    "Explorer"
                                }
                            }
                            div { class: "flex items-center gap-0.5",
                                button {
                                    r#type: "button",
                                    title: "New Note (Ctrl+N)",
                                    class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| state.new_note_dialog_open.set(true),
                                    FilePlusIcon { size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    title: "New Folder (Ctrl+Shift+N)",
                                    class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| state.new_folder_dialog_open.set(true),
                                    FolderPlusIcon { size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    title: "Open Vault...",
                                    class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| state.open_vault_dialog(),
                                    FolderOpenIcon { size: 14 }
                                }
                            }
                        }

                        if vault.is_none() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-2.5 min-h-0 overflow-hidden",
                                FolderOpenIcon { size: 20, class: "text-muted-foreground/70" }
                                p { class: "text-xs text-muted-foreground leading-relaxed max-w-44",
                                    "Open a local folder to browse Markdown, YAML, TXT, and PDF files."
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "h-7 text-xs gap-1.5",
                                    onclick: move |_| state.open_vault_dialog(),
                                    "Open Vault"
                                }
                            }
                        } else if tree.is_empty() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-3 min-h-0 overflow-hidden",
                                p { class: "text-xs text-muted-foreground",
                                    "This vault has no documents yet."
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "h-7 text-xs gap-1.5",
                                    onclick: move |_| state.new_note_dialog_open.set(true),
                                    FilePlusIcon { size: 13 }
                                    "New Note"
                                }
                            }
                        } else {
                            ScrollArea {
                                orientation: ScrollAreaOrientation::Vertical,
                                class: "flex-1 min-h-0",
                                ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden px-1.5 pb-2",
                                    div { class: "space-y-0.5",
                                        for node in tree {
                                            VaultTreeItem { node, depth: 0 }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                LeftPanel::Search => {
                    let hits = state.search_vault(&query);

                    rsx! {
                        div { class: "flex-1 flex flex-col min-h-0 p-2.5 gap-2",
                            div { class: "relative",
                                Input {
                                    value: query.clone(),
                                    placeholder: "Search...",
                                    class: "h-8 text-xs bg-background rounded-lg",
                                    on_value_change: move |val| state.search_query.set(val),
                                }
                            }
                            if vault.is_none() {
                                div { class: "flex-1 flex flex-col items-center justify-center text-center p-2 gap-2",
                                    SearchIcon { size: 16, class: "text-muted-foreground" }
                                    p { class: "text-xs text-muted-foreground",
                                        "Open a vault to search documents."
                                    }
                                }
                            } else if hits.is_empty() {
                                div { class: "pt-2 px-1",
                                    p { class: "text-xs text-muted-foreground", "No matches found." }
                                }
                            } else {
                                ScrollArea {
                                    orientation: ScrollAreaOrientation::Vertical,
                                    class: "flex-1 min-h-0",
                                    ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden",
                                        div { class: "space-y-1",
                                            for hit in hits {
                                                {
                                                    let is_active = (state.active_note_path)().as_ref() == Some(&hit.file_path);
                                                    let click_path = hit.file_path.clone();
                                                    rsx! {
                                                        button {
                                                            r#type: "button",
                                                            class: if is_active {
                                                                "w-full flex flex-col items-start gap-0.5 px-2 py-1.5 rounded-sm text-left bg-sidebar-accent text-sidebar-accent-foreground"
                                                            } else {
                                                                "w-full flex flex-col items-start gap-0.5 px-2 py-1.5 rounded-sm text-left text-sidebar-foreground/90 hover:bg-sidebar-accent/60"
                                                            },
                                                            onclick: move |_| state.open_note(click_path.clone()),
                                                            div { class: "w-full flex items-center justify-between gap-2 text-xs font-medium",
                                                                span { class: "truncate", "{hit.title}" }
                                                                span { class: "text-[9px] uppercase px-1 rounded bg-muted text-muted-foreground shrink-0",
                                                                    "{hit.doc_kind}"
                                                                }
                                                            }
                                                            if !hit.snippet.is_empty() {
                                                                p { class: "text-[11px] text-muted-foreground line-clamp-2",
                                                                    "{hit.snippet}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                LeftPanel::Tags => {
                    let tags = (state.all_tags)();
                    let selected_tag = (state.selected_tag)();
                    let tag_notes = (state.tag_notes)();

                    rsx! {
                        div { class: "h-9 px-3 flex items-center justify-between text-xs font-medium text-foreground/80",
                            span { "Tags" }
                            if selected_tag.is_some() {
                                button {
                                    r#type: "button",
                                    class: "text-[11px] text-primary hover:underline",
                                    onclick: move |_| state.select_tag(None),
                                    "Clear"
                                }
                            }
                        }
                        if tags.is_empty() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-1 min-h-0 overflow-hidden",
                                p { class: "text-xs text-muted-foreground leading-relaxed",
                                    "No tags indexed yet. Add #tags or YAML frontmatter tags to notes."
                                }
                            }
                        } else {
                            ScrollArea {
                                orientation: ScrollAreaOrientation::Vertical,
                                class: "flex-1 min-h-0",
                                ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden px-2 pb-2 space-y-2",
                                    div { class: "space-y-0.5",
                                        for tag in tags {
                                            {
                                                let tag_name = tag.name.clone();
                                                let is_sel = selected_tag.as_deref() == Some(tag.name.as_str());
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: if is_sel {
                                                            "w-full flex items-center justify-between px-2 py-1 rounded-md text-xs bg-sidebar-accent text-sidebar-accent-foreground"
                                                        } else {
                                                            "w-full flex items-center justify-between px-2 py-1 rounded-md text-xs hover:bg-sidebar-accent/60"
                                                        },
                                                        onclick: move |_| {
                                                            if is_sel {
                                                                state.select_tag(None);
                                                            } else {
                                                                state.select_tag(Some(tag_name.clone()));
                                                            }
                                                        },
                                                        span { class: "text-primary font-mono", "#{tag.name}" }
                                                        Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                                            "{tag.count}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    if let Some(sel) = selected_tag {
                                        div { class: "pt-2 border-t border-sidebar-border space-y-1",
                                            div { class: "px-1 text-[11px] font-medium text-muted-foreground",
                                                "Notes with #{sel}"
                                            }
                                            for note in tag_notes {
                                                {
                                                    let path = note.file_path.clone();
                                                    rsx! {
                                                        button {
                                                            r#type: "button",
                                                            class: "w-full text-left px-2 py-1 rounded-md text-xs text-foreground/90 hover:bg-sidebar-accent/60 truncate",
                                                            onclick: move |_| state.open_note(path.clone()),
                                                            "{note.title}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Bottom Obsidian-style Vault Switcher Footer
            div { class: "h-9 shrink-0 border-t border-sidebar-border px-2 flex items-center justify-between",
                button {
                    r#type: "button",
                    title: "Switch or Open Vault",
                    class: "flex items-center gap-1.5 px-1.5 py-1 rounded text-xs font-medium text-foreground/90 hover:bg-sidebar-accent max-w-44",
                    onclick: move |_| state.open_vault_dialog(),
                    ChevronsUpDownIcon { size: 13, class: "text-muted-foreground" }
                    span { class: "truncate", "{vault_label}" }
                }
                div { class: "flex items-center gap-0.5",
                    button {
                        r#type: "button",
                        title: "About MindVault",
                        class: "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent hover:text-foreground",
                        onclick: move |_| state.about_open.set(true),
                        HelpCircleIcon { size: 14 }
                    }
                    button {
                        r#type: "button",
                        title: "Settings (Ctrl+,)",
                        class: "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent hover:text-foreground",
                        onclick: move |_| open_settings_window(&state, &window),
                        SettingsIcon { size: 14 }
                    }
                }
            }
            }

            // Right-edge drag handle for resizing the left sidebar
            div {
                title: "Drag to resize sidebar",
                class: if resizing {
                    "absolute top-0 right-0 bottom-0 w-1.5 cursor-col-resize bg-primary/60 z-20"
                } else {
                    "absolute top-0 right-0 bottom-0 w-1.5 cursor-col-resize hover:bg-primary/40 transition-colors z-20"
                },
                onmousedown: move |e: MouseEvent| {
                    e.prevent_default();
                    state.resizing_left_sidebar.set(true);
                },
            }
        }
    }
}

#[component]
fn VaultTreeItem(node: VaultNode, depth: usize) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mut expanded = use_signal(|| true);
    let indent_px = depth * 12 + 8;

    match node {
        VaultNode::Folder { name, children, .. } => rsx! {
            div {
                button {
                    r#type: "button",
                    style: "padding-left: {indent_px}px;",
                    class: "w-full flex items-center gap-1.5 py-1 pr-2 rounded-md text-xs text-sidebar-foreground/90 hover:bg-sidebar-accent/60 font-medium",
                    onclick: move |_| expanded.set(!expanded()),
                    span { class: "text-[10px] text-muted-foreground w-3 text-center",
                        if expanded() { "▾" } else { "▸" }
                    }
                    span { class: "truncate", "{name}" }
                }
                if expanded() {
                    for child in children {
                        VaultTreeItem { node: child, depth: depth + 1 }
                    }
                }
            }
        },
        VaultNode::Note {
            name,
            relative_path,
            kind,
        } => {
            let is_active = (state.active_note_path)().as_ref() == Some(&relative_path);
            let click_path = relative_path.clone();
            let badge = kind.badge_label();
            rsx! {
                button {
                    r#type: "button",
                    style: "padding-left: {indent_px + 14}px;",
                    class: if is_active {
                        "w-full flex items-center justify-between gap-1.5 py-1 pr-2 rounded-md text-xs bg-sidebar-accent text-sidebar-accent-foreground font-medium"
                    } else {
                        "w-full flex items-center justify-between gap-1.5 py-1 pr-2 rounded-md text-xs text-sidebar-foreground/80 hover:bg-sidebar-accent/60"
                    },
                    onclick: move |_| state.open_note(click_path.clone()),
                    span { class: "truncate", "{name}" }
                    if badge != "MD" {
                        span { class: "text-[9px] uppercase px-1 rounded bg-muted/80 text-muted-foreground shrink-0",
                            "{badge}"
                        }
                    }
                }
            }
        }
    }
}
