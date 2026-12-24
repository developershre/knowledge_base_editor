use dioxus::prelude::*;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::kbd::Kbd;
use ui::icons::{
    ArrowLeftIcon, ArrowRightIcon, FilePlusIcon, FolderOpenIcon, MindVaultLogo, NetworkIcon,
    SaveIcon, SearchIcon,
};

use crate::components::{DocumentView, LeftSidebar, RightSidebar};
use crate::state::{ActivePage, EditorMode, LeftPanel, WorkspaceState};
use crate::views::GraphView;

/// Primary Obsidian-inspired MindVault workspace view.
#[component]
pub fn Home() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let page = (state.active_page)();
    let mode = (state.editor_mode)();
    let active_note = (state.active_note_path)();
    let doc_kind = (state.active_doc_kind)();
    let editable = (state.active_doc_editable)();
    let dirty = (state.is_dirty)();
    let tabs = (state.open_tabs)();
    let active_idx = (state.active_tab_index)();
    let vault = (state.vault)();
    let recent = (state.recent_notes)();

    let header_title = active_note
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "New tab".to_string());

    let can_go_prev = active_idx > 0;
    let can_go_next = active_idx + 1 < tabs.len();

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if (state.left_sidebar_open)() {
                LeftSidebar {}
            }

            // Center Workspace
            section { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
                match page {
                    ActivePage::Graph => rsx! { GraphView {} },
                    ActivePage::Workspace => rsx! {
                        // Obsidian-style slim view header
                        div { class: "h-9 shrink-0 px-3 flex items-center justify-between text-xs select-none",
                            div { class: "flex items-center gap-2 text-muted-foreground min-w-0",
                                div { class: "flex items-center gap-0.5",
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_prev,
                                        title: "Previous tab",
                                        class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35",
                                        onclick: move |_| {
                                            if active_idx > 0 {
                                                state.select_tab(active_idx - 1);
                                            }
                                        },
                                        ArrowLeftIcon { size: 14 }
                                    }
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_next,
                                        title: "Next tab",
                                        class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35",
                                        onclick: move |_| {
                                            if active_idx + 1 < tabs.len() {
                                                state.select_tab(active_idx + 1);
                                            }
                                        },
                                        ArrowRightIcon { size: 14 }
                                    }
                                }
                                span { class: "text-foreground/90 font-medium truncate", "{header_title}" }
                                if active_note.is_some() {
                                    Badge { variant: BadgeVariant::Outline, class: "text-[10px] px-1.5 py-0",
                                        "{doc_kind.badge_label()}"
                                    }
                                }
                                if dirty {
                                    Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                        "Unsaved"
                                    }
                                }
                            }

                            if active_note.is_some() {
                                div { class: "flex items-center gap-1 shrink-0",
                                    if editable {
                                        Button {
                                            variant: if dirty { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-6 px-2 text-xs gap-1 mr-1",
                                            onclick: move |_| state.save_active_note(),
                                            SaveIcon { size: 12 }
                                            "Save"
                                        }
                                    }
                                    Button {
                                        variant: if mode == EditorMode::Hybrid { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-6 px-2 text-xs",
                                        onclick: move |_| state.editor_mode.set(EditorMode::Hybrid),
                                        "Preview"
                                    }
                                    if editable {
                                        Button {
                                            variant: if mode == EditorMode::Split { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-6 px-2 text-xs",
                                            onclick: move |_| {
                                                state.commit_block_edit();
                                                state.editor_mode.set(EditorMode::Split);
                                            },
                                            "Split"
                                        }
                                        Button {
                                            variant: if mode == EditorMode::Source { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-6 px-2 text-xs",
                                            onclick: move |_| {
                                                state.commit_block_edit();
                                                state.editor_mode.set(EditorMode::Source);
                                            },
                                            "Source"
                                        }
                                    }
                                }
                            }
                        }

                        if active_note.is_some() {
                            DocumentView {}
                        } else {
                            // Minimal New Tab screen
                            div { class: "flex-1 flex items-center justify-center p-6 min-h-0 overflow-hidden",
                                div { class: "w-full max-w-xs space-y-5",
                                    div { class: "flex flex-col items-center text-center gap-1.5",
                                        MindVaultLogo { size: 28, class: "text-primary" }
                                        div { class: "flex items-center gap-2",
                                            h1 { class: "text-base font-semibold tracking-tight text-foreground",
                                                "MindVault"
                                            }
                                            if let Some(v) = &vault {
                                                Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                                    "{v.name}"
                                                }
                                            }
                                        }
                                    }

                                    div { class: "space-y-1",
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-lg px-3 py-2 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| state.new_note_dialog_open.set(true),
                                            span { class: "flex items-center gap-2.5",
                                                FilePlusIcon { size: 14, class: "text-primary" }
                                                "New note"
                                            }
                                            Kbd { class: "text-[10px]", "Ctrl + N" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-lg px-3 py-2 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| state.open_vault_dialog(),
                                            span { class: "flex items-center gap-2.5",
                                                FolderOpenIcon { size: 14, class: "text-muted-foreground" }
                                                "Open vault"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-lg px-3 py-2 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| {
                                                state.left_sidebar_open.set(true);
                                                state.left_panel.set(LeftPanel::Search);
                                            },
                                            span { class: "flex items-center gap-2.5",
                                                SearchIcon { size: 14, class: "text-muted-foreground" }
                                                "Search vault"
                                            }
                                            Kbd { class: "text-[10px]", "Ctrl + O" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-lg px-3 py-2 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| state.active_page.set(ActivePage::Graph),
                                            span { class: "flex items-center gap-2.5",
                                                NetworkIcon { size: 14, class: "text-muted-foreground" }
                                                "Knowledge graph"
                                            }
                                        }
                                    }

                                    if !recent.is_empty() {
                                        div { class: "pt-3 border-t border-border/60 space-y-1",
                                            div { class: "px-3 text-[10px] font-medium uppercase tracking-wider text-muted-foreground",
                                                "Recent"
                                            }
                                            for item in recent.into_iter().take(3) {
                                                {
                                                    let path = item.file_path.clone();
                                                    rsx! {
                                                        button {
                                                            r#type: "button",
                                                            class: "w-full text-left px-3 py-1.5 rounded-lg text-xs text-muted-foreground hover:text-foreground hover:bg-accent/50 transition-colors truncate",
                                                            onclick: move |_| state.open_note(path.clone()),
                                                            "{item.title}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }

            if (state.right_sidebar_open)() {
                RightSidebar {}
            }
        }
    }
}
