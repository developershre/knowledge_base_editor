use dioxus::prelude::*;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::NetworkIcon;

use crate::state::{RightPanel, WorkspaceState};

/// Collapsible right sidebar for Backlinks, Outgoing Links, and Note Properties from SQLite.
#[component]
pub fn RightSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let active = (state.right_panel)();
    let active_note = (state.active_note_path)();
    let backlinks = (state.backlinks)();
    let outgoing = (state.outgoing_links)();
    let tags = (state.active_tags)();

    rsx! {
        aside { class: "w-64 shrink-0 border-l border-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",
            // Panel selector tabs
            div { class: "h-9 px-2 border-b border-sidebar-border flex items-center gap-1",
                Button {
                    variant: if active == RightPanel::Backlinks { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Sm,
                    class: "h-6 px-2 text-xs",
                    onclick: move |_| state.right_panel.set(RightPanel::Backlinks),
                    "Backlinks"
                }
                Button {
                    variant: if active == RightPanel::Outgoing { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Sm,
                    class: "h-6 px-2 text-xs",
                    onclick: move |_| state.right_panel.set(RightPanel::Outgoing),
                    "Outgoing"
                }
                Button {
                    variant: if active == RightPanel::Properties { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Sm,
                    class: "h-6 px-2 text-xs",
                    onclick: move |_| state.right_panel.set(RightPanel::Properties),
                    "Properties"
                }
            }

            // Panel body
            if active_note.is_none() {
                div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-2 min-h-0 overflow-hidden",
                    div { class: "h-9 w-9 rounded-md bg-sidebar-accent flex items-center justify-center text-muted-foreground",
                        NetworkIcon { size: 17 }
                    }
                    p { class: "text-xs text-muted-foreground leading-relaxed",
                        "Select a document to inspect backlinks, outgoing links, and indexed tags."
                    }
                }
            } else {
                ScrollArea {
                    orientation: ScrollAreaOrientation::Vertical,
                    class: "flex-1 min-h-0",
                    ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-3",
                        match active {
                            RightPanel::Backlinks => rsx! {
                                if backlinks.is_empty() {
                                    p { class: "text-xs text-muted-foreground",
                                        "No incoming links point to this document yet."
                                    }
                                } else {
                                    div { class: "space-y-1",
                                        for bl in backlinks {
                                            {
                                                let path = bl.source_path.clone();
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full text-left px-2 py-1.5 rounded-sm text-xs hover:bg-sidebar-accent/70 transition-colors",
                                                        onclick: move |_| state.open_note(path.clone()),
                                                        div { class: "font-medium text-foreground truncate", "{bl.source_title}" }
                                                        div { class: "text-[11px] text-muted-foreground truncate", "[[{bl.target_text}]]" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                            RightPanel::Outgoing => rsx! {
                                if outgoing.is_empty() {
                                    p { class: "text-xs text-muted-foreground",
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
                                                        class: "w-full flex items-center justify-between gap-2 px-2 py-1.5 rounded-sm text-xs hover:bg-sidebar-accent/70 transition-colors",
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
                                                            class: "text-[9px] px-1 py-0 shrink-0",
                                                            if resolved { "Linked" } else { "Create" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                            RightPanel::Properties => rsx! {
                                div { class: "space-y-3",
                                    div { class: "space-y-1.5",
                                        div { class: "text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                                            "Indexed Tags"
                                        }
                                        if tags.is_empty() {
                                            p { class: "text-xs text-muted-foreground", "No tags found." }
                                        } else {
                                            div { class: "flex flex-wrap gap-1",
                                                for tag in tags {
                                                    Badge { variant: BadgeVariant::Secondary, class: "text-xs font-mono",
                                                        "#{tag}"
                                                    }
                                                }
                                            }
                                        }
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
