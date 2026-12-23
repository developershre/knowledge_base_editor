use dioxus::prelude::*;
use mindvault_core::VaultNode;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::input::Input;
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{FilePlusIcon, FolderOpenIcon, SearchIcon};

use crate::state::{LeftPanel, WorkspaceState};

/// Collapsible left sidebar with Explorer tree, Search, and Tags panels.
#[component]
pub fn LeftSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let active = (state.left_panel)();
    let vault = (state.vault)();
    let tree = (state.vault_tree)();
    let query = (state.search_query)();

    let vault_badge = vault
        .as_ref()
        .map(|v| v.name.clone())
        .unwrap_or_else(|| "No Vault".to_string());

    rsx! {
        aside { class: "w-64 shrink-0 border-r border-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",
            // Panel selector tabs
            div { class: "h-9 px-2 border-b border-sidebar-border flex items-center justify-between gap-1",
                div { class: "flex items-center gap-1",
                    Button {
                        variant: if active == LeftPanel::Explorer { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-6 px-2 text-xs",
                        onclick: move |_| state.left_panel.set(LeftPanel::Explorer),
                        "Files"
                    }
                    Button {
                        variant: if active == LeftPanel::Search { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-6 px-2 text-xs",
                        onclick: move |_| state.left_panel.set(LeftPanel::Search),
                        "Search"
                    }
                    Button {
                        variant: if active == LeftPanel::Tags { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-6 px-2 text-xs",
                        onclick: move |_| state.left_panel.set(LeftPanel::Tags),
                        "Tags"
                    }
                }
                Badge { variant: BadgeVariant::Outline, class: "text-[10px] px-1.5 py-0 max-w-20 truncate",
                    "{vault_badge}"
                }
            }

            // Panel body
            match active {
                LeftPanel::Explorer => {
                    if vault.is_none() {
                        rsx! {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-3 min-h-0 overflow-hidden",
                                div { class: "h-9 w-9 rounded-md bg-sidebar-accent flex items-center justify-center text-muted-foreground",
                                    FolderOpenIcon { size: 18 }
                                }
                                div { class: "space-y-1",
                                    p { class: "text-xs font-medium text-foreground", "No Vault Opened" }
                                    p { class: "text-xs text-muted-foreground leading-relaxed",
                                        "Open a local Markdown folder to browse and create notes."
                                    }
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "h-7 text-xs gap-1.5",
                                    onclick: move |_| state.open_vault_dialog(),
                                    FolderOpenIcon { size: 13 }
                                    "Open Vault"
                                }
                            }
                        }
                    } else if tree.is_empty() {
                        rsx! {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-3 min-h-0 overflow-hidden",
                                p { class: "text-xs text-muted-foreground",
                                    "This vault has no Markdown notes yet."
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
                        }
                    } else {
                        rsx! {
                            ScrollArea {
                                orientation: ScrollAreaOrientation::Vertical,
                                class: "flex-1 min-h-0",
                                ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-2",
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
                        div { class: "flex-1 flex flex-col min-h-0 p-2 gap-2",
                            div { class: "relative",
                                Input {
                                    value: query.clone(),
                                    placeholder: "Search titles and content (FTS5)...",
                                    class: "h-7 text-xs pr-7",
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
                                div { class: "flex-1 flex flex-col items-center justify-center text-center p-2 gap-1",
                                    p { class: "text-xs text-muted-foreground", "No matching documents." }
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
                    rsx! {
                        if tags.is_empty() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-1 min-h-0 overflow-hidden",
                                p { class: "text-xs font-medium text-foreground", "Tags" }
                                p { class: "text-xs text-muted-foreground leading-relaxed",
                                    "No tags indexed yet. Add #tags or YAML frontmatter tags to notes."
                                }
                            }
                        } else {
                            ScrollArea {
                                orientation: ScrollAreaOrientation::Vertical,
                                class: "flex-1 min-h-0",
                                ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-2",
                                    div { class: "space-y-1",
                                        for tag in tags {
                                            div { class: "flex items-center justify-between px-2 py-1 rounded-sm text-xs hover:bg-sidebar-accent/60",
                                                span { class: "text-primary font-mono", "#{tag.name}" }
                                                Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                                    "{tag.count}"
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
                    class: "w-full flex items-center gap-1.5 py-1 pr-2 rounded-sm text-xs text-sidebar-foreground/90 hover:bg-sidebar-accent/60 font-medium",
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
                        "w-full flex items-center justify-between gap-1.5 py-1 pr-2 rounded-sm text-xs bg-sidebar-accent text-sidebar-accent-foreground font-medium"
                    } else {
                        "w-full flex items-center justify-between gap-1.5 py-1 pr-2 rounded-sm text-xs text-sidebar-foreground/80 hover:bg-sidebar-accent/60"
                    },
                    onclick: move |_| state.open_note(click_path.clone()),
                    span { class: "truncate", "{name}" }
                    span { class: "text-[9px] uppercase px-1 rounded bg-muted/80 text-muted-foreground shrink-0",
                        "{badge}"
                    }
                }
            }
        }
    }
}


