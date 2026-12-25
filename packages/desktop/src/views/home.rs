use dioxus::desktop::use_window;
use dioxus::prelude::*;
use mindvault_core::DocumentKind;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuShortcut,
    ContextMenuTrigger,
};
use ui::components::ui::kbd::Kbd;
use ui::icons::{
    ArrowLeftIcon, ArrowRightIcon, BookOpenIcon, CodeIcon, ColumnsIcon, FilePlusIcon,
    FolderOpenIcon, NetworkIcon, SaveIcon, SearchIcon,
};

use crate::components::{DocumentView, LeftSidebar, RightSidebar};
use crate::state::{ActivePage, EditorMode, LeftPanel, WorkspaceState};
use crate::views::{open_settings_window, CanvasView, GraphView};

/// Primary Obsidian-inspired MindVault workspace view.
#[component]
pub fn Home() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let win_settings = window.clone();
    let page = (state.active_page)();
    let mode = (state.editor_mode)();
    let active_note = (state.active_note_path)();
    let doc_kind = (state.active_doc_kind)();
    let editable = (state.active_doc_editable)();
    let dirty = (state.is_dirty)();
    let tabs = (state.open_tabs)();
    let active_idx = (state.active_tab_index)();
    let vault = (state.vault)();

    let mut tracked_title_path = use_signal(|| Option::<std::path::PathBuf>::None);
    let mut title_draft = use_signal(String::new);

    if tracked_title_path() != active_note {
        tracked_title_path.set(active_note.clone());
        let stem = active_note
            .as_ref()
            .and_then(|p| p.file_stem().or_else(|| p.file_name()))
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        title_draft.set(stem);
    }

    let can_go_prev = active_idx > 0;
    let can_go_next = active_idx + 1 < tabs.len();

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if (state.left_sidebar_open)() {
                LeftSidebar {}
            }

            // Center Workspace (with custom ContextMenu)
            ContextMenu {
                ContextMenuTrigger { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
                    match page {
                    ActivePage::Graph => rsx! { GraphView {} },
                    ActivePage::Canvas => rsx! { CanvasView {} },
                    ActivePage::Workspace => rsx! {
                        // Obsidian-style slim view header
                        div { class: "h-10 shrink-0 px-3.5 flex items-center justify-between text-xs select-none",
                            div { class: "flex items-center gap-2 text-muted-foreground min-w-0",
                                div { class: "flex items-center gap-0.5",
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_prev,
                                        title: "Previous tab",
                                        class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35",
                                        onclick: move |_| {
                                            if active_idx > 0 {
                                                state.select_tab(active_idx - 1);
                                            }
                                        },
                                        ArrowLeftIcon { size: 16 }
                                    }
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_next,
                                        title: "Next tab",
                                        class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35",
                                        onclick: move |_| {
                                            if active_idx + 1 < tabs.len() {
                                                state.select_tab(active_idx + 1);
                                            }
                                        },
                                        ArrowRightIcon { size: 16 }
                                    }
                                }
                                if active_note.is_some() {
                                    input {
                                        r#type: "text",
                                        title: "Edit title to rename file",
                                        class: "min-w-28 max-w-64 rounded px-2 py-1 bg-transparent hover:bg-muted/60 focus:bg-muted/80 focus:ring-1 focus:ring-primary text-xs font-medium text-foreground/90 outline-none truncate",
                                        value: "{title_draft}",
                                        oninput: move |e| {
                                            let val = e.value();
                                            title_draft.set(val.clone());
                                            state.rename_active_document(val, false);
                                            tracked_title_path.set((state.active_note_path)());
                                        },
                                        onkeydown: move |e: KeyboardEvent| {
                                            if e.key() == Key::Enter {
                                                state.rename_active_document(title_draft(), true);
                                                tracked_title_path.set((state.active_note_path)());
                                            }
                                        },
                                        onblur: move |_| {
                                            state.rename_active_document(title_draft(), true);
                                            tracked_title_path.set(None);
                                        },
                                    }
                                } else {
                                    span { class: "text-foreground/90 font-medium truncate", "New tab" }
                                }
                            }

                            if active_note.is_some() {
                                div { class: "flex items-center gap-1 shrink-0",
                                    if editable {
                                        Button {
                                            variant: if dirty { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-7 w-7 p-0",
                                            title: "Save (Ctrl+S)",
                                            aria_label: "Save",
                                            onclick: move |_| state.save_active_note(),
                                            SaveIcon { size: 15 }
                                        }
                                    }
                                    Button {
                                        variant: if mode == EditorMode::Hybrid { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-7 w-7 p-0",
                                        title: "Reading / Live Preview",
                                        aria_label: "Preview",
                                        onclick: move |_| state.editor_mode.set(EditorMode::Hybrid),
                                        BookOpenIcon { size: 15 }
                                    }
                                    if editable {
                                        Button {
                                            variant: if mode == EditorMode::Split { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-7 w-7 p-0",
                                            title: "Split view",
                                            aria_label: "Split",
                                            onclick: move |_| {
                                                state.commit_block_edit();
                                                state.editor_mode.set(EditorMode::Split);
                                            },
                                            ColumnsIcon { size: 15 }
                                        }
                                        Button {
                                            variant: if mode == EditorMode::Source { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                            size: ButtonSize::Sm,
                                            class: "h-7 w-7 p-0",
                                            title: "Source mode",
                                            aria_label: "Source",
                                            onclick: move |_| {
                                                state.commit_block_edit();
                                                state.editor_mode.set(EditorMode::Source);
                                            },
                                            CodeIcon { size: 15 }
                                        }
                                    }
                                }
                            }
                        }

                        if active_note.is_some() {
                            if doc_kind == DocumentKind::Canvas && mode != EditorMode::Source {
                                CanvasView {}
                            } else {
                                DocumentView {}
                            }
                        } else {
                            // Minimal New Tab screen
                            div { class: "flex-1 flex items-center justify-center p-6 min-h-0 overflow-hidden",
                                div { class: "w-full max-w-xs space-y-5",
                                    div { class: "flex flex-col items-center text-center gap-1.5",
                                        img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-8 w-8 rounded-lg" }
                                        div { class: "flex items-center gap-2",
                                            h1 { class: "text-base font-semibold tracking-tight text-foreground",
                                                "Orynthia"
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
                                            class: "w-full rounded-md px-3 py-2.5 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| {
                                                state.create_untitled_note();
                                            },
                                            span { class: "flex items-center gap-2.5",
                                                FilePlusIcon { size: 16, class: "text-primary" }
                                                "New note"
                                            }
                                            Kbd { class: "text-[10px]", "Ctrl + N" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-md px-3 py-2.5 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| {
                                                state.create_untitled_canvas();
                                            },
                                            span { class: "flex items-center gap-2.5",
                                                NetworkIcon { size: 16, class: "text-primary" }
                                                "New canvas"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-md px-3 py-2.5 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| state.open_vault_dialog(),
                                            span { class: "flex items-center gap-2.5",
                                                FolderOpenIcon { size: 16, class: "text-muted-foreground" }
                                                "Open vault"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-md px-3 py-2.5 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| {
                                                state.left_sidebar_open.set(true);
                                                state.left_panel.set(LeftPanel::Search);
                                            },
                                            span { class: "flex items-center gap-2.5",
                                                SearchIcon { size: 16, class: "text-muted-foreground" }
                                                "Search vault"
                                            }
                                            Kbd { class: "text-[10px]", "Ctrl + O" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full rounded-md px-3 py-2.5 flex items-center justify-between text-xs text-foreground hover:bg-accent/60 transition-colors",
                                            onclick: move |_| state.active_page.set(ActivePage::Graph),
                                            span { class: "flex items-center gap-2.5",
                                                NetworkIcon { size: 16, class: "text-muted-foreground" }
                                                "Knowledge graph"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
                }
                ContextMenuContent { class: "min-w-52",
                    ContextMenuItem {
                        onclick: move |_| {
                            state.create_untitled_note();
                        },
                        "New Note"
                        ContextMenuShortcut { "Ctrl+N" }
                    }
                    ContextMenuItem {
                        onclick: move |_| {
                            state.create_untitled_canvas();
                        },
                        "New Canvas"
                    }
                    ContextMenuItem {
                        onclick: move |_| state.new_tab(),
                        "New Tab"
                    }
                    ContextMenuItem {
                        onclick: move |_| state.open_vault_dialog(),
                        "Open Vault..."
                    }
                    if active_note.is_some() && editable {
                        ContextMenuItem {
                            onclick: move |_| state.save_active_note(),
                            "Save Document"
                            ContextMenuShortcut { "Ctrl+S" }
                        }
                    }
                    ContextMenuSeparator {}
                    if active_note.is_some() {
                        ContextMenuItem {
                            onclick: move |_| {
                                state.commit_block_edit();
                                state.editor_mode.set(EditorMode::Hybrid);
                            },
                            "Preview Mode"
                        }
                        if editable {
                            ContextMenuItem {
                                onclick: move |_| {
                                    state.commit_block_edit();
                                    state.editor_mode.set(EditorMode::Split);
                                },
                                "Split Mode"
                            }
                            ContextMenuItem {
                                onclick: move |_| {
                                    state.commit_block_edit();
                                    state.editor_mode.set(EditorMode::Source);
                                },
                                "Source Mode"
                            }
                        }
                        ContextMenuSeparator {}
                    }
                    ContextMenuItem {
                        onclick: move |_| {
                            let next = !(state.left_sidebar_open)();
                            state.left_sidebar_open.set(next);
                        },
                        "Toggle Left Sidebar"
                    }
                    ContextMenuItem {
                        onclick: move |_| {
                            let next = !(state.right_sidebar_open)();
                            state.right_sidebar_open.set(next);
                        },
                        "Toggle Right Panel"
                    }
                    ContextMenuItem {
                        onclick: move |_| state.active_page.set(ActivePage::Graph),
                        "Knowledge Graph"
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem {
                        onclick: move |_| open_settings_window(&state, &win_settings),
                        "Settings..."
                        ContextMenuShortcut { "Ctrl+," }
                    }
                }
            }

            if (state.right_sidebar_open)() {
                RightSidebar {}
            }
        }
    }
}
