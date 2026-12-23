//! Shared application menubar built with shadcn `Menubar` and Rust SVG icons.

use dioxus::prelude::*;

use super::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator,
    MenubarShortcut, MenubarTrigger,
};
use crate::icons::{
    CommandIcon, FilePlusIcon, FolderOpenIcon, FolderPlusIcon, HelpCircleIcon, InfoIcon,
    LogOutIcon, MoonIcon, NetworkIcon, PanelLeftIcon, PanelRightIcon, SaveIcon, SearchIcon,
    SettingsIcon, SunIcon,
};

#[derive(Props, Clone, PartialEq)]
pub struct AppMenubarProps {
    #[props(default)]
    pub on_new_note: EventHandler<()>,
    #[props(default)]
    pub on_new_folder: EventHandler<()>,
    #[props(default)]
    pub on_open_vault: EventHandler<()>,
    #[props(default)]
    pub on_save: EventHandler<()>,
    #[props(default)]
    pub on_exit: Option<EventHandler<()>>,
    #[props(default)]
    pub on_quick_switcher: EventHandler<()>,
    #[props(default)]
    pub on_global_search: EventHandler<()>,
    #[props(default)]
    pub on_command_palette: EventHandler<()>,
    #[props(default = true)]
    pub left_sidebar_open: bool,
    #[props(default = true)]
    pub right_sidebar_open: bool,
    #[props(default)]
    pub on_toggle_left_sidebar: EventHandler<()>,
    #[props(default)]
    pub on_toggle_right_sidebar: EventHandler<()>,
    #[props(default = true)]
    pub dark_mode: bool,
    #[props(default)]
    pub on_toggle_theme: EventHandler<()>,
    #[props(default)]
    pub on_open_graph: EventHandler<()>,
    #[props(default)]
    pub on_open_settings: EventHandler<()>,
    #[props(default)]
    pub on_open_about: EventHandler<()>,
}

/// Shared desktop-style application menu bar using shadcn `Menubar`.
#[component]
pub fn AppMenubar(props: AppMenubarProps) -> Element {
    rsx! {
        Menubar {
            class: "h-7 border-none bg-transparent p-0 gap-0.5 shadow-none",

            // File menu
            MenubarMenu {
                value: "file",
                MenubarTrigger { class: "h-7 px-2.5 text-xs font-normal text-foreground/90 hover:bg-accent/80",
                    "File"
                }
                MenubarContent { class: "min-w-52",
                    MenubarItem {
                        onclick: move |_| props.on_new_note.call(()),
                        FilePlusIcon { class: "mr-2 text-muted-foreground" }
                        "New Note"
                        MenubarShortcut { "Ctrl+N" }
                    }
                    MenubarItem {
                        onclick: move |_| props.on_new_folder.call(()),
                        FolderPlusIcon { class: "mr-2 text-muted-foreground" }
                        "New Folder"
                        MenubarShortcut { "Ctrl+Shift+N" }
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        onclick: move |_| props.on_open_vault.call(()),
                        FolderOpenIcon { class: "mr-2 text-muted-foreground" }
                        "Open Vault..."
                    }
                    MenubarItem {
                        onclick: move |_| props.on_save.call(()),
                        SaveIcon { class: "mr-2 text-muted-foreground" }
                        "Save"
                        MenubarShortcut { "Ctrl+S" }
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        onclick: move |_| props.on_open_settings.call(()),
                        SettingsIcon { class: "mr-2 text-muted-foreground" }
                        "Settings"
                        MenubarShortcut { "Ctrl+," }
                    }
                    if let Some(on_exit) = props.on_exit {
                        MenubarSeparator {}
                        MenubarItem {
                            destructive: true,
                            onclick: move |_| on_exit.call(()),
                            LogOutIcon { class: "mr-2" }
                            "Exit"
                            MenubarShortcut { "Alt+F4" }
                        }
                    }
                }
            }

            // Edit / Search menu
            MenubarMenu {
                value: "edit",
                MenubarTrigger { class: "h-7 px-2.5 text-xs font-normal text-foreground/90 hover:bg-accent/80",
                    "Edit"
                }
                MenubarContent { class: "min-w-52",
                    MenubarItem {
                        onclick: move |_| props.on_global_search.call(()),
                        SearchIcon { class: "mr-2 text-muted-foreground" }
                        "Search in Vault"
                        MenubarShortcut { "Ctrl+Shift+F" }
                    }
                    MenubarItem {
                        onclick: move |_| props.on_command_palette.call(()),
                        CommandIcon { class: "mr-2 text-muted-foreground" }
                        "Command Palette"
                        MenubarShortcut { "Ctrl+P" }
                    }
                }
            }

            // View menu
            MenubarMenu {
                value: "view",
                MenubarTrigger { class: "h-7 px-2.5 text-xs font-normal text-foreground/90 hover:bg-accent/80",
                    "View"
                }
                MenubarContent { class: "min-w-56",
                    MenubarCheckboxItem {
                        checked: props.left_sidebar_open,
                        onclick: move |_| props.on_toggle_left_sidebar.call(()),
                        PanelLeftIcon { class: "mr-2 text-muted-foreground" }
                        "Left Sidebar"
                    }
                    MenubarCheckboxItem {
                        checked: props.right_sidebar_open,
                        onclick: move |_| props.on_toggle_right_sidebar.call(()),
                        PanelRightIcon { class: "mr-2 text-muted-foreground" }
                        "Right Sidebar"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        onclick: move |_| props.on_open_graph.call(()),
                        NetworkIcon { class: "mr-2 text-muted-foreground" }
                        "Knowledge Graph"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        onclick: move |_| props.on_toggle_theme.call(()),
                        if props.dark_mode {
                            SunIcon { class: "mr-2 text-muted-foreground" }
                            "Switch to Light Theme"
                        } else {
                            MoonIcon { class: "mr-2 text-muted-foreground" }
                            "Switch to Dark Theme"
                        }
                    }
                }
            }

            // Go menu
            MenubarMenu {
                value: "go",
                MenubarTrigger { class: "h-7 px-2.5 text-xs font-normal text-foreground/90 hover:bg-accent/80",
                    "Go"
                }
                MenubarContent { class: "min-w-52",
                    MenubarItem {
                        onclick: move |_| props.on_quick_switcher.call(()),
                        SearchIcon { class: "mr-2 text-muted-foreground" }
                        "Quick Switcher"
                        MenubarShortcut { "Ctrl+O" }
                    }
                    MenubarItem {
                        onclick: move |_| props.on_open_graph.call(()),
                        NetworkIcon { class: "mr-2 text-muted-foreground" }
                        "Graph View"
                    }
                }
            }

            // Help menu
            MenubarMenu {
                value: "help",
                MenubarTrigger { class: "h-7 px-2.5 text-xs font-normal text-foreground/90 hover:bg-accent/80",
                    "Help"
                }
                MenubarContent { class: "min-w-48",
                    MenubarItem {
                        onclick: move |_| props.on_command_palette.call(()),
                        HelpCircleIcon { class: "mr-2 text-muted-foreground" }
                        "Keyboard Shortcuts"
                    }
                    MenubarSeparator {}
                    MenubarItem {
                        onclick: move |_| props.on_open_about.call(()),
                        InfoIcon { class: "mr-2 text-muted-foreground" }
                        "About MindVault"
                    }
                }
            }
        }
    }
}
