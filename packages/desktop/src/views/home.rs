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
    ArrowDiagonalIcon, ArrowLeftIcon, ArrowRightIcon, BookOpenIcon, CloseIcon, CodeIcon,
    ColumnsIcon, CopyIcon, FilePlusIcon, FolderOpenIcon, LinkIcon, MoreVerticalIcon, NetworkIcon,
    PencilIcon, PlusIcon, SearchIcon, StarIcon, TrashIcon,
};

use crate::components::{DocumentView, LeftSidebar, RightSidebar};
use crate::i18n::strings;
use crate::state::{ActivePage, EditorMode, LeftPanel, RightPanel, WorkspaceState};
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
    let vault = (state.vault)();

    let mut tracked_title_path = use_signal(|| Option::<std::path::PathBuf>::None);
    let mut title_draft = use_signal(String::new);
    let mut note_menu_open = use_signal(|| false);
    let tr = strings((state.language)());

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

    let can_go_prev = state.can_go_back();
    let can_go_next = state.can_go_forward();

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
                        div { class: "flex-1 flex min-w-0 min-h-0 overflow-hidden",
                            div { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden",
                                // Obsidian-style slim view header
                        div { class: "h-10 shrink-0 px-3.5 flex items-center justify-between text-xs select-none",
                            div { class: "flex items-center gap-2 text-muted-foreground min-w-0",
                                div { class: "flex items-center gap-0.5",
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_prev,
                                        title: "Navigate back",
                                        class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35 cursor-pointer disabled:cursor-default",
                                        onclick: move |_| state.go_back(),
                                        ArrowLeftIcon { size: 16 }
                                    }
                                    button {
                                        r#type: "button",
                                        disabled: !can_go_next,
                                        title: "Navigate forward",
                                        class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35 cursor-pointer disabled:cursor-default",
                                        onclick: move |_| state.go_forward(),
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
                                    span { class: "text-foreground/90 font-medium truncate", "{tr.new_tab}" }
                                }
                            }

                            if let Some(rel_path_for_menu) = active_note.clone() {
                                div { class: "relative flex items-center gap-1 shrink-0",
                                    Button {
                                        variant: if mode == EditorMode::Hybrid { ButtonVariant::Ghost } else { ButtonVariant::Secondary },
                                        size: ButtonSize::Sm,
                                        class: "h-7 w-7 p-0",
                                        title: if mode == EditorMode::Hybrid { "Switch to Source mode" } else { "Switch to Reading / Live Preview" },
                                        aria_label: "Toggle reading/source mode",
                                        onclick: move |_| {
                                            state.commit_block_edit();
                                            let next = if mode == EditorMode::Hybrid && editable {
                                                EditorMode::Source
                                            } else {
                                                EditorMode::Hybrid
                                            };
                                            state.editor_mode.set(next);
                                        },
                                        BookOpenIcon { size: 15 }
                                    }
                                    Button {
                                        variant: if note_menu_open() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-7 w-7 p-0",
                                        title: "More options",
                                        aria_label: "More options",
                                        onclick: move |_| note_menu_open.set(!note_menu_open()),
                                        MoreVerticalIcon { size: 15 }
                                    }

                                    if note_menu_open() {
                                        div {
                                            class: "fixed inset-0 z-30",
                                            onclick: move |_| note_menu_open.set(false),
                                        }
                                        div {
                                            class: "absolute right-0 top-9 w-56 rounded-lg border border-border bg-popover p-1 shadow-xl z-40 text-xs text-foreground",
                                            onclick: move |e| e.stop_propagation(),

                                            // View & Find
                                            button {
                                                r#type: "button",
                                                class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                onclick: move |_| {
                                                    note_menu_open.set(false);
                                                    state.editor_mode.set(EditorMode::Hybrid);
                                                },
                                                BookOpenIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                "{tr.read}"
                                            }
                                            if editable {
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                    onclick: move |_| {
                                                        note_menu_open.set(false);
                                                        state.commit_block_edit();
                                                        state.editor_mode.set(EditorMode::Source);
                                                    },
                                                    CodeIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                    "{tr.source}"
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                    onclick: move |_| {
                                                        note_menu_open.set(false);
                                                        state.commit_block_edit();
                                                        state.editor_mode.set(EditorMode::Split);
                                                    },
                                                    ColumnsIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                    "{tr.split_view}"
                                                }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "w-full flex items-center justify-between rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                onclick: move |_| {
                                                    note_menu_open.set(false);
                                                    state.find_in_note_open.set(true);
                                                },
                                                span { class: "flex items-center gap-2.5",
                                                    SearchIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                    "{tr.find_in_note}"
                                                }
                                                span { class: "text-[10px] text-muted-foreground font-mono", "Ctrl+F" }
                                            }

                                            div { class: "my-1 border-t border-border/60" }

                                            // Bookmark, Properties & Export
                                            {
                                                let bm_path = rel_path_for_menu.clone();
                                                let is_bm = state.is_bookmarked(&bm_path);
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            state.toggle_bookmark(bm_path.clone());
                                                        },
                                                        StarIcon { size: 14, class: if is_bm { "text-primary shrink-0" } else { "text-muted-foreground shrink-0" } }
                                                        if is_bm { "{tr.remove_bookmark}" } else { "{tr.bookmark}" }
                                                    }
                                                }
                                            }
                                            if editable {
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                    onclick: move |_| {
                                                        note_menu_open.set(false);
                                                        let current = (state.active_note_content)();
                                                        if !current.starts_with("---\n") && !current.starts_with("---\r\n") {
                                                            state.active_note_content.set(format!("---\ntags:\n---\n{current}"));
                                                            state.is_dirty.set(true);
                                                        }
                                                    },
                                                    PlusIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                    "{tr.add_file_property}"
                                                }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                onclick: move |_| {
                                                    note_menu_open.set(false);
                                                    let _ = document::eval("window.print();");
                                                },
                                                FilePlusIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                "{tr.export_pdf}"
                                            }
                                            div { class: "my-1 border-t border-border/60" }

                                            // Path & Navigation
                                            {
                                                let copy_path_str = vault
                                                    .as_ref()
                                                    .map(|v| v.root_path.join(&rel_path_for_menu).display().to_string())
                                                    .unwrap_or_else(|| rel_path_for_menu.display().to_string());
                                                let copy_for_btn = copy_path_str.clone();
                                                let default_app_path = copy_path_str.clone();
                                                let explorer_path = copy_path_str;
                                                let del_rel = rel_path_for_menu.clone();
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            if let Ok(json_path) = serde_json::to_string(&copy_for_btn) {
                                                                let _ = document::eval(&format!(
                                                                    "navigator.clipboard && navigator.clipboard.writeText({json_path});"
                                                                ));
                                                            }
                                                            state.notify("Copied file path");
                                                        },
                                                        CopyIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.copy_path}"
                                                    }

                                                    div { class: "my-1 border-t border-border/60" }

                                                    {
                                                        let rev_rel = rel_path_for_menu.clone();
                                                        rsx! {
                                                            button {
                                                                r#type: "button",
                                                                class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                                onclick: move |_| {
                                                                    note_menu_open.set(false);
                                                                    state.reveal_in_navigation(&rev_rel);
                                                                },
                                                                FolderOpenIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                                "{tr.reveal_in_nav}"
                                                            }
                                                        }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            state.right_sidebar_open.set(true);
                                                            state.right_panel.set(RightPanel::Backlinks);
                                                        },
                                                        LinkIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.open_linked_view}"
                                                    }

                                                    div { class: "my-1 border-t border-border/60" }

                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            #[cfg(target_os = "windows")]
                                                            let _ = std::process::Command::new("cmd")
                                                                .args(["/C", "start", "", &default_app_path])
                                                                .spawn();
                                                            #[cfg(not(target_os = "windows"))]
                                                            let _ = std::process::Command::new("xdg-open")
                                                                .arg(&default_app_path)
                                                                .spawn();
                                                        },
                                                        ArrowDiagonalIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.open_default_app}"
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            #[cfg(target_os = "windows")]
                                                            let _ = std::process::Command::new("explorer")
                                                                .arg(format!("/select,{explorer_path}"))
                                                                .spawn();
                                                        },
                                                        ArrowDiagonalIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.show_in_explorer}"
                                                    }

                                                    div { class: "my-1 border-t border-border/60" }

                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            let _ = document::eval("document.querySelector('input[title=\"Edit title to rename file\"]')?.focus();");
                                                        },
                                                        PencilIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.rename}"
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            state.move_active_document_dialog();
                                                        },
                                                        FolderOpenIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                                        "{tr.move_file_to}"
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "w-full flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left hover:bg-destructive/15 text-destructive cursor-pointer",
                                                        onclick: move |_| {
                                                            note_menu_open.set(false);
                                                            state.delete_document(del_rel.clone());
                                                        },
                                                        TrashIcon { size: 14, class: "shrink-0" }
                                                        "{tr.delete_file}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if active_note.is_some() {
                            if (state.find_in_note_open)() {
                                {
                                    let q = (state.find_in_note_query)();
                                    let matches = if q.trim().is_empty() {
                                        0
                                    } else {
                                        (state.active_note_content)()
                                            .to_ascii_lowercase()
                                            .matches(&q.trim().to_ascii_lowercase())
                                            .count()
                                    };
                                    rsx! {
                                        div { class: "h-9 shrink-0 px-4 border-b border-border/60 bg-muted/25 flex items-center justify-between gap-2 text-xs",
                                            div { class: "flex items-center gap-2 flex-1 max-w-sm",
                                                SearchIcon { size: 13, class: "text-muted-foreground shrink-0" }
                                                input {
                                                    r#type: "text",
                                                    placeholder: "Find in note...",
                                                    autofocus: true,
                                                    onmounted: move |evt| async move {
                                                        let _ = evt.set_focus(true).await;
                                                    },
                                                    class: "flex-1 bg-transparent text-foreground outline-none placeholder:text-muted-foreground/60",
                                                    value: "{q}",
                                                    oninput: move |e| state.find_in_note_query.set(e.value()),
                                                    onkeydown: move |e: KeyboardEvent| {
                                                        if e.key() == Key::Escape {
                                                            state.find_in_note_open.set(false);
                                                        }
                                                    },
                                                }
                                                if !q.is_empty() {
                                                    span { class: "text-[11px] text-muted-foreground shrink-0",
                                                        "{matches} matches"
                                                    }
                                                }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-accent cursor-pointer",
                                                onclick: move |_| state.find_in_note_open.set(false),
                                                CloseIcon { size: 13 }
                                            }
                                        }
                                    }
                                }
                            }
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
                            }
                            if (state.graph_split_open)() {
                                div { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden border-l border-border",
                                    GraphView { split_mode: true }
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
                        onclick: move |_| {
                            if (state.active_page)() == ActivePage::Workspace && (state.active_note_path)().is_some() {
                                let next = !(state.graph_split_open)();
                                state.graph_split_open.set(next);
                            } else {
                                state.active_page.set(ActivePage::Graph);
                            }
                        },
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
