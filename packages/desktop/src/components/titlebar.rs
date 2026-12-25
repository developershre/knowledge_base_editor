use dioxus::desktop::use_window;
use dioxus::prelude::*;
use ui::components::ui::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarTrigger,
};
use ui::icons::{
    CloseIcon, FolderIcon, MaximizeIcon, MinimizeIcon, MoonIcon, NetworkIcon, PanelLeftIcon,
    PanelRightIcon, PlusIcon, RestoreIcon, SearchIcon, SparklesIcon, SunIcon, TagIcon,
};

use crate::state::{ActivePage, LeftPanel, WorkspaceState};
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
    let dark = (state.dark_mode)();
    let page = (state.active_page)();
    let tabs = (state.open_tabs)();
    let active_idx = (state.active_tab_index)();

    rsx! {
        header {
            class: "h-11 w-full shrink-0 bg-muted/40 border-b border-border flex items-center select-none z-40",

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
                            let is_active = idx == active_idx && matches!(page, ActivePage::Workspace | ActivePage::Canvas);
                            let label = tab.label().to_string();
                            rsx! {
                                div {
                                    key: "{idx}-{label}",
                                    class: if is_active {
                                        "group h-full min-w-44 max-w-64 shrink-0 px-3.5 rounded-t-xl bg-background border-t border-l border-r border-border flex items-center justify-between gap-2 text-xs text-foreground cursor-pointer relative z-10 translate-y-[1px] pb-[1px]"
                                    } else {
                                        "group h-[calc(100%-2px)] min-w-36 max-w-56 shrink-0 px-3.5 rounded-t-xl hover:bg-background/50 flex items-center justify-between gap-2 text-xs text-muted-foreground cursor-pointer transition-colors"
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
                                    span { class: "truncate", "{label}" }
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
                                state.active_page.set(ActivePage::Assistant);
                            }
                        },
                        SparklesIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: "Knowledge Graph",
                        class: if page == ActivePage::Graph || (page == ActivePage::Workspace && (state.graph_split_open)()) {
                            "h-8 w-8 rounded inline-flex items-center justify-center bg-accent text-foreground"
                        } else {
                            "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| {
                            if page == ActivePage::Graph {
                                state.active_page.set(ActivePage::Workspace);
                            } else if page == ActivePage::Workspace && (state.active_note_path)().is_some() {
                                let next = !(state.graph_split_open)();
                                state.graph_split_open.set(next);
                            } else {
                                state.active_page.set(ActivePage::Graph);
                            }
                        },
                        NetworkIcon { size: 16 }
                    }
                    button {
                        r#type: "button",
                        title: if dark { "Switch to Light Theme" } else { "Switch to Dark Theme" },
                        class: "h-8 w-8 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.set_dark_mode(!dark),
                        if dark {
                            SunIcon { size: 16 }
                        } else {
                            MoonIcon { size: 16 }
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
