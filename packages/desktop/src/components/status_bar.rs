use dioxus::prelude::*;

use crate::state::{ActivePage, WorkspaceState};

/// Compact bottom status bar.
#[component]
pub fn StatusBar() -> Element {
    let state = use_context::<WorkspaceState>();
    let page_label = match (state.active_page)() {
        ActivePage::Workspace => "Workspace",
        ActivePage::Graph => "Graph",
        ActivePage::Canvas => "Canvas Studio",
        ActivePage::Assistant => "AI Assistant",
    };
    let theme_label = if (state.dark_mode)() { "Dark" } else { "Light" };
    let content = (state.active_note_content)();
    let words = if (state.active_note_path)().is_some() {
        content.split_whitespace().count()
    } else {
        0
    };
    let chars = if (state.active_note_path)().is_some() {
        content.chars().count()
    } else {
        0
    };
    let dirty = (state.is_dirty)();

    rsx! {
        footer {
            "data-print-hide": "true",
            class: "h-7 shrink-0 border-t border-border/60 bg-background px-3.5 flex items-center justify-between text-[11px] text-muted-foreground/80 select-none",
            div { class: "flex items-center gap-4",
                span { class: "font-medium text-foreground/80", "Orynthia · {page_label}" }
                if let Some(msg) = (state.status_message)() {
                    span { class: "text-primary", "{msg}" }
                }
            }
            div { class: "flex items-center gap-4",
                if (state.active_note_path)().is_some() {
                    span { class: if dirty { "text-warning" } else { "text-muted-foreground" },
                        if dirty { "Unsaved" } else { "Saved" }
                    }
                }
                span { "{words} words · {chars} chars" }
                span { "{theme_label} theme" }
            }
        }
    }
}
