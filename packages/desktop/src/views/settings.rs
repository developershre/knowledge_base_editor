use dioxus::prelude::*;
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use ui::components::ui::label::Label;
use ui::components::ui::separator::Separator;
use ui::components::ui::switch::Switch;
use ui::icons::{HomeIcon, MoonIcon, SettingsIcon, SunIcon};

use crate::state::{ActivePage, WorkspaceState};

/// Application Settings view (Phase 1).
#[component]
pub fn SettingsView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let dark = (state.dark_mode)();

    rsx! {
        div { class: "flex-1 flex items-center justify-center p-6 min-w-0 min-h-0 overflow-hidden bg-background",
            Card { class: "w-full max-w-lg border-border/80",
                CardHeader { class: "pb-4",
                    div { class: "flex items-center justify-between",
                        div { class: "flex items-center gap-2",
                            SettingsIcon { size: 18, class: "text-primary" }
                            CardTitle { class: "text-base font-semibold", "Settings" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-7 text-xs gap-1.5",
                            onclick: move |_| state.active_page.set(ActivePage::Workspace),
                            HomeIcon { size: 13 }
                            "Back"
                        }
                    }
                    CardDescription { class: "text-xs",
                        "Configure MindVault appearance and workspace preferences."
                    }
                }

                CardContent { class: "space-y-4",
                    div { class: "flex items-center justify-between",
                        div { class: "space-y-0.5",
                            Label { class: "text-sm font-medium flex items-center gap-2",
                                if dark {
                                    MoonIcon { size: 14, class: "text-muted-foreground" }
                                } else {
                                    SunIcon { size: 14, class: "text-muted-foreground" }
                                }
                                "Dark Theme"
                            }
                            p { class: "text-xs text-muted-foreground",
                                "Use dark color palette across the editor and sidebars."
                            }
                        }
                        Switch {
                            checked: dark,
                            on_checked_change: move |next| state.dark_mode.set(next),
                        }
                    }

                    Separator {}

                    div { class: "flex items-center justify-between",
                        div { class: "space-y-0.5",
                            Label { class: "text-sm font-medium", "Left Sidebar" }
                            p { class: "text-xs text-muted-foreground",
                                "Show vault explorer, search, and tags panel."
                            }
                        }
                        Switch {
                            checked: (state.left_sidebar_open)(),
                            on_checked_change: move |next| state.left_sidebar_open.set(next),
                        }
                    }

                    div { class: "flex items-center justify-between",
                        div { class: "space-y-0.5",
                            Label { class: "text-sm font-medium", "Right Sidebar" }
                            p { class: "text-xs text-muted-foreground",
                                "Show backlinks, outgoing links, and note properties."
                            }
                        }
                        Switch {
                            checked: (state.right_sidebar_open)(),
                            on_checked_change: move |next| state.right_sidebar_open.set(next),
                        }
                    }
                }
            }
        }
    }
}
