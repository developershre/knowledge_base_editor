use dioxus::desktop::{use_window, LogicalSize};
use dioxus::prelude::*;
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::icons::{CloseIcon, HelpCircleIcon, MinimizeIcon};

use crate::state::WorkspaceState;

/// Standalone frameless first-launch onboarding window for Orynthia.
#[component]
pub fn WelcomeView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let win_drag = window.clone();
    let win_min = window.clone();
    let win_close = window.clone();
    let win_qs = window.clone();
    let win_create = window.clone();
    let win_open = window.clone();
    let win_launch = window.clone();

    let mut creating_vault = use_signal(|| false);
    let mut new_vault_name = use_signal(|| "MyVault".to_string());
    let mut language = use_signal(|| "English".to_string());

    use_effect(move || {
        window.set_inner_size(LogicalSize::new(780.0, 650.0));
    });

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0 bg-background text-foreground select-none",
            // Dedicated minimal frameless titlebar for the Welcome window
            header { class: "h-9 w-full shrink-0 flex items-center justify-between px-3",
                div {
                    class: "flex-1 h-full flex items-center gap-2 cursor-default",
                    onmousedown: move |_| {
                        win_drag.drag();
                    },
                    img { src: crate::APP_LOGO, alt: "Orynthia", class: "h-4 w-4 rounded-sm" }
                    span { class: "text-xs text-muted-foreground font-medium", "Orynthia" }
                }
                div { class: "flex items-center h-full",
                    button {
                        r#type: "button",
                        title: "Minimize",
                        class: "h-8 w-9 inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| win_min.set_minimized(true),
                        MinimizeIcon { size: 13 }
                    }
                    button {
                        r#type: "button",
                        title: "Close",
                        class: "h-8 w-9 inline-flex items-center justify-center text-muted-foreground hover:bg-destructive hover:text-white",
                        onclick: move |_| win_close.close(),
                        CloseIcon { size: 13 }
                    }
                }
            }

            div { class: "flex-1 flex items-center justify-center p-6 overflow-y-auto",
            div { class: "w-full max-w-xl space-y-7",
                // Brand Header
                div { class: "flex flex-col items-center text-center gap-2",
                    img {
                        src: crate::APP_LOGO,
                        alt: "Orynthia",
                        class: "h-14 w-14 rounded-2xl shadow-md mb-1",
                    }
                    h1 { class: "text-2xl font-light tracking-[0.22em] text-foreground uppercase",
                        "ORYNTHIA"
                    }
                    p { class: "text-xs text-muted-foreground", "Version 0.1.0" }
                    div { class: "pt-3",
                        button {
                            r#type: "button",
                            class: "h-8 px-10 rounded-md bg-[#7c5cff] hover:bg-[#6c48ff] text-white text-xs font-medium shadow-sm transition-colors cursor-pointer",
                            onclick: move |_| {
                                state.ensure_workspace();
                                state.complete_onboarding();
                                win_qs.set_inner_size(LogicalSize::new(1280.0, 820.0));
                            },
                            "Quick start"
                        }
                    }
                }

                // Action Rows
                div { class: "divide-y divide-border/70 border-t border-b border-border/70",
                    // Create new vault
                    div { class: "py-4 space-y-3",
                        div { class: "flex items-center justify-between gap-4",
                            div { class: "space-y-0.5",
                                div { class: "text-sm font-medium text-foreground", "Create new vault" }
                                div { class: "text-xs text-muted-foreground",
                                    "Create a new Orynthia vault under a folder."
                                }
                            }
                            button {
                                r#type: "button",
                                class: "h-8 px-5 rounded-md bg-[#7c5cff] hover:bg-[#6c48ff] text-white text-xs font-medium shrink-0 transition-colors cursor-pointer",
                                onclick: move |_| creating_vault.set(!creating_vault()),
                                "Create"
                            }
                        }

                        if creating_vault() {
                            div { class: "flex items-center gap-2 pt-1",
                                input {
                                    r#type: "text",
                                    placeholder: "Vault name...",
                                    class: "flex-1 h-8 rounded-md border border-border bg-muted/40 px-2.5 text-xs text-foreground outline-none focus:ring-1 focus:ring-[#7c5cff]",
                                    value: "{new_vault_name}",
                                    oninput: move |e| new_vault_name.set(e.value()),
                                }
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    class: "h-8 px-3 text-xs",
                                    onclick: move |_| {
                                        let name = new_vault_name().trim().to_string();
                                        if name.is_empty() {
                                            return;
                                        }
                                        if let Some(parent) = rfd::FileDialog::new()
                                            .set_title("Choose Parent Folder for New Vault")
                                            .pick_folder()
                                        {
                                            let target = parent.join(&name);
                                            let _ = std::fs::create_dir_all(&target);
                                            state.open_vault_path(target);
                                            state.complete_onboarding();
                                            win_create.set_inner_size(LogicalSize::new(1280.0, 820.0));
                                        }
                                    },
                                    "Pick Folder & Create"
                                }
                            }
                        }
                    }

                    // Open folder as vault
                    div { class: "py-4 flex items-center justify-between gap-4",
                        div { class: "space-y-0.5",
                            div { class: "text-sm font-medium text-foreground", "Open folder as vault" }
                            div { class: "text-xs text-muted-foreground",
                                "Choose an existing folder of Markdown files."
                            }
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            class: "h-8 px-5 text-xs shrink-0",
                            onclick: move |_| {
                                state.open_vault_dialog();
                                if (state.vault)().is_some() {
                                    state.complete_onboarding();
                                    win_open.set_inner_size(LogicalSize::new(1280.0, 820.0));
                                }
                            },
                            "Open"
                        }
                    }

                    // Open built-in app workspace
                    div { class: "py-4 flex items-center justify-between gap-4",
                        div { class: "space-y-0.5",
                            div { class: "text-sm font-medium text-foreground", "Open app workspace" }
                            div { class: "text-xs text-muted-foreground",
                                "Start immediately using Orynthia's built-in local folder."
                            }
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            class: "h-8 px-5 text-xs shrink-0",
                            onclick: move |_| {
                                let dir = WorkspaceState::default_workspace_dir();
                                let _ = std::fs::create_dir_all(&dir);
                                state.open_vault_path(dir);
                                state.complete_onboarding();
                                win_launch.set_inner_size(LogicalSize::new(1280.0, 820.0));
                            },
                            "Launch"
                        }
                    }
                }

                // Bottom Help & Language Bar
                div { class: "flex items-center gap-3 pt-1",
                    button {
                        r#type: "button",
                        title: "About Orynthia",
                        class: "h-7 w-7 rounded-full inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.about_open.set(true),
                        HelpCircleIcon { size: 15 }
                    }
                    select {
                        class: "flex-1 h-8 rounded-md border border-border bg-muted/40 px-3 text-xs text-foreground outline-none",
                        value: "{language}",
                        onchange: move |e| language.set(e.value()),
                        option { value: "English", "English" }
                    }
                }
            }
            }
        }
    }
}
