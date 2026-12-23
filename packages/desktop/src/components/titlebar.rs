use dioxus::desktop::use_window;
use dioxus::prelude::*;
use ui::components::app_menubar::AppMenubar;
use ui::icons::{CloseIcon, MaximizeIcon, MindVaultLogo, MinimizeIcon, RestoreIcon};

use crate::state::{ActivePage, LeftPanel, WorkspaceState};

/// Custom frameless Windows desktop titlebar with shadcn `Menubar` and window controls.
#[component]
pub fn DesktopTitlebar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let mut is_maximized = use_signal(|| window.is_maximized());

    let win_drag = window.clone();
    let win_dbl = window.clone();
    let win_min = window.clone();
    let win_max = window.clone();
    let win_close = window.clone();
    let win_exit = window.clone();

    rsx! {
        header {
            class: "h-9 w-full shrink-0 border-b border-border bg-background/95 backdrop-blur flex items-center justify-between select-none z-40",

            // Left: App logo + shadcn Menubar
            div { class: "flex items-center gap-1.5 pl-2.5",
                div { class: "flex items-center gap-1.5 pr-1 text-primary",
                    MindVaultLogo { size: 17 }
                    span { class: "text-xs font-semibold tracking-tight text-foreground",
                        "MindVault"
                    }
                }

                AppMenubar {
                    left_sidebar_open: (state.left_sidebar_open)(),
                    right_sidebar_open: (state.right_sidebar_open)(),
                    dark_mode: (state.dark_mode)(),
                    on_new_note: move |_| {
                        state.new_note_dialog_open.set(true);
                    },
                    on_new_folder: move |_| {
                        state.new_folder_dialog_open.set(true);
                    },
                    on_open_vault: move |_| {
                        state.open_vault_dialog();
                    },
                    on_save: move |_| {
                        state.save_active_note();
                    },
                    on_exit: move |_| {
                        win_exit.close();
                    },
                    on_quick_switcher: move |_| {
                        state.left_sidebar_open.set(true);
                        state.left_panel.set(LeftPanel::Search);
                    },
                    on_global_search: move |_| {
                        state.left_sidebar_open.set(true);
                        state.left_panel.set(LeftPanel::Search);
                    },
                    on_command_palette: move |_| {
                        state.notify("Command Palette (Ctrl+P)");
                    },
                    on_toggle_left_sidebar: move |_| {
                        let next = !(state.left_sidebar_open)();
                        state.left_sidebar_open.set(next);
                    },
                    on_toggle_right_sidebar: move |_| {
                        let next = !(state.right_sidebar_open)();
                        state.right_sidebar_open.set(next);
                    },
                    on_toggle_theme: move |_| {
                        let next = !(state.dark_mode)();
                        state.dark_mode.set(next);
                    },
                    on_open_graph: move |_| {
                        state.active_page.set(ActivePage::Graph);
                    },
                    on_open_settings: move |_| {
                        state.active_page.set(ActivePage::Settings);
                    },
                    on_open_about: move |_| {
                        state.about_open.set(true);
                    },
                }
            }

            // Center: Draggable window region
            div {
                class: "flex-1 h-full cursor-default",
                onmousedown: move |_| {
                    win_drag.drag();
                },
                ondoubleclick: move |_| {
                    let next = !win_dbl.is_maximized();
                    win_dbl.set_maximized(next);
                    is_maximized.set(next);
                },
            }

            // Right: Windows-style caption buttons (Minimize, Maximize/Restore, Close)
            div { class: "flex items-center h-full",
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
}
