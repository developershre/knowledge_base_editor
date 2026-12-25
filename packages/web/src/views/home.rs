use dioxus::prelude::*;
use mindvault_core::{parse_document_blocks, BlockKind};
use ui::icons::{
    ArrowLeftIcon, ArrowRightIcon, CloseIcon, FilePlusIcon, FolderIcon, LinkIcon, LinkOutIcon,
    ListTreeIcon, MoonIcon, NetworkIcon, PanelLeftIcon, PanelRightIcon, PlusIcon, SearchIcon,
    SunIcon, TagIcon, TrashIcon,
};

use crate::state::{ActivePage, EditorMode, LeftPanel, RightPanel, WebState};
use crate::views::{CanvasView, DocumentView, GraphView};

#[component]
pub fn Home() -> Element {
    let mut state = use_context::<WebState>();
    let dark = (state.dark_mode)();
    let left_open = (state.left_sidebar_open)();
    let right_open = (state.right_sidebar_open)();
    let left_panel = (state.left_panel)();
    let right_panel = (state.right_panel)();
    let page = (state.active_page)();
    let mode = (state.editor_mode)();
    let tabs = (state.open_tabs)();
    let active_idx = (state.active_tab_index)();
    let notes = (state.notes)();
    let active_note = state.active_note();
    let query = (state.search_query)();
    let selected_tag = (state.selected_tag)();

    let mut title_draft = use_signal(String::new);
    let mut tracked_path = use_signal(|| Option::<String>::None);
    let cur_path = active_note.as_ref().map(|n| n.path.clone());
    if tracked_path() != cur_path {
        tracked_path.set(cur_path.clone());
        title_draft.set(
            active_note
                .as_ref()
                .map(|n| n.title.clone())
                .unwrap_or_default(),
        );
    }

    let theme = if dark { "dark " } else { "" };
    let words = active_note
        .as_ref()
        .map(|n| n.content.split_whitespace().count())
        .unwrap_or(0);
    let can_prev = active_idx > 0;
    let can_next = active_idx + 1 < tabs.len();
    let vault_name = (state.vault_name)();
    let vault_loaded = (state.vault_loaded)();
    let mut new_vault_input = use_signal(|| "My Vault".to_string());

    if vault_loaded && vault_name.is_none() {
        return rsx! {
            div { class: "{theme}web-app h-screen w-screen overflow-hidden flex items-center justify-center bg-background text-foreground p-6",
                div { class: "w-full max-w-md rounded-xl border border-border bg-card p-6 space-y-5 shadow-lg",
                    div { class: "flex flex-col items-center text-center gap-2",
                        img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-12 w-12 rounded-xl" }
                        h1 { class: "text-xl font-semibold tracking-tight", "Create your Orynthia Web Vault" }
                        p { class: "text-xs text-muted-foreground",
                            "Web mode supports one local browser vault persisted in IndexedDB."
                        }
                    }
                    div { class: "space-y-3",
                        input {
                            r#type: "text",
                            placeholder: "Vault name...",
                            class: "w-full h-9 rounded-md border border-border bg-background px-3 text-sm outline-none focus:ring-1 focus:ring-primary",
                            value: "{new_vault_input}",
                            oninput: move |e| new_vault_input.set(e.value()),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    state.create_single_vault(new_vault_input());
                                }
                            },
                        }
                        button {
                            r#type: "button",
                            class: "w-full h-9 rounded-md bg-primary text-primary-foreground text-sm font-medium hover:opacity-90 cursor-pointer",
                            onclick: move |_| {
                                state.create_single_vault(new_vault_input());
                            },
                            "Create Vault"
                        }
                    }
                }
            }
        };
    }

    rsx! {
        div {
            class: "{theme}web-app h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground",

            // Top Workspace Bar with Connected Obsidian-style Tabs
            header {
                class: "h-10 w-full shrink-0 bg-muted/40 border-b border-border flex items-center select-none z-30",
                if left_open {
                    div {
                        class: "w-[248px] h-full shrink-0 bg-sidebar border-r border-sidebar-border px-2.5 flex items-center justify-between",
                        div { class: "flex items-center gap-1.5",
                            div { class: "h-7 w-7 rounded inline-flex items-center justify-center",
                                img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-4 w-4 rounded-sm" }
                            }
                            button {
                                r#type: "button",
                                title: "Explorer",
                                class: if left_panel == LeftPanel::Explorer { "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground" } else { "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground" },
                                onclick: move |_| state.left_panel.set(LeftPanel::Explorer),
                                FolderIcon { size: 16 }
                            }
                            button {
                                r#type: "button",
                                title: "Search",
                                class: if left_panel == LeftPanel::Search { "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground" } else { "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground" },
                                onclick: move |_| state.left_panel.set(LeftPanel::Search),
                                SearchIcon { size: 16 }
                            }
                            button {
                                r#type: "button",
                                title: "Tags",
                                class: if left_panel == LeftPanel::Tags { "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground" } else { "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground" },
                                onclick: move |_| state.left_panel.set(LeftPanel::Tags),
                                TagIcon { size: 16 }
                            }
                        }
                        button {
                            r#type: "button",
                            title: "Collapse Left Sidebar",
                            class: "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground",
                            onclick: move |_| state.left_sidebar_open.set(false),
                            PanelLeftIcon { size: 16 }
                        }
                    }
                } else {
                    div { class: "h-full px-2.5 flex items-center gap-1.5",
                        img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-4 w-4 rounded-sm" }
                        button {
                            r#type: "button",
                            title: "Expand Left Sidebar",
                            class: "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                            onclick: move |_| state.left_sidebar_open.set(true),
                            PanelLeftIcon { size: 16 }
                        }
                    }
                }

                // Connected Browser-style Tab Strip
                div { class: "flex-1 h-full flex items-end min-w-0 pl-1.5",
                    div { class: "flex items-end gap-0.5 max-w-[72%] h-full pt-1.5",
                        for (idx, tab) in tabs.iter().enumerate() {
                            {
                                let is_active = idx == active_idx && matches!(page, ActivePage::Workspace | ActivePage::Canvas);
                                let label = tab.label().to_string();
                                rsx! {
                                    div {
                                        key: "{idx}-{label}",
                                        class: if is_active {
                                            "group h-full min-w-40 max-w-56 shrink-0 px-3 rounded-t-lg bg-background border-t border-l border-r border-border flex items-center justify-between gap-2 text-xs text-foreground cursor-pointer relative z-10 translate-y-[1px] pb-[1px]"
                                        } else {
                                            "group h-[calc(100%-2px)] min-w-32 max-w-48 shrink-0 px-3 rounded-t-lg hover:bg-background/50 flex items-center justify-between gap-2 text-xs text-muted-foreground cursor-pointer transition-colors"
                                        },
                                        onclick: move |_| state.select_tab(idx),
                                        span { class: "truncate", "{label}" }
                                        button {
                                            r#type: "button",
                                            title: "Close tab",
                                            class: "h-4 w-4 rounded inline-flex items-center justify-center opacity-55 hover:opacity-100 hover:bg-accent shrink-0",
                                            onclick: move |e: MouseEvent| {
                                                e.stop_propagation();
                                                state.close_tab(idx);
                                            },
                                            CloseIcon { size: 12 }
                                        }
                                    }
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            title: "New tab",
                            class: "h-7 w-7 mb-0.5 ml-0.5 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent/70 hover:text-foreground shrink-0",
                            onclick: move |_| state.new_tab(),
                            PlusIcon { size: 16 }
                        }
                    }
                }

                // Right Controls: Graph, Theme, Right Sidebar Toggle
                div { class: "flex items-center gap-0.5 px-2 shrink-0",
                    button {
                        r#type: "button",
                        title: "Knowledge Graph",
                        class: if page == ActivePage::Graph { "h-7 w-7 rounded inline-flex items-center justify-center bg-accent text-foreground" } else { "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground" },
                        onclick: move |_| {
                            if page == ActivePage::Graph {
                                state.active_page.set(ActivePage::Workspace);
                            } else {
                                state.active_page.set(ActivePage::Graph);
                            }
                        },
                        NetworkIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "Toggle Theme",
                        class: "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.dark_mode.set(!dark),
                        if dark { SunIcon { size: 16 } } else { MoonIcon { size: 16 } }
                    }
                    button {
                        r#type: "button",
                        title: "Toggle Right Panel",
                        class: "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.right_sidebar_open.set(!right_open),
                        PanelRightIcon { size: 16 }
                    }
                }
            }

            // Main 3-Pane Body
            div { class: "flex-1 flex min-h-0 overflow-hidden",
                if left_open {
                    aside { class: "w-[248px] shrink-0 border-r border-sidebar-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",
                        match left_panel {
                            LeftPanel::Explorer => rsx! {
                                div { class: "h-10 px-3 flex items-center justify-between text-sm text-muted-foreground",
                                    span { class: "font-medium text-foreground/80", "Explorer" }
                                    div { class: "flex items-center gap-0.5",
                                        button {
                                            r#type: "button",
                                            title: "New Note",
                                            class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                            onclick: move |_| state.create_untitled_note(),
                                            FilePlusIcon { size: 16 }
                                        }
                                        button {
                                            r#type: "button",
                                            title: "New Canvas",
                                            class: "h-7 w-7 rounded inline-flex items-center justify-center hover:bg-sidebar-accent hover:text-foreground",
                                            onclick: move |_| state.create_untitled_canvas(),
                                            NetworkIcon { size: 16 }
                                        }
                                    }
                                }
                                div { class: "flex-1 min-h-0 overflow-y-auto px-1.5 pb-2 space-y-0.5",
                                    for note in notes {
                                        {
                                            let is_sel = cur_path.as_deref() == Some(note.path.as_str());
                                            let open_p = note.path.clone();
                                            let del_p = note.path.clone();
                                            let badge = note.kind.badge_label();
                                            rsx! {
                                                div {
                                                    key: "{note.path}",
                                                    class: if is_sel {
                                                        "group w-full flex items-center justify-between gap-1 px-2 py-1 rounded-md text-sm bg-sidebar-accent text-sidebar-accent-foreground font-medium"
                                                    } else {
                                                        "group w-full flex items-center justify-between gap-1 px-2 py-1 rounded-md text-sm text-sidebar-foreground/80 hover:bg-sidebar-accent/60"
                                                    },
                                                    button {
                                                        r#type: "button",
                                                        class: "flex-1 flex items-center justify-between gap-1.5 min-w-0 text-left",
                                                        onclick: move |_| state.open_note(open_p.clone()),
                                                        span { class: "truncate", "{note.path}" }
                                                        if badge != "MD" {
                                                            span { class: "text-[10px] uppercase px-1 rounded bg-muted/80 text-muted-foreground shrink-0", "{badge}" }
                                                        }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        title: "Delete file",
                                                        class: "opacity-0 group-hover:opacity-100 h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive",
                                                        onclick: move |_| state.delete_note(&del_p),
                                                        TrashIcon { size: 14 }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                            LeftPanel::Search => {
                                let hits = state.search_vault(&query);
                                rsx! {
                                    div { class: "flex-1 flex flex-col min-h-0 p-2.5 gap-2",
                                        div { class: "relative flex items-center",
                                            input {
                                                r#type: "text",
                                                value: "{query}",
                                                placeholder: "Search...",
                                                class: "w-full h-9 rounded-md border border-border bg-background px-2.5 pr-8 text-sm outline-none focus:ring-1 focus:ring-primary",
                                                oninput: move |e| state.search_query.set(e.value()),
                                            }
                                            if !query.is_empty() {
                                                button {
                                                    r#type: "button",
                                                    class: "absolute right-2 h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground",
                                                    onclick: move |_| state.search_query.set(String::new()),
                                                    CloseIcon { size: 14 }
                                                }
                                            }
                                        }
                                        if query.trim().is_empty() {
                                            p { class: "px-1 pt-2 text-sm text-muted-foreground",
                                                "Type to search note titles, content, and tags."
                                            }
                                        } else if hits.is_empty() {
                                            p { class: "px-1 pt-2 text-sm text-muted-foreground", "No matches found." }
                                        } else {
                                            div { class: "flex-1 min-h-0 overflow-y-auto space-y-1",
                                                for hit in hits {
                                                    {
                                                        let open_p = hit.path.clone();
                                                        rsx! {
                                                            button {
                                                                r#type: "button",
                                                                class: "w-full flex flex-col items-start gap-0.5 px-2 py-1.5 rounded-md text-left hover:bg-sidebar-accent/60",
                                                                onclick: move |_| state.open_note(open_p.clone()),
                                                                span { class: "text-sm font-medium truncate w-full", "{hit.title}" }
                                                                if !hit.snippet.is_empty() {
                                                                    span { class: "text-xs text-muted-foreground line-clamp-2", "{hit.snippet}" }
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
                            LeftPanel::Tags => {
                                let tags = state.all_tags();
                                let tag_notes = selected_tag.as_deref().map(|t| state.notes_with_tag(t)).unwrap_or_default();
                                rsx! {
                                    div { class: "h-10 px-3 flex items-center justify-between text-sm font-medium text-foreground/80",
                                        span { "Tags" }
                                        if selected_tag.is_some() {
                                            button { r#type: "button", class: "text-xs text-primary hover:underline", onclick: move |_| state.selected_tag.set(None), "Clear" }
                                        }
                                    }
                                    div { class: "flex-1 min-h-0 overflow-y-auto px-2 pb-2 space-y-2",
                                        for tag in tags {
                                            {
                                                let tname = tag.name.clone();
                                                let is_sel = selected_tag.as_deref() == Some(tname.as_str());
                                                rsx! {
                                                    button {
                                                        r#type: "button",
                                                        class: if is_sel { "w-full flex items-center justify-between px-2 py-1 rounded-md text-sm bg-sidebar-accent" } else { "w-full flex items-center justify-between px-2 py-1 rounded-md text-sm hover:bg-sidebar-accent/60" },
                                                        onclick: move |_| state.selected_tag.set(if is_sel { None } else { Some(tname.clone()) }),
                                                        span { class: "text-primary font-mono", "#{tag.name}" }
                                                        span { class: "text-xs text-muted-foreground", "{tag.count}" }
                                                    }
                                                }
                                            }
                                        }
                                        if let Some(sel) = selected_tag {
                                            div { class: "pt-2 border-t border-sidebar-border space-y-1",
                                                div { class: "px-1 text-xs text-muted-foreground", "Notes with #{sel}" }
                                                for n in tag_notes {
                                                    {
                                                        let open_p = n.path.clone();
                                                        rsx! {
                                                            button { r#type: "button", class: "w-full text-left px-2 py-1 rounded text-sm hover:bg-sidebar-accent/60 truncate", onclick: move |_| state.open_note(open_p.clone()), "{n.title}" }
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
                }

                // Center Workspace
                section { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
                    match page {
                        ActivePage::Graph => rsx! { GraphView {} },
                        ActivePage::Canvas => rsx! { CanvasView {} },
                        ActivePage::Workspace => rsx! {
                            div { class: "h-10 shrink-0 px-3 flex items-center justify-between text-xs",
                                div { class: "flex items-center gap-2 text-muted-foreground min-w-0",
                                    div { class: "flex items-center gap-0.5",
                                        button { r#type: "button", disabled: !can_prev, class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35", onclick: move |_| if can_prev { state.select_tab(active_idx - 1); }, ArrowLeftIcon { size: 16 } }
                                        button { r#type: "button", disabled: !can_next, class: "h-6 w-6 rounded inline-flex items-center justify-center hover:bg-accent disabled:opacity-35", onclick: move |_| if can_next { state.select_tab(active_idx + 1); }, ArrowRightIcon { size: 16 } }
                                    }
                                    if let Some(note) = &active_note {
                                        {
                                            let old_p = note.path.clone();
                                            let old_p_blur = note.path.clone();
                                            rsx! {
                                                input {
                                                    r#type: "text",
                                                    class: "min-w-28 max-w-64 rounded px-1.5 py-0.5 bg-transparent hover:bg-muted/60 focus:bg-muted/80 focus:ring-1 focus:ring-primary text-xs font-medium text-foreground/90 outline-none",
                                                    value: "{title_draft}",
                                                    oninput: move |e| {
                                                        let val = e.value();
                                                        title_draft.set(val.clone());
                                                        state.rename_note(&old_p, &val);
                                                        tracked_path.set(state.active_note().map(|n| n.path));
                                                    },
                                                    onblur: move |_| {
                                                        state.rename_note(&old_p_blur, &title_draft());
                                                        tracked_path.set(None);
                                                    },
                                                }
                                                span { class: "text-[10px] px-1.5 py-0 rounded border border-border", "{note.kind.badge_label()}" }
                                            }
                                        }
                                    } else {
                                        span { class: "text-foreground/90 font-medium", "New tab" }
                                    }
                                }

                                if active_note.is_some() {
                                    div { class: "flex items-center gap-1",
                                        button { r#type: "button", class: if mode == EditorMode::Hybrid { "h-6 px-2 rounded-md text-xs bg-accent" } else { "h-6 px-2 rounded-md text-xs text-muted-foreground hover:bg-accent" }, onclick: move |_| state.editor_mode.set(EditorMode::Hybrid), "Preview" }
                                        button { r#type: "button", class: if mode == EditorMode::Split { "h-6 px-2 rounded-md text-xs bg-accent" } else { "h-6 px-2 rounded-md text-xs text-muted-foreground hover:bg-accent" }, onclick: move |_| state.editor_mode.set(EditorMode::Split), "Split" }
                                        button { r#type: "button", class: if mode == EditorMode::Source { "h-6 px-2 rounded-md text-xs bg-accent" } else { "h-6 px-2 rounded-md text-xs text-muted-foreground hover:bg-accent" }, onclick: move |_| state.editor_mode.set(EditorMode::Source), "Source" }
                                    }
                                }
                            }

                            if active_note.is_some() {
                                DocumentView {}
                            } else {
                                div { class: "flex-1 flex items-center justify-center p-6 min-h-0",
                                    div { class: "w-full max-w-xs space-y-4 text-center",
                                        div { class: "flex flex-col items-center gap-1.5",
                                            img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-8 w-8 rounded-lg" }
                                            h1 { class: "text-base font-semibold", "Orynthia Web" }
                                        }
                                        div { class: "space-y-1 text-left",
                                            button { r#type: "button", class: "w-full rounded-lg px-3 py-2 flex items-center gap-2.5 text-xs hover:bg-accent/60", onclick: move |_| state.create_untitled_note(), FilePlusIcon { size: 16, class: "text-primary" } "New note" }
                                            button { r#type: "button", class: "w-full rounded-lg px-3 py-2 flex items-center gap-2.5 text-xs hover:bg-accent/60", onclick: move |_| state.create_untitled_canvas(), NetworkIcon { size: 16, class: "text-primary" } "New canvas" }
                                            button { r#type: "button", class: "w-full rounded-lg px-3 py-2 flex items-center gap-2.5 text-xs hover:bg-accent/60", onclick: move |_| { state.left_sidebar_open.set(true); state.left_panel.set(LeftPanel::Search); }, SearchIcon { size: 16, class: "text-muted-foreground" } "Search vault" }
                                            button { r#type: "button", class: "w-full rounded-lg px-3 py-2 flex items-center gap-2.5 text-xs hover:bg-accent/60", onclick: move |_| state.active_page.set(ActivePage::Graph), NetworkIcon { size: 16, class: "text-muted-foreground" } "Knowledge graph" }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }

                // Right Metadata Sidebar
                if right_open {
                    aside { class: "w-[268px] shrink-0 border-l border-sidebar-border bg-sidebar text-sidebar-foreground flex flex-col min-h-0 select-none",
                        div { class: "h-10 px-2.5 border-b border-sidebar-border flex items-center gap-1.5",
                            button { r#type: "button", title: "Backlinks", class: if right_panel == RightPanel::Backlinks { "h-7 w-7 rounded inline-flex items-center justify-center bg-sidebar-accent" } else { "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60" }, onclick: move |_| state.right_panel.set(RightPanel::Backlinks), LinkIcon { size: 16 } }
                            button { r#type: "button", title: "Outgoing links", class: if right_panel == RightPanel::Outgoing { "h-7 w-7 rounded inline-flex items-center justify-center bg-sidebar-accent" } else { "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60" }, onclick: move |_| state.right_panel.set(RightPanel::Outgoing), LinkOutIcon { size: 16 } }
                            button { r#type: "button", title: "Properties", class: if right_panel == RightPanel::Properties { "h-7 w-7 rounded inline-flex items-center justify-center bg-sidebar-accent" } else { "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60" }, onclick: move |_| state.right_panel.set(RightPanel::Properties), TagIcon { size: 16 } }
                            button { r#type: "button", title: "Outline", class: if right_panel == RightPanel::Outline { "h-7 w-7 rounded inline-flex items-center justify-center bg-sidebar-accent" } else { "h-7 w-7 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60" }, onclick: move |_| state.right_panel.set(RightPanel::Outline), ListTreeIcon { size: 16 } }
                        }
                        div { class: "flex-1 overflow-y-auto p-2.5 space-y-2 text-sm",
                            match right_panel {
                                RightPanel::Backlinks => {
                                    let items = cur_path.as_deref().map(|p| state.backlinks_for(p)).unwrap_or_default();
                                    rsx! {
                                        div { class: "rounded-lg bg-muted/70 px-2.5 py-1 flex items-center justify-between font-medium",
                                            span { "Linked mentions" }
                                            span { class: "text-muted-foreground", "{items.len()}" }
                                        }
                                        if items.is_empty() {
                                            p { class: "px-2 pt-2 text-muted-foreground", "No backlinks found." }
                                        } else {
                                            for (bp, btitle) in items {
                                                {
                                                    let open_p = bp.clone();
                                                    rsx! { button { r#type: "button", class: "w-full text-left px-2 py-1 rounded hover:bg-sidebar-accent/60 truncate", onclick: move |_| state.open_note(open_p.clone()), "{btitle}" } }
                                                }
                                            }
                                        }
                                    }
                                }
                                RightPanel::Outgoing => {
                                    let items = cur_path.as_deref().map(|p| state.outgoing_links_for(p)).unwrap_or_default();
                                    rsx! {
                                        div { class: "rounded-lg bg-muted/70 px-2.5 py-1 flex items-center justify-between font-medium",
                                            span { "Outgoing links" }
                                            span { class: "text-muted-foreground", "{items.len()}" }
                                        }
                                        if items.is_empty() {
                                            p { class: "px-2 pt-2 text-muted-foreground", "No outgoing WikiLinks." }
                                        } else {
                                            for link in items {
                                                {
                                                    let tgt = link.clone();
                                                    rsx! { button { r#type: "button", class: "w-full text-left px-2 py-1 rounded hover:bg-sidebar-accent/60 text-primary truncate", onclick: move |_| state.open_wikilink(&tgt), "[[{link}]]" } }
                                                }
                                            }
                                        }
                                    }
                                }
                                RightPanel::Properties => {
                                    let tags = cur_path.as_deref().map(|p| state.tags_for(p)).unwrap_or_default();
                                    rsx! {
                                        div { class: "rounded-lg bg-muted/70 px-2.5 py-1 flex items-center justify-between font-medium",
                                            span { "Tags" }
                                            span { class: "text-muted-foreground", "{tags.len()}" }
                                        }
                                        if tags.is_empty() {
                                            p { class: "px-2 pt-2 text-muted-foreground", "No tags in this document." }
                                        } else {
                                            div { class: "flex flex-wrap gap-1 pt-1",
                                                for t in tags {
                                                    span { class: "px-2 py-0.5 rounded bg-primary/15 text-primary font-mono text-xs", "#{t}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                RightPanel::Outline => {
                                    let headings: Vec<(u8, String)> = active_note.as_ref().map(|n| {
                                        parse_document_blocks(n.kind, &n.content)
                                            .into_iter()
                                            .filter_map(|b| match b.kind {
                                                BlockKind::Heading { level, text } => Some((level, text)),
                                                _ => None,
                                            })
                                            .collect()
                                    }).unwrap_or_default();
                                    rsx! {
                                        div { class: "rounded-lg bg-muted/70 px-2.5 py-1 flex items-center justify-between font-medium",
                                            span { "Outline" }
                                            span { class: "text-muted-foreground", "{headings.len()}" }
                                        }
                                        if headings.is_empty() {
                                            p { class: "px-2 pt-2 text-muted-foreground", "No headings in this document." }
                                        } else {
                                            for (lvl, txt) in headings {
                                                div {
                                                    style: "padding-left: {(lvl.saturating_sub(1) as usize) * 10 + 8}px;",
                                                    class: "py-1 text-foreground/85 truncate",
                                                    "{txt}"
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

            footer { class: "h-6 shrink-0 border-t border-border/60 bg-background px-3 flex items-center justify-between text-[11px] text-muted-foreground/80 select-none",
                span { class: "font-medium text-foreground/80",
                    {
                        let vname = vault_name.as_deref().unwrap_or("Vault");
                        if (state.indexeddb_ready)() {
                            format!("Orynthia Web · {vname} · IndexedDB")
                        } else {
                            format!("Orynthia Web · {vname} · Local Storage")
                        }
                    }
                }
                div { class: "flex items-center gap-3",
                    span { "{words} words" }
                    span { if dark { "Dark theme" } else { "Light theme" } }
                }
            }
        }
    }
}
