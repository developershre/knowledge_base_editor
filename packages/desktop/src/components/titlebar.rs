use dioxus::desktop::use_window;
use dioxus::prelude::*;
use ui::components::ui::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut,
    MenubarTrigger,
};
use ui::icons::{
    CloseIcon, FolderIcon, MaximizeIcon, MindVaultLogo, MinimizeIcon, MoonIcon, NetworkIcon,
    PanelLeftIcon, PanelRightIcon, PlusIcon, RestoreIcon, SearchIcon, SunIcon, TagIcon,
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
            class: "h-10 w-full shrink-0 bg-muted/40 border-b border-border flex items-center select-none z-40",

            // Left sidebar header strip (matches left_sidebar_width when open)
            if left_open {
                div {
                    style: "width: {left_width}px;",
                    class: "h-full shrink-0 bg-sidebar border-r border-sidebar-border px-2.5 flex items-center justify-between",
                    div { class: "flex items-center gap-1.5",
                        Menubar { class: "h-7 border-none bg-transparent p-0 gap-0 shadow-none",
                            MenubarMenu {
                                value: "app-menu",
                                MenubarTrigger {
                                    class: "h-7 w-7 p-0 rounded-lg inline-flex items-center justify-center text-primary hover:bg-sidebar-accent/70",
                                    MindVaultLogo { size: 16 }
                                }
                                MenubarContent { class: "min-w-52",
                                    MenubarItem {
                                        onclick: move |_| state.new_note_dialog_open.set(true),
                                        "New Note"
                                        MenubarShortcut { "Ctrl+N" }
                                    }
                                    MenubarItem {
                                        onclick: move |_| state.new_folder_dialog_open.set(true),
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
                                        onclick: move |_| state.about_open.set(true),
                                        "About MindVault"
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
                                "h-7 w-7 rounded-md inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.left_panel.set(LeftPanel::Explorer),
                            FolderIcon { size: 15 }
                        }
                        button {
                            r#type: "button",
                            title: "Search",
                            class: if left_panel == LeftPanel::Search {
                                "h-7 w-7 rounded-md inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.left_panel.set(LeftPanel::Search),
                            SearchIcon { size: 15 }
                        }
                        button {
                            r#type: "button",
                            title: "Tags",
                            class: if left_panel == LeftPanel::Tags {
                                "h-7 w-7 rounded-md inline-flex items-center justify-center bg-sidebar-accent text-sidebar-accent-foreground"
                            } else {
                                "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground"
                            },
                            onclick: move |_| state.left_panel.set(LeftPanel::Tags),
                            TagIcon { size: 15 }
                        }
                    }

                    button {
                        r#type: "button",
                        title: "Collapse Left Sidebar",
                        class: "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-sidebar-accent/60 hover:text-foreground",
                        onclick: move |_| state.left_sidebar_open.set(false),
                        PanelLeftIcon { size: 15 }
                    }
                }
            } else {
                div { class: "h-full px-2.5 flex items-center gap-1.5",
                    MindVaultLogo { size: 16, class: "text-primary" }
                    button {
                        r#type: "button",
                        title: "Expand Left Sidebar",
                        class: "h-7 w-7 rounded-lg inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.left_sidebar_open.set(true),
                        PanelLeftIcon { size: 15 }
                    }
                }
            }

            // Capsule Tab Strip + Draggable Window Area
            div { class: "flex-1 h-full flex items-center min-w-0 pl-2 overflow-hidden",
                div { class: "flex items-center gap-1.5 max-w-[72%] h-full overflow-x-auto overflow-y-hidden",
                    for (idx, tab) in tabs.iter().enumerate() {
                        {
                            let is_active = idx == active_idx && page == ActivePage::Workspace;
                            let label = tab.label().to_string();
                            rsx! {
                                div {
                                    key: "{idx}-{label}",
                                    class: if is_active {
                                        "group h-7 shrink-0 px-3 rounded-lg bg-background border border-border/80 shadow-xs flex items-center gap-2 text-xs font-medium text-foreground cursor-pointer"
                                    } else {
                                        "group h-7 shrink-0 px-3 rounded-lg hover:bg-accent/60 flex items-center gap-2 text-xs text-muted-foreground cursor-pointer transition-colors"
                                    },
                                    onclick: move |_| state.select_tab(idx),
                                    span { class: "max-w-36 truncate", "{label}" }
                                    button {
                                        r#type: "button",
                                        title: "Close tab",
                                        class: "h-4 w-4 rounded-full inline-flex items-center justify-center opacity-55 hover:opacity-100 hover:bg-accent",
                                        onclick: move |e: MouseEvent| {
                                            e.stop_propagation();
                                            state.close_tab(idx);
                                        },
                                        CloseIcon { size: 11 }
                                    }
                                }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        title: "New tab",
                        class: "h-7 w-7 rounded-lg inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground shrink-0",
                        onclick: move |_| state.new_tab(),
                        PlusIcon { size: 14 }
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
                        title: "Knowledge Graph",
                        class: if page == ActivePage::Graph {
                            "h-7 w-7 rounded-md inline-flex items-center justify-center bg-accent text-foreground"
                        } else {
                            "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| {
                            if page == ActivePage::Graph {
                                state.active_page.set(ActivePage::Workspace);
                            } else {
                                state.active_page.set(ActivePage::Graph);
                            }
                        },
                        NetworkIcon { size: 14 }
                    }
                    button {
                        r#type: "button",
                        title: if dark { "Switch to Light Theme" } else { "Switch to Dark Theme" },
                        class: "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.set_dark_mode(!dark),
                        if dark {
                            SunIcon { size: 14 }
                        } else {
                            MoonIcon { size: 14 }
                        }
                    }
                    button {
                        r#type: "button",
                        title: "Toggle Right Sidebar",
                        class: if right_open {
                            "h-7 w-7 rounded-md inline-flex items-center justify-center bg-accent text-foreground"
                        } else {
                            "h-7 w-7 rounded-md inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground"
                        },
                        onclick: move |_| state.right_sidebar_open.set(!right_open),
                        PanelRightIcon { size: 15 }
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
                class: "h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground transition-colors",
                onclick: move |_| {
                    win_min.set_minimized(true);
                },
                MinimizeIcon { size: 13 }
            }
            button {
                r#type: "button",
                title: if is_maximized() { "Restore" } else { "Maximize" },
                aria_label: if is_maximized() { "Restore" } else { "Maximize" },
                class: "h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground transition-colors",
                onclick: move |_| {
                    let next = !win_max.is_maximized();
                    win_max.set_maximized(next);
                    is_maximized.set(next);
                },
                if is_maximized() {
                    RestoreIcon { size: 12 }
                } else {
                    MaximizeIcon { size: 12 }
                }
            }
            button {
                r#type: "button",
                title: "Close",
                aria_label: "Close",
                class: "h-full w-11 inline-flex items-center justify-center text-muted-foreground hover:bg-destructive hover:text-destructive-foreground transition-colors",
                onclick: move |_| {
                    win_close.close();
                },
                CloseIcon { size: 13 }
            }
        }
    }
}
