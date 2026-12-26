use dioxus::prelude::*;

use crate::state::{ActivePage, WorkspaceState};

/// Compact bottom status bar.
#[component]
pub fn StatusBar() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let page_label = match (state.active_page)() {
        ActivePage::Workspace => "Workspace",
        ActivePage::Graph => "Graph",
        ActivePage::Canvas => "Canvas Studio",
        ActivePage::Assistant => "AI Assistant",
        ActivePage::DbBuilder => "Database Builder",
    };
    let theme_label = if (state.dark_mode)() { "Dark" } else { "Light" };
    let content = (state.active_note_content)();
    let has_note = (state.active_note_path)().is_some();
    let words = if has_note {
        content.split_whitespace().count()
    } else {
        0
    };
    let chars = if has_note { content.chars().count() } else { 0 };
    let lines = if has_note {
        content.lines().count().max(1)
    } else {
        0
    };
    let wrap = (state.word_wrap)();
    let font_sz = (state.editor_font_size)();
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
                if has_note {
                    span { class: if dirty { "text-warning" } else { "text-muted-foreground" },
                        if dirty { "Unsaved" } else { "Saved" }
                    }
                    button {
                        r#type: "button",
                        title: "Go to Line (Alt+G)",
                        class: "hover:text-foreground cursor-pointer",
                        onclick: move |_| state.go_to_line_open.set(true),
                        "{lines} lines"
                    }
                    button {
                        r#type: "button",
                        title: "Toggle Word Wrap (Alt+Z)",
                        class: "hover:text-foreground cursor-pointer",
                        onclick: move |_| {
                            let next = !wrap;
                            state.word_wrap.set(next);
                            state.notify(if next { "Word Wrap: On" } else { "Word Wrap: Off" });
                        },
                        if wrap { "Wrap: On" } else { "Wrap: Off" }
                    }
                }
                span { "{words} words · {chars} chars" }
                span { title: "Zoom with Ctrl+= / Ctrl+- / Ctrl+0", "{font_sz}px" }
                span { "{theme_label} theme" }
            }
        }
    }
}
