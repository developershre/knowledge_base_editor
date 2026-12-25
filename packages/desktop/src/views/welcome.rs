use std::path::PathBuf;

use dioxus::desktop::{use_window, DesktopContext, WindowBuilder};
use dioxus::prelude::*;
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::dropdown::{
    Dropdown, DropdownContent, DropdownItem, DropdownTrigger, OverlayAlign, OverlaySide,
};
use ui::icons::{
    ArrowLeftIcon, CheckIcon, ChevronDownIcon, CloseIcon, HelpCircleIcon, MinimizeIcon,
    MoreVerticalIcon,
};

use crate::i18n::{strings, AppLanguage};
use crate::state::WorkspaceState;

thread_local! {
    static VAULT_MANAGER_WINDOW: std::cell::RefCell<Option<DesktopContext>> =
        const { std::cell::RefCell::new(None) };
}

/// Open the standalone frameless "Manage vaults" window without closing the active vault window (reusing if already open).
pub fn open_vault_manager_window(dark_mode: bool, hw_accel: bool, window: &DesktopContext) {
    let existing = VAULT_MANAGER_WINDOW.with(|slot| slot.borrow().clone());
    if let Some(win) = existing {
        win.set_minimized(false);
        win.set_focus();
        return;
    }
    let wb = crate::with_centered_window_bounds(
        WindowBuilder::new()
            .with_title("Manage vaults - Orynthia")
            .with_decorations(false),
        window,
        820.0,
        560.0,
    );

    let cfg = crate::desktop_window_config(wb, hw_accel);

    let dom = VirtualDom::new_with_props(
        VaultManagerWindow,
        VaultManagerWindowProps { dark_mode },
    );
    window.new_window(dom, cfg);
}

#[component]
fn VaultManagerWindow(dark_mode: bool) -> Element {
    let state = WorkspaceState::new();
    use_context_provider(|| state);
    let window = use_window();
    let win_devtools = window.clone();
    let did_center = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    if !did_center.get() {
        did_center.set(true);
        let win_reg = window.clone();
        VAULT_MANAGER_WINDOW.with(|slot| {
            *slot.borrow_mut() = Some(win_reg);
        });
        crate::schedule_center_window(window, 820.0, 560.0);
    }
    use_drop(move || {
        VAULT_MANAGER_WINDOW.with(|slot| {
            *slot.borrow_mut() = None;
        });
    });
    let theme_cls = if dark_mode { "dark " } else { "" };

    rsx! {
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: crate::MAIN_CSS }
        div {
            tabindex: 0,
            class: "{theme_cls}h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground outline-none",
            onkeydown: move |e: KeyboardEvent| {
                if crate::is_devtools_shortcut(&e) {
                    e.prevent_default();
                    crate::toggle_devtools(&win_devtools);
                }
            },
            WelcomeView { is_standalone_manager: true }
        }
    }
}

fn open_target_vault(
    mut state: WorkspaceState,
    target: PathBuf,
    win: DesktopContext,
    is_standalone_manager: bool,
) {
    if is_standalone_manager {
        crate::open_vault_window(target, (state.hardware_acceleration)(), &win);
        win.close();
    } else {
        state.open_vault_path(target);
        state.complete_onboarding();
        crate::schedule_center_window(win, 1280.0, 820.0);
    }
}

/// Standalone frameless Obsidian-style Onboarding & Vault Switcher window.
#[component]
pub fn WelcomeView(#[props(default = false)] is_standalone_manager: bool) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let win_effect = window.clone();
    let win_sidebar_drag = window.clone();
    let win_drag = window.clone();
    let win_min = window.clone();
    let win_close = window.clone();
    let win_qs = window.clone();
    let win_create = window.clone();
    let win_open = window.clone();
    let win_launch = window.clone();

    let known_vaults = (state.known_vaults)();
    let has_vaults = !known_vaults.is_empty();

    let mut create_mode = use_signal(|| false);
    let mut new_vault_name = use_signal(String::new);
    let mut new_vault_location = use_signal(|| Option::<PathBuf>::None);
    let mut copy_from_vault = use_signal(|| false);
    let mut menu_open_path = use_signal(|| Option::<PathBuf>::None);
    let tr = strings((state.language)());

    use_effect(move || {
        if !is_standalone_manager {
            if has_vaults {
                crate::schedule_center_window(win_effect.clone(), 820.0, 560.0);
            } else {
                crate::schedule_center_window(win_effect.clone(), 780.0, 640.0);
            }
        }
    });

    let can_create = !new_vault_name().trim().is_empty() && new_vault_location().is_some();

    rsx! {
        div { class: "flex-1 flex min-h-0 bg-background text-foreground select-none overflow-hidden",
            // Left Vault List Sidebar (shown when at least one vault exists)
            if has_vaults {
                aside { class: "w-64 shrink-0 border-r border-border bg-muted/30 flex flex-col min-h-0",
                    div {
                        class: "h-9 shrink-0 cursor-default",
                        onmousedown: move |_| {
                            win_sidebar_drag.drag();
                        },
                    }
                    div { class: "flex-1 overflow-y-auto px-2 pb-3 space-y-1",
                        for entry in known_vaults {
                            {
                                let entry_path = entry.root_path.clone();
                                let open_path = entry.root_path.clone();
                                let rem_path = entry.root_path.clone();
                                let menu_path = entry.root_path.clone();
                                let is_menu_open = menu_open_path().as_ref() == Some(&entry_path);
                                let win_item = window.clone();
                                let win_menu_open = window.clone();
                                let path_display = entry.root_path.display().to_string();

                                rsx! {
                                    div { class: "relative group flex items-center justify-between gap-1 rounded-md px-2.5 py-2 hover:bg-accent/60 transition-colors",
                                        button {
                                            r#type: "button",
                                            class: "flex-1 min-w-0 text-left cursor-pointer",
                                            onclick: move |_| {
                                                menu_open_path.set(None);
                                                open_target_vault(state, open_path.clone(), win_item.clone(), is_standalone_manager);
                                            },
                                            div { class: "text-xs font-medium text-foreground truncate",
                                                "{entry.name}"
                                            }
                                            div { class: "text-[11px] text-muted-foreground truncate mt-0.5",
                                                "{path_display}"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            title: "Vault options",
                                            class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-accent shrink-0 cursor-pointer",
                                            onclick: move |e| {
                                                e.stop_propagation();
                                                if is_menu_open {
                                                    menu_open_path.set(None);
                                                } else {
                                                    menu_open_path.set(Some(menu_path.clone()));
                                                }
                                            },
                                            MoreVerticalIcon { size: 14 }
                                        }

                                        if is_menu_open {
                                            div { class: "absolute right-2 top-10 z-30 w-40 rounded-md border border-border bg-popover p-1 shadow-lg text-xs",
                                                button {
                                                    r#type: "button",
                                                    class: "w-full text-left rounded px-2 py-1.5 hover:bg-accent text-foreground",
                                                    onclick: move |_| {
                                                        menu_open_path.set(None);
                                                        open_target_vault(state, entry_path.clone(), win_menu_open.clone(), is_standalone_manager);
                                                    },
                                                    "Open vault"
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "w-full text-left rounded px-2 py-1.5 hover:bg-destructive/15 text-destructive",
                                                    onclick: move |_| {
                                                        menu_open_path.set(None);
                                                        state.remove_known_vault(rem_path.clone());
                                                    },
                                                    "Remove from list"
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

            // Right / Main Pane
            div { class: "flex-1 flex flex-col min-w-0 min-h-0",
                // Minimal frameless titlebar
                header { class: "h-9 w-full shrink-0 flex items-center justify-between px-3",
                    div {
                        class: "flex-1 h-full flex items-center gap-2 cursor-default",
                        onmousedown: move |_| {
                            win_drag.drag();
                        },
                        if !has_vaults {
                            img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-4 w-4 rounded-sm" }
                            span { class: "text-xs text-muted-foreground font-medium", "Orynthia" }
                        }
                    }
                    div { class: "flex items-center h-full",
                        button {
                            r#type: "button",
                            title: "Minimize",
                            class: "h-8 w-9 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                            onclick: move |_| win_min.set_minimized(true),
                            MinimizeIcon { size: 14 }
                        }
                        button {
                            r#type: "button",
                            title: "Close",
                            class: "h-8 w-9 inline-flex items-center justify-center text-muted-foreground hover:bg-destructive hover:text-white",
                            onclick: move |_| win_close.close(),
                            CloseIcon { size: 14 }
                        }
                    }
                }

                // Centered Content
                div { class: "flex-1 flex items-center justify-center px-8 pb-8 overflow-y-auto",
                    div { class: "w-full max-w-lg space-y-6",
                        // Brand Header
                        div { class: "flex flex-col items-center text-center gap-1.5",
                            img {
                                src: crate::APP_LOGO,
                                alt: "Orynthia",
                                class: "h-14 w-14 rounded-xl shadow-md mb-1",
                            }
                            h1 { class: "text-2xl font-semibold tracking-wide text-foreground",
                                "Orynthia"
                            }
                            p { class: "text-xs text-muted-foreground", "Version 0.1.0" }
                            if !has_vaults && !create_mode() {
                                div { class: "pt-3",
                                    button {
                                        r#type: "button",
                                        class: "h-8 px-10 rounded-md bg-[#7c5cff] hover:bg-[#6c48ff] text-white text-xs font-medium shadow-sm transition-colors cursor-pointer",
                                        onclick: move |_| {
                                            let dir = WorkspaceState::default_workspace_dir();
                                            let _ = std::fs::create_dir_all(&dir);
                                            open_target_vault(state, dir, win_qs.clone(), is_standalone_manager);
                                        },
                                        "{tr.quick_start}"
                                    }
                                }
                            }
                        }

                        if create_mode() {
                            // Obsidian "Create local vault" sub-view
                            div { class: "space-y-4",
                                button {
                                    r#type: "button",
                                    class: "w-full flex items-center gap-2 rounded-lg border border-border/70 bg-muted/25 px-3.5 py-2.5 text-xs font-medium text-foreground hover:bg-muted/40 transition-colors cursor-pointer",
                                    onclick: move |_| create_mode.set(false),
                                    ArrowLeftIcon { size: 14, class: "text-muted-foreground" }
                                    span { "{tr.create_local_vault}" }
                                }

                                div { class: "rounded-lg border border-border/70 bg-muted/20 divide-y divide-border/70",
                                    // Vault name
                                    div { class: "flex items-center justify-between gap-4 px-4 py-3",
                                        span { class: "text-xs font-medium text-foreground", "{tr.vault_name}" }
                                        input {
                                            r#type: "text",
                                            placeholder: "My vault",
                                            class: "w-48 h-8 rounded-md border border-border bg-background/60 px-2.5 text-xs text-foreground placeholder:text-muted-foreground/50 outline-none focus:ring-1 focus:ring-[#7c5cff]",
                                            value: "{new_vault_name}",
                                            oninput: move |e| new_vault_name.set(e.value()),
                                        }
                                    }

                                    // Location
                                    div { class: "flex items-center justify-between gap-4 px-4 py-3",
                                        div { class: "min-w-0 flex-1",
                                            div { class: "text-xs font-medium text-foreground", "{tr.location}" }
                                            if let Some(loc) = new_vault_location() {
                                                div { class: "text-[11px] text-muted-foreground truncate mt-0.5",
                                                    "{loc.display()}"
                                                }
                                            }
                                        }
                                        Button {
                                            variant: ButtonVariant::Secondary,
                                            size: ButtonSize::Sm,
                                            class: "h-8 px-4 text-xs shrink-0",
                                            onclick: move |_| {
                                                if let Some(parent) = rfd::FileDialog::new()
                                                    .set_title("Choose Parent Folder for New Vault")
                                                    .pick_folder()
                                                {
                                                    new_vault_location.set(Some(parent));
                                                }
                                            },
                                            "{tr.browse}"
                                        }
                                    }
                                }

                                // Settings toggle
                                div { class: "space-y-2",
                                    div { class: "grid grid-cols-2 rounded-lg border border-border/70 bg-muted/20 p-1 text-xs",
                                        button {
                                            r#type: "button",
                                            class: if !copy_from_vault() {
                                                "h-7 rounded-md bg-accent text-foreground font-medium shadow-sm cursor-pointer"
                                            } else {
                                                "h-7 rounded-md text-muted-foreground hover:text-foreground cursor-pointer"
                                            },
                                            onclick: move |_| copy_from_vault.set(false),
                                            "Default settings"
                                        }
                                        button {
                                            r#type: "button",
                                            class: if copy_from_vault() {
                                                "h-7 rounded-md bg-accent text-foreground font-medium shadow-sm cursor-pointer"
                                            } else {
                                                "h-7 rounded-md text-muted-foreground hover:text-foreground cursor-pointer"
                                            },
                                            onclick: move |_| copy_from_vault.set(true),
                                            "Settings from a vault"
                                        }
                                    }
                                    p { class: "text-[11px] text-muted-foreground",
                                        if copy_from_vault() {
                                            "Copies appearance and editor preferences from your current configuration."
                                        } else {
                                            "Starts with default settings, with no plugins or themes."
                                        }
                                    }
                                }

                                // Create vault submit
                                div { class: "flex justify-end pt-1",
                                    button {
                                        r#type: "button",
                                        disabled: !can_create,
                                        class: "h-8 px-4 rounded-md bg-[#7c5cff] hover:bg-[#6c48ff] disabled:opacity-45 disabled:pointer-events-none text-white text-xs font-medium transition-colors cursor-pointer",
                                        onclick: move |_| {
                                            let name = new_vault_name().trim().to_string();
                                            if let Some(parent) = new_vault_location() {
                                                if !name.is_empty() {
                                                    let target = parent.join(&name);
                                                    let _ = std::fs::create_dir_all(&target);
                                                    open_target_vault(state, target, win_create.clone(), is_standalone_manager);
                                                }
                                            }
                                        },
                                        "{tr.create_vault}"
                                    }
                                }
                            }
                        } else {
                            // Main action rows
                            div { class: "divide-y divide-border/70 border-t border-b border-border/70",
                                div { class: "py-4 flex items-center justify-between gap-4",
                                    div { class: "space-y-0.5",
                                        div { class: "text-sm font-medium text-foreground", "{tr.create_new_vault}" }
                                        div { class: "text-xs text-muted-foreground",
                                            "{tr.create_new_vault_desc}"
                                        }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "h-8 px-5 rounded-md bg-[#7c5cff] hover:bg-[#6c48ff] text-white text-xs font-medium shrink-0 transition-colors cursor-pointer",
                                        onclick: move |_| create_mode.set(true),
                                        "{tr.create}"
                                    }
                                }

                                div { class: "py-4 flex items-center justify-between gap-4",
                                    div { class: "space-y-0.5",
                                        div { class: "text-sm font-medium text-foreground", "{tr.open_folder_vault}" }
                                        div { class: "text-xs text-muted-foreground",
                                            "{tr.open_folder_vault_desc}"
                                        }
                                    }
                                    Button {
                                        variant: ButtonVariant::Secondary,
                                        size: ButtonSize::Sm,
                                        class: "h-8 px-5 text-xs shrink-0",
                                        onclick: move |_| {
                                            if let Some(path) = rfd::FileDialog::new()
                                                .set_title("Open Vault Folder")
                                                .pick_folder()
                                            {
                                                open_target_vault(state, path, win_open.clone(), is_standalone_manager);
                                            }
                                        },
                                        "{tr.open}"
                                    }
                                }

                                div { class: "py-4 flex items-center justify-between gap-4",
                                    div { class: "space-y-0.5",
                                        div { class: "text-sm font-medium text-foreground", "{tr.open_app_workspace}" }
                                        div { class: "text-xs text-muted-foreground",
                                            "{tr.open_app_workspace_desc}"
                                        }
                                    }
                                    Button {
                                        variant: ButtonVariant::Secondary,
                                        size: ButtonSize::Sm,
                                        class: "h-8 px-5 text-xs shrink-0",
                                        onclick: move |_| {
                                            let dir = WorkspaceState::default_workspace_dir();
                                            let _ = std::fs::create_dir_all(&dir);
                                            open_target_vault(state, dir, win_launch.clone(), is_standalone_manager);
                                        },
                                        "{tr.launch}"
                                    }
                                }
                            }

                            if !has_vaults {
                                div { class: "flex items-center gap-3",
                                    span { class: "text-muted-foreground shrink-0", HelpCircleIcon { size: 16 } }
                                    Dropdown {
                                        DropdownTrigger {
                                            class: "flex-1 h-9 rounded-md border border-border bg-muted/30 px-3 text-xs text-foreground flex items-center justify-between hover:bg-muted/50 transition-colors cursor-pointer outline-none focus:ring-1 focus:ring-[#7c5cff]",
                                            span { "{(state.language)().label()}" }
                                            ChevronDownIcon { size: 14, class: "text-muted-foreground" }
                                        }
                                        DropdownContent {
                                            side: OverlaySide::Top,
                                            align: OverlayAlign::Start,
                                            class: "w-full max-w-[484px] max-h-64 overflow-y-auto rounded-md border border-border bg-popover shadow-lg text-xs",
                                            for lang in AppLanguage::ALL {
                                                DropdownItem {
                                                    class: "text-xs flex items-center justify-between cursor-pointer",
                                                    onclick: move |_| state.set_language(lang),
                                                    span { "{lang.label()}" }
                                                    if (state.language)() == lang {
                                                        CheckIcon { size: 13, class: "text-primary" }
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
        }
    }
}
