use dioxus::prelude::*;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{FolderOpenIcon, HomeIcon, NetworkIcon};

use crate::state::{ActivePage, WorkspaceState};

/// Minimal SQLite-backed Knowledge Graph overview showing indexed notes and resolved WikiLink edges.
#[component]
pub fn GraphView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let db = (state.db)();
    let stats = (state.vault_stats)();

    let (notes, edges) = match db {
        Some(ref database) => (
            database.list_notes().unwrap_or_default(),
            database.all_resolved_edges().unwrap_or_default(),
        ),
        None => (Vec::new(), Vec::new()),
    };

    rsx! {
        div { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
            div { class: "h-9 shrink-0 px-4 border-b border-border/70 flex items-center justify-between text-xs",
                div { class: "flex items-center gap-2 font-medium text-foreground",
                    NetworkIcon { size: 15, class: "text-primary" }
                    "Knowledge Graph"
                    span { class: "text-muted-foreground font-normal",
                        "· {stats.notes_count} nodes · {edges.len()} edges"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "h-7 gap-1.5 text-xs",
                    onclick: move |_| state.active_page.set(ActivePage::Workspace),
                    HomeIcon { size: 13 }
                    "Workspace"
                }
            }

            if (state.vault)().is_none() {
                div { class: "flex-1 flex items-center justify-center p-6",
                    div { class: "w-full max-w-xs flex flex-col items-center text-center gap-3",
                        NetworkIcon { size: 26, class: "text-primary/80" }
                        div { class: "space-y-1",
                            p { class: "text-sm font-medium text-foreground", "No Vault Opened" }
                            p { class: "text-xs text-muted-foreground",
                                "Open a vault to inspect note relationships."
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
            } else {
                ScrollArea {
                    orientation: ScrollAreaOrientation::Vertical,
                    class: "flex-1 min-h-0",
                    ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-6",
                        div { class: "max-w-3xl mx-auto grid grid-cols-1 md:grid-cols-2 gap-6",
                            div { class: "space-y-2",
                                div { class: "px-2 text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                                    "Documents ({notes.len()})"
                                }
                                div { class: "space-y-0.5",
                                    for note in notes {
                                        {
                                            let path = note.file_path.clone();
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs hover:bg-accent/60 transition-colors text-left",
                                                    onclick: move |_| state.open_note(path.clone()),
                                                    span { class: "font-medium text-foreground truncate", "{note.title}" }
                                                    Badge { variant: BadgeVariant::Outline, class: "text-[9px] px-1.5 py-0",
                                                        "{note.doc_kind}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "space-y-2",
                                div { class: "px-2 text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                                    "Connections ({edges.len()})"
                                }
                                if edges.is_empty() {
                                    p { class: "px-2 text-xs text-muted-foreground",
                                        "No resolved [[WikiLinks]] yet."
                                    }
                                } else {
                                    div { class: "space-y-1",
                                        for edge in edges {
                                            {
                                                let src = edge.source_path.clone();
                                                let tgt = edge.target_path.clone();
                                                rsx! {
                                                    div { class: "flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg bg-muted/35 text-xs",
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-foreground hover:text-primary truncate",
                                                            onclick: move |_| state.open_note(src.clone()),
                                                            "{edge.source_title}"
                                                        }
                                                        span { class: "text-muted-foreground shrink-0", "→" }
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-primary hover:underline truncate",
                                                            onclick: move |_| state.open_note(tgt.clone()),
                                                            "{edge.target_title}"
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
    }
}
