use dioxus::desktop::use_window;
use dioxus::prelude::*;
use ui::components::ui::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarTrigger,
};
use ui::icons::{
    CloseIcon, CodeIcon, FolderIcon, LinkIcon, LinkOutIcon, MaximizeIcon, MinimizeIcon,
    PanelLeftIcon, PanelRightIcon, PlusIcon, RestoreIcon, SearchIcon, SparklesIcon, TagIcon,
};

use crate::state::{ActivePage, LeftPanel, RightPanel, WorkspaceState};
use crate::views::open_settings_window;

/// Obsidian-style unified top bar: left sidebar icon tabs, document tab strip, drag area, and Windows controls.
#[component]
pub fn DesktopTitlebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();

    let win_drag = window.clone();
    let win_dbl = window.clone();
    let win_menu = window.clone();
    let win_exit = window.clone();

    let left_open = (state.left_sidebar_open)();
    let left_width = (state.left_sidebar_width)();
    let right_open = (state.right_sidebar_open)();
    let left_panel = (state.left_panel)();
    let right_panel = (state.right_panel)();
    let page = (state.active_page)();
    let tabs = (state.open_tabs)();
    let active_idx = (state.active_tab_index)();

    rsx! {
        header {
            "data-print-hide": "true",
            class: "h-12 w-full shrink-0 bg-muted/40 border-b border-border flex items-center select-none z-40",

            // Left sidebar header strip (matches left_sidebar_width when open)
            if left_open {
                div {
                    style: "width: {left_width}px;",
                    class: "h-full shrink-0 bg-sidebar border-r border-sidebar-border px-2.5 flex items-center justify-between",
                    div { class: "flex items-center gap-1.5",
                        Menubar { class: "h-8 border-none bg-transparent p-0 gap-0 shadow-none",
                            MenubarMenu {
                                value: "app-menu",
                                MenubarTrigger {
                                    class: "h-8 w-8 p-0 rounded inline-flex items-center justify-center hover:bg-sidebar-accent/70",
                                    img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-5 w-5 rounded-md" }
                                }
                                MenubarContent { class: "min-w-52",
                                    MenubarItem {
                                        onclick: move |_| {
                                            state.create_untitled_note();
                                        },
                                        "New Note"
                                        MenubarShortcut { "Ctrl+N" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| {
                                            state.create_untitled_canvas();
                                        },
                                        "New Canvas"
                                    }
                                    MenubarItem {
                                        onclick: move |_| {
                                            state.create_untitled_db_schema();
                                        },
                                        "New Database Schema"
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.active_page.set(ActivePage::Canvas),
                                        "Open Canvas Studio"
                                    }
                                    MenubarItem {
                                        onclick: move |_| {
                                            state.create_untitled_folder();
                                        },
                                        "New Folder"
                                        MenubarShortcut { "Ctrl+Shift+N" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.open_vault_dialog(),
                                        "Open Vault..."
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.save_active_note(),
                                        "Save"
                                        MenubarShortcut { "Ctrl+S" }
                                    }
                                    MenubarSeparator {}
                                    MenubarItem {
                                        onclick: move |_| state.undo_note(),
                                        "Undo"
                                        MenubarShortcut { "Ctrl+Z" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.redo_note(),
                                        "Redo"
                                        MenubarShortcut { "Ctrl+Y" }
                                    }
                                    MenubarSeparator {}
                                    MenubarItem {
                                        onclick: move |_| state.perform_edit_action("cut"),
                                        "Cut"
                                        MenubarShortcut { "Ctrl+X" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.perform_edit_action("copy"),
                                        "Copy"
                                        MenubarShortcut { "Ctrl+C" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.perform_edit_action("paste"),
                                        "Paste"
                                        MenubarShortcut { "Ctrl+V" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.perform_edit_action("select_all"),
                                        "Select All"
                                        MenubarShortcut { "Ctrl+A" }
                                    }
                                    MenubarSeparator {}
                                    MenubarItem {
                                        onclick: move |_| state.open_find_in_note(false),
                                        "Find in Note..."
                                        MenubarShortcut { "Ctrl+F" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.open_find_in_note(true),
                                        "Replace..."
                                        MenubarShortcut { "Ctrl+H" }
                                    }
                                    MenubarSeparator {}
                                    MenubarItem {
                                        onclick: move |_| state.open_db_builder_tab(),
                                        "Database Builder..."
                                        MenubarShortcut { "Ctrl+Shift+D" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| open_settings_window(&state, &win_menu),
                                        "Settings..."
                                        MenubarShortcut { "Ctrl+," }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.show_welcome_page.set(true),
                                        "Welcome Screen..."
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.about_open.set(true),
                                        "About Orynthia"
                                    }
                                    MenubarSeparator {}
                                    MenubarItem {
                                        destructive: true,
                                        onclick: move |_| win_exit.close(),
                                        "Exit"
                                        MenubarShortcut { "Alt+F4" }
                                    }
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            title: "Files",
                            class: if left_panel == LeftPanel::Explorer {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.left_panel.set(LeftPanel::Explorer),
                            FolderIcon { size: 16 }
                        }
                        button {
                            r#type: "button",
                            title: "Search",
                            class: if left_panel == LeftPanel::Search {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.left_panel.set(LeftPanel::Search),
                            SearchIcon { size: 16 }
                        }
                        button {
                            r#type: "button",
                            title: "Tags",
                            class: if left_panel == LeftPanel::Tags {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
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
                    img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-5 w-5 rounded-md" }
                    button {
                        r#type: "button",
                        title: "Expand Left Sidebar",
                        class: "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.left_sidebar_open.set(true),
                        PanelLeftIcon { size: 16 }
                    }
                }
            }

            // Connected Obsidian-style Tab Strip + Draggable Window Area
            div { class: "flex-1 h-full flex items-end min-w-0 pl-3",
                div { class: "flex items-end gap-0.5 max-w-[72%] h-full pt-1.5",
                    for (idx, tab) in tabs.iter().enumerate() {
                        {
                            let is_active = idx == active_idx && matches!(page, ActivePage::Workspace | ActivePage::Canvas | ActivePage::Assistant | ActivePage::DbBuilder);
                            let is_assistant_tab = matches!(tab, crate::state::TabItem::Assistant);
                            let is_db_tab = matches!(tab, crate::state::TabItem::DbBuilder);
                            let label = tab.label().to_string();
                            rsx! {
                                div {
                                    key: "{idx}-{label}",
                                    class: if is_active {
                                        "group h-full min-w-52 max-w-72 shrink-0 px-4 rounded-t-xl bg-background border-t border-l border-r border-border flex items-center justify-between gap-2.5 text-[13px] text-foreground cursor-pointer relative z-10 translate-y-[1px] pb-[1px]"
                                    } else {
                                        "group h-[calc(100%-2px)] min-w-44 max-w-64 shrink-0 px-4 rounded-t-xl hover:bg-background/50 flex items-center justify-between gap-2.5 text-[13px] text-muted-foreground cursor-pointer transition-colors"
                                    },
                                    onclick: move |_| state.select_tab(idx),
                                    if is_active {
                                        svg {
                                            class: "pointer-events-none",
                                            style: "position: absolute; left: -10px; bottom: 0; width: 10px; height: 10px;",
                                            view_box: "0 0 10 10",
                                            fill: "none",
                                            path {
                                                d: "M 0 9.5 A 9.5 9.5 0 0 0 9.5 0 L 10 0 L 10 10 L 0 10 Z",
                                                fill: "var(--background)",
                                            }
                                            path {
                                                d: "M 0 9.5 A 9.5 9.5 0 0 0 9.5 0",
                                                stroke: "var(--border)",
                                                stroke_width: "1",
                                            }
                                        }
                                        svg {
                                            class: "pointer-events-none",
                                            style: "position: absolute; right: -10px; bottom: 0; width: 10px; height: 10px;",
                                            view_box: "0 0 10 10",
                                            fill: "none",
                                            path {
                                                d: "M 0 0 L 0.5 0 A 9.5 9.5 0 0 0 10 9.5 L 10 10 L 0 10 Z",
                                                fill: "var(--background)",
                                            }
                                            path {
                                                d: "M 0.5 0 A 9.5 9.5 0 0 0 10 9.5",
                                                stroke: "var(--border)",
                                                stroke_width: "1",
                                            }
                                        }
                                    }
                                    span { class: "flex items-center gap-1.5 truncate",
                                        if is_assistant_tab {
                                            SparklesIcon { size: 13, class: "text-primary shrink-0" }
                                        } else if is_db_tab {
                                            CodeIcon { size: 13, class: "text-primary shrink-0" }
                                        }
                                        span { class: "truncate", "{label}" }
                                    }
                                    button {
                                        r#type: "button",
                                        title: "Close tab",
                                        class: "h-5 w-5 rounded inline-flex items-center justify-center opacity-55 hover:opacity-100 hover:bg-accent shrink-0",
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
                        style: "margin-left: 10px;",
                        class: "h-8 w-8 mb-0.5 rounded-lg inline-flex items-center justify-center text-muted-foreground hover:bg-accent/70 hover:text-foreground shrink-0",
                        onclick: move |_| state.new_tab(),
                        PlusIcon { size: 16 }
                    }
                }

                // Draggable empty space
                div {
                    class: "flex-1 h-full cursor-default",
                    onmousedown: move |_| {
                        win_drag.drag();
                    },
                    ondoubleclick: move |_| {
                        let next = !win_dbl.is_maximized();
                        win_dbl.set_maximized(next);
                    },
                }
            }

            // Right: Graph, Theme, Right Sidebar Toggle, and Windows Caption Buttons
            div { class: "flex items-center h-full shrink-0",
                div { class: "flex items-center gap-0.5 px-1.5",
                    button {
                        r#type: "button",
                        title: "Database Builder (Ctrl+Shift+D)",
                        class: if page == ActivePage::DbBuilder {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-primary"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| {
                            if page == ActivePage::DbBuilder {
                                state.active_page.set(ActivePage::Workspace);
                            } else {
                                state.open_db_builder_tab();
                            }
                        },
                        CodeIcon { size: 16 }
                    }

                    button {
                        r#type: "button",
                        title: "AI Assistant (Ctrl+Shift+A)",
                        class: if page == ActivePage::Assistant {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-primary"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| {
                            if page == ActivePage::Assistant {
                                state.active_page.set(ActivePage::Workspace);
                            } else {
                                state.open_assistant_tab();
                            }
                        },
                        SparklesIcon { size: 16 }
                    }

                    if right_open {
                        div { class: "h-4 w-px bg-border/70 mx-1" }

                        // Right Sidebar Panel Icons (shown only when right panel is open, matching left panel)
                        if (state.plugin_backlinks)() {
                            button {
                                r#type: "button",
                                title: "Backlinks",
                                class: if right_panel == RightPanel::Backlinks {
                                    "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-foreground"
                                } else {
                                    "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                                },
                                onclick: move |_| state.right_panel.set(RightPanel::Backlinks),
                                LinkIcon { size: 16 }
                            }
                        }
                        button {
                            r#type: "button",
                            title: "Outgoing Links",
                            class: if right_panel == RightPanel::Outgoing {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                            },
                            onclick: move |_| state.right_panel.set(RightPanel::Outgoing),
                            LinkOutIcon { size: 16 }
                        }
                        button {
                            r#type: "button",
                            title: "Tags & Properties",
                            class: if right_panel == RightPanel::Properties {
                                "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-foreground"
                            } else {
                                "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                            },
                            onclick: move |_| state.right_panel.set(RightPanel::Properties),
                            TagIcon { size: 16 }
                        }

                    }
                    button {
                        r#type: "button",
                        title: "Toggle Right Sidebar",
                        class: if right_open {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-foreground"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| state.right_sidebar_open.set(!right_open),
                        PanelRightIcon { size: 16 }
                    }
                }

                // Windows Caption Controls
                WindowCaptionControls {}
            }
        }
    }
}

/// Reusable custom Windows caption buttons (Minimize, Maximize/Restore, Close) for any frameless window.
#[component]
pub fn WindowCaptionControls() -> Element {
    let window = use_window();
    let mut is_maximized = use_signal(|| window.is_maximized());

    let win_min = window.clone();
    let win_max = window.clone();
    let win_close = window.clone();

    rsx! {
        div { class: "flex items-center h-full shrink-0",
            button {
                r#type: "button",
                title: "Minimize",
                aria_label: "Minimize",
                class: "h-full w-12 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground transition-colors",
                onclick: move |_| {
                    win_min.set_minimized(true);
                },
                MinimizeIcon { size: 14 }
            }
            button {
                r#type: "button",
                title: if is_maximized() { "Restore" } else { "Maximize" },
                aria_label: if is_maximized() { "Restore" } else { "Maximize" },
                class: "h-full w-12 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground transition-colors",
                onclick: move |_| {
                    let next = !win_max.is_maximized();
                    win_max.set_maximized(next);
                    is_maximized.set(next);
                },
                if is_maximized() {
                    RestoreIcon { size: 14 }
                } else {
                    MaximizeIcon { size: 14 }
                }
            }
            button {
                r#type: "button",
                title: "Close",
                aria_label: "Close",
                class: "h-full w-12 inline-flex items-center justify-center text-muted-foreground hover:bg-destructive hover:text-destructive-foreground transition-colors",
                onclick: move |_| {
                    win_close.close();
                },
                CloseIcon { size: 14 }
            }
        }
    }
}
