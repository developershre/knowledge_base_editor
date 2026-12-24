use dioxus::desktop::use_window;
use dioxus::prelude::*;
use mindvault_core::VaultNode;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuLabel, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuTrigger,
};
use ui::components::ui::input::Input;
use ui::icons::{
    ChevronsUpDownIcon, FilePlusIcon, FolderOpenIcon, FolderPlusIcon, HelpCircleIcon, NetworkIcon,
    SearchIcon, SettingsIcon,
};

use crate::state::{LeftPanel, WorkspaceState};
use crate::views::open_settings_window;

/// Obsidian-style collapsible left sidebar with Files, Search, Tags, and bottom Vault Footer.
#[component]
pub fn LeftSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let mut vault_menu_open = use_signal(|| false);
    let active = (state.left_panel)();
    let vault = (state.vault)();
    let known_vaults = (state.known_vaults)();
    let tree = (state.vault_tree)();
    let query = (state.search_query)();
    let width = (state.left_sidebar_width)();
    let resizing = (state.resizing_left_sidebar)();

    let vault_label = vault
        .as_ref()
        .map(|v| v.name.clone())
        .unwrap_or_else(|| "Open Vault".to_string());

    rsx! {
        ContextMenu {
            ContextMenuTrigger { class: "relative flex shrink-0 min-h-0",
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
                                    onclick: move |_| {
                                        state.create_untitled_note();
                                    },
                                    FilePlusIcon { size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    title: "New Canvas",
                                    class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        state.create_untitled_canvas();
                                    },
                                    NetworkIcon { size: 14 }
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
                                    title: "Collapse / Expand All Folders",
                                    class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        if (state.collapsed_folders)().is_empty() {
                                            state.collapse_all_folders();
                                        } else {
                                            state.expand_all_folders();
                                        }
                                    },
                                    ChevronsUpDownIcon { size: 13 }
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
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-2.5 min-h-0 overflow-hidden",
                                p { class: "text-xs text-muted-foreground",
                                    "No notes or canvases yet."
                                }
                                div { class: "flex items-center gap-1.5",
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        class: "h-7 text-xs gap-1.5",
                                        onclick: move |_| {
                                            state.create_untitled_note();
                                        },
                                        FilePlusIcon { size: 13 }
                                        "New Note"
                                    }
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        class: "h-7 text-xs gap-1.5",
                                        onclick: move |_| {
                                            state.create_untitled_canvas();
                                        },
                                        NetworkIcon { size: 13 }
                                        "New Canvas"
                                    }
                                }
                            }
                        } else {
                            div { class: "flex-1 min-h-0 overflow-y-auto overflow-x-hidden px-1.5 pb-2 space-y-0.5",
                                for node in tree {
                                    VaultTreeItem { node, depth: 0 }
                                }
                            }
                        }
                    }
                }
                LeftPanel::Search => {
                    let hits = state.search_vault(&query);

                    rsx! {
                        div { class: "flex-1 flex flex-col min-h-0 p-2.5 gap-2",
                            div { class: "relative flex items-center",
                                Input {
                                    value: query.clone(),
                                    placeholder: "Search...",
                                    class: "h-8 text-xs bg-background rounded-lg pr-7",
                                    on_value_change: move |val| state.search_query.set(val),
                                }
                                if !query.is_empty() {
                                    button {
                                        r#type: "button",
                                        title: "Clear search",
                                        class: "absolute right-2 h-4 w-4 rounded inline-flex items-center justify-center text-xs text-muted-foreground hover:text-foreground",
                                        onclick: move |_| state.search_query.set(String::new()),
                                        "×"
                                    }
                                }
                            }
                            if vault.is_none() {
                                div { class: "flex-1 flex flex-col items-center justify-center text-center p-2 gap-2",
                                    SearchIcon { size: 16, class: "text-muted-foreground" }
                                    p { class: "text-xs text-muted-foreground",
                                        "Open a vault to search documents."
                                    }
                                }
                            } else if query.trim().is_empty() {
                                div { class: "pt-4 px-2 text-center",
                                    p { class: "text-xs text-muted-foreground leading-relaxed",
                                        "Type to search note titles, content, and tags across your vault."
                                    }
                                }
                            } else if hits.is_empty() {
                                div { class: "pt-2 px-1",
                                    p { class: "text-xs text-muted-foreground", "No matches found." }
                                }
                            } else {
                                div { class: "flex-1 min-h-0 overflow-y-auto overflow-x-hidden space-y-1",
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
                            div { class: "flex-1 min-h-0 overflow-y-auto overflow-x-hidden px-2 pb-2 space-y-2",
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
            // Bottom Obsidian-style Added Folders Dropdown Footer
            div { class: "relative h-9 shrink-0 border-t border-sidebar-border px-2 flex items-center justify-between",
                button {
                    r#type: "button",
                    title: "Manage added folders",
                    class: "flex items-center gap-1.5 px-1.5 py-1 rounded text-xs font-medium text-foreground/90 hover:bg-sidebar-accent max-w-44",
                    onclick: move |_| vault_menu_open.set(!vault_menu_open()),
                    ChevronsUpDownIcon { size: 13, class: "text-muted-foreground" }
                    span { class: "truncate", "{vault_label}" }
                }

                if vault_menu_open() {
                    div { class: "absolute bottom-10 left-2 w-60 rounded-xl border border-border bg-popover p-1.5 shadow-2xl z-40 space-y-1 text-xs",
                        div { class: "px-2 py-1 text-[10px] font-medium uppercase tracking-wider text-muted-foreground",
                            "Added Folders"
                        }
                        if known_vaults.is_empty() {
                            div { class: "px-2 py-1.5 text-[11px] text-muted-foreground",
                                "No folders added yet."
                            }
                        } else {
                            div { class: "max-h-48 overflow-y-auto space-y-0.5",
                                for entry in known_vaults {
                                    {
                                        let is_cur = vault.as_ref().is_some_and(|v| v.root_path == entry.root_path);
                                        let open_p = entry.root_path.clone();
                                        let rem_p = entry.root_path.clone();
                                        let path_tip = entry.root_path.display().to_string();
                                        rsx! {
                                            div {
                                                title: "{path_tip}",
                                                class: if is_cur {
                                                    "group flex items-center justify-between gap-1 rounded-lg px-2 py-1.5 bg-accent text-accent-foreground font-medium"
                                                } else {
                                                    "group flex items-center justify-between gap-1 rounded-lg px-2 py-1.5 hover:bg-accent/60 text-foreground/90"
                                                },
                                                button {
                                                    r#type: "button",
                                                    class: "flex-1 flex items-center gap-1.5 min-w-0 text-left",
                                                    onclick: move |_| {
                                                        vault_menu_open.set(false);
                                                        state.open_vault_path(open_p.clone());
                                                    },
                                                    span { class: "w-3 text-[11px] text-primary shrink-0",
                                                        if is_cur { "✓" } else { "" }
                                                    }
                                                    span { class: "truncate", "{entry.name}" }
                                                }
                                                if !is_cur {
                                                    button {
                                                        r#type: "button",
                                                        title: "Remove from list",
                                                        class: "opacity-0 group-hover:opacity-100 h-4 w-4 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive shrink-0",
                                                        onclick: move |_| state.remove_known_vault(rem_p.clone()),
                                                        "×"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "pt-1 border-t border-border/60 space-y-0.5",
                            button {
                                r#type: "button",
                                class: "w-full flex items-center gap-2 rounded-lg px-2 py-1.5 text-left hover:bg-accent/60 text-foreground",
                                onclick: move |_| {
                                    vault_menu_open.set(false);
                                    let dir = WorkspaceState::default_workspace_dir();
                                    let _ = std::fs::create_dir_all(&dir);
                                    state.open_vault_path(dir);
                                },
                                FolderOpenIcon { size: 13, class: "text-muted-foreground" }
                                "App Vault (data/vault)"
                            }
                            button {
                                r#type: "button",
                                class: "w-full flex items-center gap-2 rounded-lg px-2 py-1.5 text-left hover:bg-accent/60 text-primary font-medium",
                                onclick: move |_| {
                                    vault_menu_open.set(false);
                                    state.open_vault_dialog();
                                },
                                FolderOpenIcon { size: 13 }
                                "Add Folder..."
                            }
                        }
                    }
                }
                div { class: "flex items-center gap-0.5",
                    button {
                        r#type: "button",
                        title: "About Orynthia",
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
            ContextMenuContent { class: "min-w-48",
                ContextMenuLabel { "Explorer" }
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
                    onclick: move |_| state.new_folder_dialog_open.set(true),
                    "New Folder"
                    ContextMenuShortcut { "Ctrl+Shift+N" }
                }
                ContextMenuSeparator {}
                ContextMenuItem {
                    onclick: move |_| state.open_vault_dialog(),
                    "Open Vault..."
                }
                ContextMenuItem {
                    onclick: move |_| {
                        let dir = WorkspaceState::default_workspace_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        state.open_vault_path(dir);
                    },
                    "Switch to App Vault"
                }
                ContextMenuItem {
                    onclick: move |_| state.rebuild_database_index(),
                    "Refresh & Rebuild Index"
                }
                ContextMenuSeparator {}
                ContextMenuItem {
                    onclick: move |_| state.left_sidebar_open.set(false),
                    "Collapse Sidebar"
                }
            }
        }
    }
}

#[component]
fn VaultTreeItem(node: VaultNode, depth: usize) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mut renaming = use_signal(|| false);
    let mut rename_draft = use_signal(String::new);
    let indent_px = depth * 12 + 8;

    match node {
        VaultNode::Folder {
            name,
            relative_path,
            children,
        } => {
            let expanded = !state.is_folder_collapsed(&relative_path);
            let toggle_path = relative_path.clone();
            let folder_note = relative_path.clone();
            let folder_del = relative_path.clone();
            rsx! {
                div {
                    div {
                        style: "padding-left: {indent_px}px;",
                        class: "group w-full flex items-center justify-between gap-1 py-1 pr-1.5 rounded-md text-xs text-sidebar-foreground/90 hover:bg-sidebar-accent/60 font-medium",
                        button {
                            r#type: "button",
                            class: "flex-1 flex items-center gap-1.5 min-w-0 text-left",
                            onclick: move |_| state.toggle_folder_collapsed(toggle_path.clone()),
                            span { class: "text-[10px] text-muted-foreground w-3 text-center shrink-0",
                                if expanded { "▾" } else { "▸" }
                            }
                            span { class: "truncate", "{name}" }
                        }
                        div { class: "opacity-0 group-hover:opacity-100 flex items-center gap-0.5 shrink-0 transition-opacity",
                            button {
                                r#type: "button",
                                title: "New note in folder",
                                class: "h-4 w-4 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                onclick: move |_| {
                                    state.collapsed_folders.write().remove(&folder_note);
                                    state.create_untitled_note_in(Some(folder_note.clone()));
                                },
                                "+"
                            }
                            button {
                                r#type: "button",
                                title: "Delete folder",
                                class: "h-4 w-4 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive",
                                onclick: move |_| state.delete_folder(folder_del.clone()),
                                "×"
                            }
                        }
                    }
                    if expanded {
                        for child in children {
                            VaultTreeItem { node: child, depth: depth + 1 }
                        }
                    }
                }
            }
        }
        VaultNode::Note {
            name,
            relative_path,
            kind,
        } => {
            let is_active = (state.active_note_path)().as_ref() == Some(&relative_path);
            let click_path = relative_path.clone();
            let rename_path = relative_path.clone();
            let rename_path_blur = relative_path.clone();
            let del_path = relative_path.clone();
            let stem_for_rename = relative_path
                .file_stem()
                .or_else(|| relative_path.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or(&name)
                .to_string();
            let badge = kind.badge_label();
            rsx! {
                if renaming() {
                    div {
                        style: "padding-left: {indent_px + 14}px;",
                        class: "pr-2 py-0.5",
                        input {
                            r#type: "text",
                            autofocus: true,
                            class: "w-full rounded bg-background px-1.5 py-0.5 text-xs text-foreground ring-1 ring-primary outline-none",
                            value: "{rename_draft}",
                            oninput: move |e| rename_draft.set(e.value()),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    state.rename_document_at(rename_path.clone(), rename_draft());
                                    renaming.set(false);
                                } else if e.key() == Key::Escape {
                                    renaming.set(false);
                                }
                            },
                            onblur: move |_| {
                                state.rename_document_at(rename_path_blur.clone(), rename_draft());
                                renaming.set(false);
                            },
                        }
                    }
                } else {
                    div {
                        style: "padding-left: {indent_px + 14}px;",
                        class: if is_active {
                            "group w-full flex items-center justify-between gap-1 py-1 pr-1.5 rounded-md text-xs bg-sidebar-accent text-sidebar-accent-foreground font-medium"
                        } else {
                            "group w-full flex items-center justify-between gap-1 py-1 pr-1.5 rounded-md text-xs text-sidebar-foreground/80 hover:bg-sidebar-accent/60"
                        },
                        button {
                            r#type: "button",
                            class: "flex-1 flex items-center justify-between gap-1.5 min-w-0 text-left",
                            onclick: move |_| state.open_note(click_path.clone()),
                            span { class: "truncate", "{name}" }
                            if badge != "MD" {
                                span { class: "text-[9px] uppercase px-1 rounded bg-muted/80 text-muted-foreground shrink-0",
                                    "{badge}"
                                }
                            }
                        }
                        div { class: "opacity-0 group-hover:opacity-100 flex items-center gap-0.5 shrink-0 transition-opacity",
                            button {
                                r#type: "button",
                                title: "Rename",
                                class: "h-4 w-4 rounded inline-flex items-center justify-center text-[10px] text-muted-foreground hover:text-foreground",
                                onclick: move |_| {
                                    rename_draft.set(stem_for_rename.clone());
                                    renaming.set(true);
                                },
                                "✎"
                            }
                            button {
                                r#type: "button",
                                title: "Delete file",
                                class: "h-4 w-4 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive",
                                onclick: move |_| state.delete_document(del_path.clone()),
                                "×"
                            }
                        }
                    }
                }
            }
        }
    }
}
