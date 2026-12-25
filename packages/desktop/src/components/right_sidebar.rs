use dioxus::prelude::*;
use mindvault_core::{parse_document_blocks, BlockKind};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuLabel, ContextMenuSeparator,
    ContextMenuTrigger,
};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{LinkIcon, LinkOutIcon, ListTreeIcon, NetworkIcon, SparklesIcon, TagIcon};

use crate::components::AssistantChat;
use crate::state::{RightPanel, WorkspaceState};

/// Resizable right panel with icon tabs (Backlinks, Outgoing, Properties, Outline) and rounded pill headers.
#[component]
pub fn RightSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let active = (state.right_panel)();
    let active_note = (state.active_note_path)();
    let backlinks = (state.backlinks)();
    let outgoing = (state.outgoing_links)();
    let tags = (state.active_tags)();
    let width = (state.right_sidebar_width)();
    let resizing = (state.resizing_right_sidebar)();
    let doc_kind = (state.active_doc_kind)();
    let content = (state.active_note_content)();

    let headings: Vec<(u8, String)> = if active == RightPanel::Outline && active_note.is_some() {
        parse_document_blocks(doc_kind, &content)
            .into_iter()
            .filter_map(|b| match b.kind {
                BlockKind::Heading { level, text } => Some((level, text)),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };

    rsx! {
        ContextMenu {
            ContextMenuTrigger { class: "relative flex shrink-0 min-h-0",
                // Left-edge drag handle for resizing the right sidebar
            div {
                title: "Drag to resize panel",
                class: if resizing {
                    "absolute top-0 left-0 bottom-0 w-1.5 cursor-col-resize bg-primary/60 z-20"
                } else {
                    "absolute top-0 left-0 bottom-0 w-1.5 cursor-col-resize hover:bg-primary/40 transition-colors z-20"
                },
                onmousedown: move |e: MouseEvent| {
                    e.prevent_default();
                    state.resizing_right_sidebar.set(true);
                },
            }

            aside {
                style: "width: {width}px;",
                class: "shrink-0 border-l border-sidebar-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",

                // Icon-only panel selector tabs (Obsidian right-panel style)
                div { class: "h-10 px-2.5 border-b border-sidebar-border flex items-center gap-1.5",
                    if (state.plugin_backlinks)() {
                        button {
                            r#type: "button",
                            title: "Backlinks",
                            class: if active == RightPanel::Backlinks {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.right_panel.set(RightPanel::Backlinks),
                            LinkIcon { size: 16 }
                        }
                    }
                    button {
                        r#type: "button",
                        title: "Outgoing Links",
                        class: if active == RightPanel::Outgoing {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                        },
                        onclick: move |_| state.right_panel.set(RightPanel::Outgoing),
                        LinkOutIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "Tags & Properties",
                        class: if active == RightPanel::Properties {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                        },
                        onclick: move |_| state.right_panel.set(RightPanel::Properties),
                        TagIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "Document Outline",
                        class: if active == RightPanel::Outline {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                        },
                        onclick: move |_| state.right_panel.set(RightPanel::Outline),
                        ListTreeIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "AI Assistant",
                        class: if active == RightPanel::Assistant {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-primary"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                        },
                        onclick: move |_| state.right_panel.set(RightPanel::Assistant),
                        SparklesIcon { size: 16 }
                    }
                }

                // Panel body
                if active == RightPanel::Assistant {
                    AssistantChat { compact: true }
                } else if active_note.is_none() {
                    div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-2 min-h-0 overflow-hidden",
                        NetworkIcon { size: 18, class: "text-muted-foreground/70" }
                        p { class: "text-sm text-muted-foreground leading-relaxed max-w-48",
                            "Open a document to inspect backlinks, links, tags, and outline."
                        }
                    }
                } else {
                    ScrollArea {
                        orientation: ScrollAreaOrientation::Vertical,
                        class: "flex-1 min-h-0",
                        ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-3 space-y-3",
                            match active {
                                RightPanel::Backlinks => rsx! {
                                    div { class: "space-y-2",
                                        div { class: "rounded-md bg-muted/70 px-3 py-1.5 flex items-center justify-between text-sm font-medium text-foreground",
                                            span { "Linked mentions" }
                                            span { class: "text-muted-foreground", "{backlinks.len()}" }
                                        }
                                        if backlinks.is_empty() {
                                            p { class: "px-2 text-sm text-muted-foreground",
                                                "No backlinks found."
                                            }
                                        } else {
                                            div { class: "space-y-1",
                                                for bl in backlinks {
                                                    {
                                                        let path = bl.source_path.clone();
                                                        rsx! {
                                                            button {
                                                                r#type: "button",
                                                                class: "w-full text-left px-2.5 py-2 rounded-md text-sm hover:bg-sidebar-accent/70 transition-colors",
                                                                onclick: move |_| state.open_note(path.clone()),
                                                                div { class: "font-medium text-foreground truncate", "{bl.source_title}" }
                                                                div { class: "text-xs text-muted-foreground truncate", "[[{bl.target_text}]]" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                RightPanel::Outgoing => rsx! {
                                    div { class: "space-y-2",
                                        div { class: "rounded-md bg-muted/70 px-3 py-1.5 flex items-center justify-between text-sm font-medium text-foreground",
                                            span { "Outgoing links" }
                                            span { class: "text-muted-foreground", "{outgoing.len()}" }
                                        }
                                        if outgoing.is_empty() {
                                            p { class: "px-2 text-sm text-muted-foreground",
                                                "No outgoing WikiLinks in this document."
                                            }
                                        } else {
                                            div { class: "space-y-1",
                                                for link in outgoing {
                                                    {
                                                        let target_path = link.target_path.clone();
                                                        let target_text = link.target_text.clone();
                                                        let resolved = link.resolved;
                                                        rsx! {
                                                            button {
                                                                r#type: "button",
                                                                class: "w-full flex items-center justify-between gap-2 px-2.5 py-2 rounded-md text-sm hover:bg-sidebar-accent/70 transition-colors",
                                                                onclick: move |_| {
                                                                    if let Some(p) = target_path.clone() {
                                                                        state.open_note(p);
                                                                    } else {
                                                                        let base = target_text.split('|').next().unwrap_or(&target_text).split('#').next().unwrap_or(&target_text).trim().to_string();
                                                                        state.create_new_note(base);
                                                                    }
                                                                },
                                                                span { class: if resolved { "text-primary truncate" } else { "text-muted-foreground truncate" },
                                                                    "[[{link.target_text}]]"
                                                                }
                                                                Badge {
                                                                    variant: if resolved { BadgeVariant::Secondary } else { BadgeVariant::Outline },
                                                                    class: "text-[10px] px-1.5 py-0 shrink-0",
                                                                    if resolved { "Linked" } else { "Create" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                RightPanel::Properties => rsx! {
                                    div { class: "space-y-2",
                                        div { class: "rounded-md bg-muted/70 px-3 py-1.5 flex items-center justify-between text-sm font-medium text-foreground",
                                            span { "Indexed tags" }
                                            span { class: "text-muted-foreground", "{tags.len()}" }
                                        }
                                        if tags.is_empty() {
                                            p { class: "px-2 text-sm text-muted-foreground", "No tags found." }
                                        } else {
                                            div { class: "flex flex-wrap gap-1 px-1",
                                                for tag in tags {
                                                    Badge { variant: BadgeVariant::Secondary, class: "text-sm font-mono",
                                                        "#{tag}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                RightPanel::Outline => rsx! {
                                    div { class: "space-y-2",
                                        div { class: "rounded-md bg-muted/70 px-3 py-1.5 flex items-center justify-between text-sm font-medium text-foreground",
                                            span { "Outline" }
                                            span { class: "text-muted-foreground", "{headings.len()}" }
                                        }
                                        if headings.is_empty() {
                                            p { class: "px-2 text-sm text-muted-foreground",
                                                "No headings in this document."
                                            }
                                        } else {
                                            div { class: "space-y-0.5",
                                                for (level, text) in headings {
                                                    {
                                                        let pad = (level.saturating_sub(1) as usize) * 10 + 8;
                                                        rsx! {
                                                            div {
                                                                style: "padding-left: {pad}px;",
                                                                class: "py-1.5 pr-2.5 rounded-md text-sm text-sidebar-foreground/90 hover:bg-sidebar-accent/60 truncate",
                                                                "{text}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                RightPanel::Assistant => rsx! {},
                            }
                        }
                    }
                }
            }
            }
            ContextMenuContent { class: "min-w-44",
                ContextMenuLabel { "Right Panel" }
                ContextMenuItem {
                    onclick: move |_| state.right_panel.set(RightPanel::Backlinks),
                    "Backlinks"
                }
                ContextMenuItem {
                    onclick: move |_| state.right_panel.set(RightPanel::Outgoing),
                    "Outgoing Links"
                }
                ContextMenuItem {
                    onclick: move |_| state.right_panel.set(RightPanel::Properties),
                    "Tags & Properties"
                }
                ContextMenuItem {
                    onclick: move |_| state.right_panel.set(RightPanel::Outline),
                    "Document Outline"
                }
                ContextMenuItem {
                    onclick: move |_| state.right_panel.set(RightPanel::Assistant),
                    "AI Assistant"
                }
                ContextMenuSeparator {}
                ContextMenuItem {
                    onclick: move |_| state.right_sidebar_open.set(false),
                    "Hide Panel"
                }
            }
        }
    }
}
