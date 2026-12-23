use dioxus::prelude::*;
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use ui::icons::{HomeIcon, NetworkIcon};

use crate::state::{ActivePage, WorkspaceState};

/// Knowledge Graph placeholder view (Phase 1).
#[component]
pub fn GraphView() -> Element {
    let mut state = use_context::<WorkspaceState>();

    rsx! {
        div { class: "flex-1 flex items-center justify-center p-6 min-w-0 min-h-0 overflow-hidden bg-background",
            Card { class: "w-full max-w-md border-border/80 text-center",
                CardHeader { class: "items-center pb-3",
                    div { class: "h-11 w-11 rounded-lg bg-primary/10 text-primary flex items-center justify-center mb-2",
                        NetworkIcon { size: 22 }
                    }
                    CardTitle { class: "text-base font-semibold", "Knowledge Graph" }
                    CardDescription { class: "text-xs",
                        "Interactive note relationships and backlink visualization will be built in Phase 6 using petgraph."
                    }
                }
                CardContent {
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        class: "gap-1.5 text-xs",
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        HomeIcon { size: 14 }
                        "Return to Workspace"
                    }
                }
            }
        }
    }
}
