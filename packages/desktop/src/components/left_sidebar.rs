use std::path::PathBuf;

use dioxus::desktop::use_window;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use mindvault_core::VaultNode;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuShortcut,
    ContextMenuTrigger,
};
use ui::components::ui::input::Input;
use ui::icons::{
    CheckIcon, ChevronDownIcon, ChevronRightIcon, ChevronsUpDownIcon, CloseIcon, CopyIcon,
    FilePlusIcon, FolderOpenIcon, FolderPlusIcon, GridIcon, HelpCircleIcon, LinkIcon, LinkOutIcon,
    NetworkIcon, PencilIcon, PlusIcon, RestoreIcon, SearchIcon, SettingsIcon, StarIcon, TrashIcon,
};

use crate::i18n::strings;
use crate::state::{LeftPanel, WorkspaceState};
use crate::views::open_settings_window;

#[derive(Clone, Copy)]
struct SidebarDragCtx {
    pending: Signal<Option<(PathBuf, f64, f64)>>,
    active: Signal<Option<PathBuf>>,
    hover_folder: Signal<Option<PathBuf>>,
    pos: Signal<(f64, f64)>,
}

/// Obsidian-style collapsible left sidebar with Files, Search, Tags, and bottom Vault Footer.
#[component]
pub fn LeftSidebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let drag_pending = use_signal(|| None);
    let drag_active = use_signal(|| None);
    let drag_hover_folder = use_signal(|| None);
    let drag_pos = use_signal(|| (0.0, 0.0));
    let drag_ctx = use_context_provider(move || SidebarDragCtx {
        pending: drag_pending,
        active: drag_active,
        hover_folder: drag_hover_folder,
        pos: drag_pos,
    });
    let window = use_window();
    let win_manage = window.clone();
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
                        div { class: "h-10 px-3 flex items-center justify-center text-sm text-muted-foreground",
                            div { class: "flex items-center gap-0.5",
                                button {
                                    r#type: "button",
                                    title: "New Note (Ctrl+N)",
                                    class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        state.create_untitled_note();
                                    },
                                    FilePlusIcon { size: 16 }
                                }
                                button {
                                    r#type: "button",
                                    title: "New Canvas",
                                    class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        state.create_untitled_canvas();
                                    },
                                    NetworkIcon { size: 16 }
                                }
                                button {
                                    r#type: "button",
                                    title: "New Folder (Ctrl+Shift+N)",
                                    class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        state.create_untitled_folder();
                                    },
                                    FolderPlusIcon { size: 16 }
                                }
                                button {
                                    r#type: "button",
                                    title: "Collapse / Expand All Folders",
                                    class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| {
                                        if (state.collapsed_folders)().is_empty() {
                                            state.collapse_all_folders();
                                        } else {
                                            state.expand_all_folders();
                                        }
                                    },
                                    ChevronsUpDownIcon { size: 14 }
                                }
                                button {
                                    r#type: "button",
                                    title: "Open Vault...",
                                    class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                    onclick: move |_| state.open_vault_dialog(),
                                    FolderOpenIcon { size: 16 }
                                }
                            }
                        }

                        if vault.is_none() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-2.5 min-h-0 overflow-hidden",
                                FolderOpenIcon { size: 20, class: "text-muted-foreground/70" }
                                p { class: "text-sm text-muted-foreground leading-relaxed max-w-44",
                                    "Open a local folder to browse Markdown, YAML, TXT, and PDF files."
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "h-7 text-sm gap-1.5",
                                    onclick: move |_| state.open_vault_dialog(),
                                    "Open Vault"
                                }
                            }
                        } else {
                            div {
                                class: if (drag_ctx.active)().is_some() {
                                    "flex-1 min-h-0 overflow-y-auto overflow-x-hidden px-2 pb-2 pt-2 space-y-[2px] select-none"
                                } else {
                                    "flex-1 min-h-0 overflow-y-auto overflow-x-hidden px-2 pb-2 pt-2 space-y-[2px]"
                                },
                                onmousemove: move |e| {
                                    let c = e.client_coordinates();
                                    if let Some((ref path, sx, sy)) = (drag_ctx.pending)() {
                                        if (c.x - sx).hypot(c.y - sy) > 6.0 {
                                            let p = path.clone();
                                            let mut act = drag_ctx.active;
                                            let mut pend = drag_ctx.pending;
                                            let mut pos = drag_ctx.pos;
                                            act.set(Some(p));
                                            pend.set(None);
                                            pos.set((c.x, c.y));
                                        }
                                    } else if (drag_ctx.active)().is_some() {
                                        let mut pos = drag_ctx.pos;
                                        pos.set((c.x, c.y));
                                    }
                                },
                                onmouseup: move |_| {
                                    let mut pend = drag_ctx.pending;
                                    pend.set(None);
                                    if let Some(src) = (drag_ctx.active)() {
                                        let target = (drag_ctx.hover_folder)();
                                        let mut act = drag_ctx.active;
                                        let mut hov = drag_ctx.hover_folder;
                                        act.set(None);
                                        hov.set(None);
                                        state.move_document_to_folder(src, target);
                                    }
                                },
                                onmouseleave: move |_| {
                                    let mut pend = drag_ctx.pending;
                                    let mut act = drag_ctx.active;
                                    let mut hov = drag_ctx.hover_folder;
                                    pend.set(None);
                                    act.set(None);
                                    hov.set(None);
                                },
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
                                    class: "h-8 text-sm bg-background rounded-lg pr-7",
                                    on_value_change: move |val| state.search_query.set(val),
                                }
                                if !query.is_empty() {
                                    button {
                                        r#type: "button",
                                        title: "Clear search",
                                        class: "absolute right-2 h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                        onclick: move |_| state.search_query.set(String::new()),
                                        CloseIcon { size: 14 }
                                    }
                                }
                            }
                            if vault.is_none() {
                                div { class: "flex-1 flex flex-col items-center justify-center text-center p-2 gap-2",
                                    SearchIcon { size: 16, class: "text-muted-foreground" }
                                    p { class: "text-sm text-muted-foreground",
                                        "Open a vault to search documents."
                                    }
                                }
                            } else if query.trim().is_empty() {
                                div { class: "pt-4 px-2 text-center",
                                    p { class: "text-sm text-muted-foreground leading-relaxed",
                                        "Type to search note titles, content, and tags across your vault."
                                    }
                                }
                            } else if hits.is_empty() {
                                div { class: "pt-2 px-1",
                                    p { class: "text-sm text-muted-foreground", "No matches found." }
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
                                                        "w-full flex flex-col items-start gap-1 px-2.5 py-2 rounded-md text-left bg-sidebar-accent text-sidebar-accent-foreground"
                                                    } else {
                                                        "w-full flex flex-col items-start gap-1 px-2.5 py-2 rounded-md text-left text-sidebar-foreground/90 hover:bg-sidebar-accent/60"
                                                    },
                                                    onclick: move |_| state.open_note(click_path.clone()),
                                                    div { class: "w-full flex items-center justify-between gap-2 text-sm font-medium",
                                                        span { class: "truncate", "{hit.title}" }
                                                        span { class: "text-[10px] uppercase px-1 rounded bg-muted text-muted-foreground shrink-0",
                                                            "{hit.doc_kind}"
                                                        }
                                                    }
                                                    if !hit.snippet.is_empty() {
                                                        p { class: "text-xs text-muted-foreground line-clamp-2",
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
                        div { class: "h-10 px-3 flex items-center justify-between text-sm font-medium text-foreground/80",
                            span { "Tags" }
                            if selected_tag.is_some() {
                                button {
                                    r#type: "button",
                                    class: "text-xs text-primary hover:underline",
                                    onclick: move |_| state.select_tag(None),
                                    "Clear"
                                }
                            }
                        }
                        if tags.is_empty() {
                            div { class: "flex-1 p-4 flex flex-col items-center justify-center text-center gap-1 min-h-0 overflow-hidden",
                                p { class: "text-sm text-muted-foreground leading-relaxed",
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
                                                            "w-full flex items-center justify-between px-2.5 py-1.5 rounded-md text-sm bg-sidebar-accent text-sidebar-accent-foreground"
                                                        } else {
                                                            "w-full flex items-center justify-between px-2.5 py-1.5 rounded-md text-sm hover:bg-sidebar-accent/60"
                                                        },
                                                        onclick: move |_| {
                                                            if is_sel {
                                                                state.select_tag(None);
                                                            } else {
                                                                state.select_tag(Some(tag_name.clone()));
                                                            }
                                                        },
                                                        span { class: "text-primary font-mono", "#{tag.name}" }
                                                        Badge { variant: BadgeVariant::Secondary, class: "text-xs px-1.5 py-0",
                                                            "{tag.count}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    if let Some(sel) = selected_tag {
                                        div { class: "pt-2 border-t border-sidebar-border space-y-1",
                                            div { class: "px-1 text-xs font-medium text-muted-foreground",
                                                "Notes with #{sel}"
                                            }
                                            for note in tag_notes {
                                                {
                                                    let path = note.file_path.clone();
                                                    rsx! {
                                                        button {
                                                            r#type: "button",
                                                            class: "w-full text-left px-2.5 py-1.5 rounded-md text-sm text-foreground/90 hover:bg-sidebar-accent/60 truncate",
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
            div { class: "relative  h-10 shrink-0 border-t border-sidebar-border px-2.5 flex items-center justify-between",
                button {
                    r#type: "button",
                    title: "Manage added folders",
                    class: "w-full flex items-center gap-1.5 px-2 py-1.5 rounded-md text-sm font-medium text-foreground/90 hover:bg-sidebar-accent max-w-48",
                    onclick: move |_| vault_menu_open.set(!vault_menu_open()),
                    ChevronsUpDownIcon { size: 14, class: "text-muted-foreground" }
                    span { class: "truncate", "{vault_label}" }
                }

                if vault_menu_open() {
                    div {
                        class: "fixed inset-0 z-30",
                        onclick: move |_| vault_menu_open.set(false),
                    }
                    div {
                        class: "absolute bottom-11 left-2 w-52 rounded-lg border border-border bg-popover p-1 shadow-xl z-40 text-xs",
                        onclick: move |e| e.stop_propagation(),
                        if !known_vaults.is_empty() {
                            div { class: "max-h-48 overflow-y-auto space-y-0.5 pb-1 border-b border-border/60 mb-1",
                                for entry in known_vaults {
                                    {
                                        let is_cur = vault.as_ref().is_some_and(|v| v.root_path == entry.root_path);
                                        let open_p = entry.root_path.clone();
                                        let path_tip = entry.root_path.display().to_string();
                                        let win_open_v = window.clone();
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                title: "{path_tip}",
                                                class: "w-full flex items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 text-foreground/90 cursor-pointer",
                                                onclick: move |_| {
                                                    vault_menu_open.set(false);
                                                    if !is_cur {
                                                        crate::open_vault_window(
                                                            open_p.clone(),
                                                            (state.hardware_acceleration)(),
                                                            &win_open_v,
                                                        );
                                                    }
                                                },
                                                span { class: "truncate", "{entry.name}" }
                                                if is_cur {
                                                    CheckIcon { size: 14, class: "text-foreground/80 shrink-0" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div {
                            button {
                                r#type: "button",
                                class: "w-full flex items-center gap-2 rounded-md px-2.5 py-1.5 text-left hover:bg-accent/70 text-foreground/90 cursor-pointer",
                                onclick: move |_| {
                                    vault_menu_open.set(false);
                                    crate::views::open_vault_manager_window(
                                        (state.dark_mode)(),
                                        (state.hardware_acceleration)(),
                                        &win_manage,
                                    );
                                },
                                FolderOpenIcon { size: 14, class: "text-muted-foreground shrink-0" }
                                "{strings((state.language)()).manage_vaults}"
                            }
                        }
                    }
                }
                div { class: "flex items-center gap-0.5",
                    button {
                        r#type: "button",
                        title: "About Orynthia",
                        class: "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent hover:text-foreground",
                        onclick: move |_| state.about_open.set(true),
                        HelpCircleIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "Settings (Ctrl+,)",
                        class: "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent hover:text-foreground",
                        onclick: move |_| open_settings_window(&state, &window),
                        SettingsIcon { size: 16 }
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
            ContextMenuContent { class: "min-w-52 rounded-lg p-1.5 shadow-xl text-xs",
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| {
                        state.create_untitled_note();
                    },
                    FilePlusIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { class: "flex-1", "New note" }
                    ContextMenuShortcut { "Ctrl+N" }
                }
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| {
                        state.create_untitled_folder();
                    },
                    FolderPlusIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { class: "flex-1", "New folder" }
                    ContextMenuShortcut { "Ctrl+Shift+N" }
                }
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| {
                        state.create_untitled_canvas();
                    },
                    GridIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { class: "flex-1", "New canvas" }
                }
                ContextMenuSeparator {}
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| state.open_vault_dialog(),
                    FolderOpenIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { "Open vault..." }
                }
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| state.rebuild_database_index(),
                    RestoreIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { "Refresh & rebuild index" }
                }
                ContextMenuItem {
                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                    onclick: move |_| state.collapse_all_folders(),
                    ChevronRightIcon { size: 15, class: "text-muted-foreground shrink-0" }
                    span { "Collapse all folders" }
                }
            }
        }
        if let Some(dragged) = (drag_ctx.active)() {
            {
                let (px, py) = (drag_ctx.pos)();
                let label = dragged
                    .file_stem()
                    .or_else(|| dragged.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("File")
                    .to_string();
                let dest_hint = match (drag_ctx.hover_folder)() {
                    Some(ref f) => format!(
                        "→ {}",
                        f.file_name().and_then(|s| s.to_str()).unwrap_or("folder")
                    ),
                    None => "→ Vault root".to_string(),
                };
                let sidebar_pad = 8.0_f64;
                let max_pill_w = (width - sidebar_pad * 2.0).max(80.0);
                let est_w = (label.chars().count() as f64 * 7.2
                    + dest_hint.chars().count() as f64 * 6.5
                    + 32.0)
                    .min(max_pill_w);
                let max_left = (width - est_w - sidebar_pad).max(sidebar_pad);
                let left_px = (px + 12.0).clamp(sidebar_pad, max_left);
                let max_w = (width - left_px - sidebar_pad).max(80.0);
                let top_px = (py + 12.0).max(8.0);
                rsx! {
                    div {
                        style: "position: fixed; left: {left_px}px; top: {top_px}px; max-width: {max_w}px;",
                        class: "pointer-events-none z-50 flex items-center gap-1.5 rounded-md border border-primary/50 bg-popover/95 px-2.5 py-1 text-xs font-medium text-foreground shadow-lg backdrop-blur whitespace-nowrap overflow-hidden",
                        span { class: "min-w-0 truncate", "{label}" }
                        span { class: "min-w-0 text-[11px] text-primary truncate", "{dest_hint}" }
                    }
                }
            }
        }
    }
}

#[component]
fn VaultTreeItem(node: VaultNode, depth: usize) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let drag_ctx = use_context::<SidebarDragCtx>();
    let mut renaming = use_signal(|| false);
    let mut rename_draft = use_signal(String::new);
    let indent_px = depth * 12 + 8;

    match node {
        VaultNode::Folder {
            name,
            relative_path,
            children,
        } => {
            if (state.pending_folder_rename)().as_ref() == Some(&relative_path) {
                state.pending_folder_rename.set(None);
                rename_draft.set(name.clone());
                renaming.set(true);
            }
            let expanded = !state.is_folder_collapsed(&relative_path);
            let toggle_path = relative_path.clone();
            let folder_note = relative_path.clone();
            let folder_note_ctx = relative_path.clone();
            let folder_sub_ctx = relative_path.clone();
            let folder_canvas_ctx = relative_path.clone();
            let folder_toggle_ctx = relative_path.clone();
            let folder_explore_ctx = relative_path.clone();
            let folder_del = relative_path.clone();
            let folder_del_ctx = relative_path.clone();
            let folder_rename_path = relative_path.clone();
            let folder_rename_blur = relative_path.clone();
            let folder_rename_btn = name.clone();
            let folder_rename_ctx = name.clone();
            let drag_over_p = relative_path.clone();
            let drag_leave_p = relative_path.clone();
            let drop_p = relative_path.clone();
            let is_drop_target = (drag_ctx.hover_folder)().as_ref() == Some(&relative_path);

            rsx! {
                div {
                    if renaming() {
                        div {
                            style: "padding-left: {indent_px}px;",
                            class: "pr-2 py-2",
                            Input {
                                onmounted: move |evt: MountedEvent| {
                                    spawn(async move {
                                        let _ = evt.set_focus(true).await;
                                    });
                                },
                                class: "h-7 px-2 py-1 text-sm ring-1 ring-primary",
                                value: rename_draft(),
                                on_value_change: move |val| rename_draft.set(val),
                                onkeydown: move |e: KeyboardEvent| {
                                    if e.key() == Key::Enter {
                                        state.rename_folder(folder_rename_path.clone(), rename_draft());
                                        renaming.set(false);
                                    } else if e.key() == Key::Escape {
                                        renaming.set(false);
                                    }
                                },
                                onblur: move |_| {
                                    state.rename_folder(folder_rename_blur.clone(), rename_draft());
                                    renaming.set(false);
                                },
                            }
                        }
                    } else {
                        ContextMenu {
                            ContextMenuTrigger { class: "w-full",
                                div {
                                    style: "padding-left: {indent_px}px; padding-top: 8px;",
                                    class: if is_drop_target {
                                        "group w-full flex items-center justify-between gap-1 py-2 pr-2 rounded-md text-sm bg-primary/15 text-foreground ring-1 ring-primary font-medium"
                                    } else {
                                        "group w-full flex items-center justify-between gap-1 py-2 pr-2 rounded-md text-sm text-sidebar-foreground/90 hover:bg-sidebar-accent/60 font-medium"
                                    },
                                    onmouseenter: move |e| {
                                        if (drag_ctx.active)().is_some() {
                                            e.stop_propagation();
                                            let mut hov = drag_ctx.hover_folder;
                                            hov.set(Some(drag_over_p.clone()));
                                        }
                                    },
                                    onmouseleave: move |_| {
                                        if (drag_ctx.hover_folder)().as_ref() == Some(&drag_leave_p) {
                                            let mut hov = drag_ctx.hover_folder;
                                            hov.set(None);
                                        }
                                    },
                                    onmouseup: move |e| {
                                        if let Some(src) = (drag_ctx.active)() {
                                            e.stop_propagation();
                                            let mut pend = drag_ctx.pending;
                                            let mut act = drag_ctx.active;
                                            let mut hov = drag_ctx.hover_folder;
                                            pend.set(None);
                                            act.set(None);
                                            hov.set(None);
                                            state.move_document_to_folder(src, Some(drop_p.clone()));
                                        }
                                    },
                                    button {
                                        r#type: "button",
                                        class: "flex-1 flex items-center gap-1.5 min-w-0 text-left",
                                        onclick: move |_| state.toggle_folder_collapsed(toggle_path.clone()),
                                        span { class: "text-muted-foreground w-4 shrink-0 flex items-center",
                                            if expanded { ChevronDownIcon { size: 14 } } else { ChevronRightIcon { size: 14 } }
                                        }
                                        span { class: "truncate", "{name}" }
                                    }
                                    div { class: "opacity-0 group-hover:opacity-100 flex items-center gap-0.5 shrink-0 transition-opacity",
                                        button {
                                            r#type: "button",
                                            title: "New note in folder",
                                            class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                            onclick: move |_| {
                                                state.collapsed_folders.write().remove(&folder_note);
                                                state.create_untitled_note_in(Some(folder_note.clone()));
                                            },
                                            PlusIcon { size: 14 }
                                        }
                                        button {
                                            r#type: "button",
                                            title: "Rename folder",
                                            class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                            onclick: move |_| {
                                                rename_draft.set(folder_rename_btn.clone());
                                                renaming.set(true);
                                            },
                                            PencilIcon { size: 14 }
                                        }
                                        button {
                                            r#type: "button",
                                            title: "Delete folder",
                                            class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive",
                                            onclick: move |_| state.delete_folder(folder_del.clone()),
                                            TrashIcon { size: 14 }
                                        }
                                    }
                                }
                            }
                            ContextMenuContent { class: "min-w-52 rounded-lg p-1.5 shadow-xl text-xs",
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| {
                                        state.collapsed_folders.write().remove(&folder_note_ctx);
                                        state.create_untitled_note_in(Some(folder_note_ctx.clone()));
                                    },
                                    FilePlusIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "New note" }
                                }
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| {
                                        state.create_untitled_folder_in(Some(folder_sub_ctx.clone()));
                                    },
                                    FolderPlusIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "New folder" }
                                }
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| {
                                        state.collapsed_folders.write().remove(&folder_canvas_ctx);
                                        state.create_untitled_canvas_in(Some(folder_canvas_ctx.clone()));
                                    },
                                    GridIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "New canvas" }
                                }
                                ContextMenuSeparator {}
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| state.toggle_folder_collapsed(folder_toggle_ctx.clone()),
                                    if expanded {
                                        ChevronDownIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    } else {
                                        ChevronRightIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    }
                                    span { if expanded { "Collapse folder" } else { "Expand folder" } }
                                }
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| {
                                        rename_draft.set(folder_rename_ctx.clone());
                                        renaming.set(true);
                                    },
                                    PencilIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "Rename..." }
                                }
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| state.show_in_system_explorer(&folder_explore_ctx),
                                    FolderOpenIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "Show in system explorer" }
                                }
                                ContextMenuSeparator {}
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md text-destructive focus:text-destructive cursor-pointer",
                                    onclick: move |_| state.delete_folder(folder_del_ctx.clone()),
                                    TrashIcon { size: 15, class: "shrink-0" }
                                    span { "Delete folder" }
                                }
                            }
                        }
                    }
                    if expanded {
                        div { class: "mt-[2px] space-y-[2px]",
                            for child in children {
                                VaultTreeItem { node: child, depth: depth + 1 }
                            }
                        }
                    }
                }
            }
        }
        VaultNode::Note {
            name,
            relative_path,
            kind: _,
        } => {
            let is_active = (state.active_note_path)().as_ref() == Some(&relative_path);
            let click_path = relative_path.clone();
            let open_tab_ctx = relative_path.clone();
            let dup_ctx = relative_path.clone();
            let bm_ctx = relative_path.clone();
            let is_bm = state.is_bookmarked(&relative_path);
            let rel_copy_str = relative_path.display().to_string();
            let full_copy_str = (state.vault)()
                .map(|v| v.root_path.join(&relative_path).display().to_string())
                .unwrap_or_else(|| rel_copy_str.clone());
            let default_app_ctx = relative_path.clone();
            let explore_ctx = relative_path.clone();
            let rename_path = relative_path.clone();
            let rename_path_blur = relative_path.clone();
            let del_path = relative_path.clone();
            let del_ctx_path = relative_path.clone();
            let move_root_path = relative_path.clone();
            let in_subfolder = relative_path
                .parent()
                .is_some_and(|p| !p.as_os_str().is_empty());
            let drag_path = relative_path.clone();
            let stem_for_rename = relative_path
                .file_stem()
                .or_else(|| relative_path.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or(&name)
                .to_string();
            let stem_for_ctx = stem_for_rename.clone();
            rsx! {
                if renaming() {
                    div {
                        style: "padding-left: {indent_px + 14}px;",
                        class: "pr-2 py-0.5",
                        Input {
                            onmounted: move |evt: MountedEvent| {
                                spawn(async move {
                                    let _ = evt.set_focus(true).await;
                                });
                            },
                            class: "h-7 px-2 py-1 text-sm ring-1 ring-primary",
                            value: rename_draft(),
                            on_value_change: move |val| rename_draft.set(val),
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
                    ContextMenu {
                        ContextMenuTrigger { class: "w-full",
                            div {
                                style: "padding-left: {indent_px + 14}px;",
                                onmousedown: move |e| {
                                    if e.data().trigger_button() == Some(MouseButton::Primary) {
                                        let c = e.client_coordinates();
                                        let mut pend = drag_ctx.pending;
                                        pend.set(Some((drag_path.clone(), c.x, c.y)));
                                    }
                                },
                                class: if is_active {
                                    "group w-full flex items-center justify-between gap-1 py-2 pr-2 rounded-md text-sm bg-sidebar-accent text-sidebar-accent-foreground font-medium"
                                } else {
                                    "group w-full flex items-center justify-between gap-1 py-2 pr-2 rounded-md text-sm text-sidebar-foreground/80 hover:bg-sidebar-accent/60"
                                },
                                button {
                                    r#type: "button",
                                    class: "flex-1 flex items-center gap-1.5 min-w-0 text-left",
                                    onclick: move |_| state.open_note(click_path.clone()),
                                    span { class: "truncate", "{stem_for_rename}" }
                                }
                                div { class: "opacity-0 group-hover:opacity-100 flex items-center gap-0.5 shrink-0 transition-opacity",
                                    button {
                                        r#type: "button",
                                        title: "Rename",
                                        class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                        onclick: move |_| {
                                            rename_draft.set(stem_for_rename.clone());
                                            renaming.set(true);
                                        },
                                        PencilIcon { size: 14 }
                                    }
                                    button {
                                        r#type: "button",
                                        title: "Delete file",
                                        class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive",
                                        onclick: move |_| state.delete_document(del_path.clone()),
                                        TrashIcon { size: 14 }
                                    }
                                }
                            }
                        }
                        ContextMenuContent { class: "min-w-52 rounded-lg p-1.5 shadow-xl text-xs",
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| state.open_in_new_tab(open_tab_ctx.clone()),
                                FilePlusIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Open in new tab" }
                            }
                            ContextMenuSeparator {}
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| {
                                    rename_draft.set(stem_for_ctx.clone());
                                    renaming.set(true);
                                },
                                PencilIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Rename..." }
                            }
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| {
                                    state.duplicate_document(dup_ctx.clone());
                                },
                                CopyIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Make a copy" }
                            }
                            if in_subfolder {
                                ContextMenuItem {
                                    class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                    onclick: move |_| {
                                        state.move_document_to_folder(move_root_path.clone(), None);
                                    },
                                    FolderOpenIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                    span { "Move to vault root" }
                                }
                            }
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| {
                                    state.toggle_bookmark(bm_ctx.clone());
                                },
                                StarIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { if is_bm { "Remove bookmark" } else { "Bookmark" } }
                            }
                            ContextMenuSeparator {}
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| {
                                    if let Ok(json_p) = serde_json::to_string(&rel_copy_str) {
                                        let _ = document::eval(&format!(
                                            "navigator.clipboard && navigator.clipboard.writeText({json_p});"
                                        ));
                                    }
                                    state.notify("Copied relative path");
                                },
                                LinkIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Copy relative path" }
                            }
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| {
                                    if let Ok(json_p) = serde_json::to_string(&full_copy_str) {
                                        let _ = document::eval(&format!(
                                            "navigator.clipboard && navigator.clipboard.writeText({json_p});"
                                        ));
                                    }
                                    state.notify("Copied full path");
                                },
                                CopyIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Copy path" }
                            }
                            ContextMenuSeparator {}
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| state.open_in_default_app(&default_app_ctx),
                                LinkOutIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Open in default app" }
                            }
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md cursor-pointer",
                                onclick: move |_| state.show_in_system_explorer(&explore_ctx),
                                FolderOpenIcon { size: 15, class: "text-muted-foreground shrink-0" }
                                span { "Show in system explorer" }
                            }
                            ContextMenuSeparator {}
                            ContextMenuItem {
                                class: "flex items-center gap-2.5 px-2.5 py-1.5 rounded-md text-destructive focus:text-destructive cursor-pointer",
                                onclick: move |_| state.delete_document(del_ctx_path.clone()),
                                TrashIcon { size: 15, class: "shrink-0" }
                                span { "Delete file" }
                            }
                        }
                    }
                }
            }
        }
    }
}
