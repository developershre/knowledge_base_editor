use dioxus::prelude::*;
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::separator::{Separator, SeparatorOrientation};
use ui::icons::{
    FilePlusIcon, FolderOpenIcon, FolderPlusIcon, HomeIcon, MoonIcon, NetworkIcon,
    PanelLeftIcon, PanelRightIcon, SearchIcon, SettingsIcon, SunIcon,
};

use crate::state::{ActivePage, LeftPanel, WorkspaceState};

/// Top workspace action toolbar below the Windows titlebar.
#[component]
pub fn WorkspaceToolbar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let page = (state.active_page)();
    let dark = (state.dark_mode)();
    let left_open = (state.left_sidebar_open)();
    let right_open = (state.right_sidebar_open)();

    rsx! {
        div { class: "h-9 shrink-0 border-b border-border bg-background/80 px-2 flex items-center justify-between gap-2 select-none",
            // Left: Sidebar toggle + Vault/Note actions
            div { class: "flex items-center gap-1",
                Button {
                    variant: if left_open { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Toggle Left Sidebar",
                    onclick: move |_| state.left_sidebar_open.set(!left_open),
                    PanelLeftIcon { size: 15 }
                }

                Separator { orientation: SeparatorOrientation::Vertical, class: "h-4 mx-1" }

                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "h-7 px-2 text-xs gap-1.5",
                    title: "New Note (Ctrl+N)",
                    onclick: move |_| state.new_note_dialog_open.set(true),
                    FilePlusIcon { size: 14 }
                    "New Note"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "New Folder (Ctrl+Shift+N)",
                    onclick: move |_| state.new_folder_dialog_open.set(true),
                    FolderPlusIcon { size: 14 }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Open Vault...",
                    onclick: move |_| state.open_vault_dialog(),
                    FolderOpenIcon { size: 14 }
                }
            }

            // Center: Quick Switcher trigger
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "h-7 w-64 justify-between text-xs text-muted-foreground font-normal px-2.5",
                onclick: move |_| {
                    state.left_sidebar_open.set(true);
                    state.left_panel.set(LeftPanel::Search);
                },
                span { class: "flex items-center gap-1.5",
                    SearchIcon { size: 13 }
                    "Quick switcher..."
                }
                span { class: "text-[10px] opacity-70", "Ctrl+O" }
            }

            // Right: Navigation (Workspace / Graph / Settings) + Theme + Right Sidebar
            div { class: "flex items-center gap-1",
                Button {
                    variant: if page == ActivePage::Workspace { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Workspace",
                    onclick: move |_| state.active_page.set(ActivePage::Workspace),
                    HomeIcon { size: 15 }
                }
                Button {
                    variant: if page == ActivePage::Graph { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Knowledge Graph",
                    onclick: move |_| state.active_page.set(ActivePage::Graph),
                    NetworkIcon { size: 15 }
                }
                Button {
                    variant: if page == ActivePage::Settings { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Settings (Ctrl+,)",
                    onclick: move |_| state.active_page.set(ActivePage::Settings),
                    SettingsIcon { size: 15 }
                }

                Separator { orientation: SeparatorOrientation::Vertical, class: "h-4 mx-1" }

                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: if dark { "Switch to Light Theme" } else { "Switch to Dark Theme" },
                    onclick: move |_| state.dark_mode.set(!dark),
                    if dark {
                        SunIcon { size: 15 }
                    } else {
                        MoonIcon { size: 15 }
                    }
                }
                Button {
                    variant: if right_open { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    size: ButtonSize::Icon,
                    class: "h-7 w-7",
                    title: "Toggle Right Sidebar",
                    onclick: move |_| state.right_sidebar_open.set(!right_open),
                    PanelRightIcon { size: 15 }
                }
            }
        }
    }
}
