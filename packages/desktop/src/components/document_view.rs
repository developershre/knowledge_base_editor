use dioxus::prelude::*;
use mindvault_core::{
    BlockKind, DocumentBlock, InlineSpan, YamlEntry, parse_document_blocks,
};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::components::ui::separator::Separator;

use crate::state::{EditorMode, WorkspaceState};

/// Renders the active document in Hybrid (click-a-block-to-edit-raw), Source, or Split mode.
#[component]
pub fn DocumentView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mode = (state.editor_mode)();
    let editable = (state.active_doc_editable)();
    let content = (state.active_note_content)();
    let font_size = (state.editor_font_size)();
    let line_width = (state.editor_line_width)();
    let show_hint = (state.show_inline_hint)();
    let width_style = if line_width == 0 {
        "max-width: 100%;".to_string()
    } else {
        format!("max-width: {line_width}px;")
    };

    let blocks_memo = use_memo(move || {
        let k = (state.active_doc_kind)();
        let c = (state.active_note_content)();
        parse_document_blocks(k, &c)
    });
    let blocks = blocks_memo();

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if (mode == EditorMode::Source || mode == EditorMode::Split) && editable {
                div {
                    class: if mode == EditorMode::Split {
                        "w-1/2 h-full border-r border-border flex flex-col min-h-0"
                    } else {
                        "flex-1 h-full flex flex-col min-h-0"
                    },
                    textarea {
                        value: "{content}",
                        placeholder: "Start writing...",
                        style: "font-size: {font_size}px;",
                        class: "flex-1 w-full h-full resize-none bg-background text-foreground p-6 font-mono leading-relaxed focus:outline-none",
                        oninput: move |e| {
                            state.active_note_content.set(e.value());
                            state.is_dirty.set(true);
                        },
                    }
                }
            }

            if mode == EditorMode::Hybrid || mode == EditorMode::Split || !editable {
                ScrollArea {
                    orientation: ScrollAreaOrientation::Vertical,
                    class: if mode == EditorMode::Split && editable {
                        "w-1/2 h-full min-h-0"
                    } else {
                        "flex-1 h-full min-h-0"
                    },
                    ScrollAreaViewport { class: "gpu-layer h-full w-full overflow-y-auto overflow-x-hidden",
                        div {
                            style: "{width_style} font-size: {font_size}px;",
                            class: "px-8 py-6 mx-auto space-y-2.5",
                            if !editable {
                                div { class: "mb-3 flex items-center justify-between rounded-md border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground",
                                    span { "PDF document converted to text preview (read-only)." }
                                    Badge { variant: BadgeVariant::Outline, class: "text-[10px]", "PDF" }
                                }
                            } else if mode == EditorMode::Hybrid && show_hint {
                                div { class: "mb-2 text-[11px] text-muted-foreground/75 select-none",
                                    "Click any block to edit its raw format, then click Done (or press Ctrl+Enter) to return to preview."
                                }
                            }

                            if blocks.is_empty() && editable {
                                button {
                                    r#type: "button",
                                    class: "w-full text-left rounded-md border border-dashed border-border p-4 text-sm text-muted-foreground hover:border-primary/50 hover:text-foreground transition-colors",
                                    onclick: move |_| state.start_editing_block(0, 0, content.len(), content.clone()),
                                    "Empty document — click to start writing..."
                                }
                            } else {
                                for block in blocks {
                                    BlockItem { block, editable }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn BlockItem(block: DocumentBlock, editable: bool) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let is_editing = (state.editing_block_id)() == Some(block.id);

    if is_editing {
        let draft = (state.editing_block_draft)();
        let rows = draft.lines().count().clamp(2, 18);

        return rsx! {
            div { class: "rounded-lg border border-primary/40 bg-muted/25 p-2.5 space-y-2",
                // Mini formatting bar for the active raw block
                div { class: "flex items-center justify-between gap-2 pb-1.5 border-b border-border/60",
                    div { class: "flex items-center gap-1",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs font-bold",
                            title: "Bold (**text**)",
                            onclick: move |_| {
                                let cur = (state.editing_block_draft)();
                                state.editing_block_draft.set(format!("**{cur}**"));
                            },
                            "B"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs italic",
                            title: "Italic (*text*)",
                            onclick: move |_| {
                                let cur = (state.editing_block_draft)();
                                state.editing_block_draft.set(format!("*{cur}*"));
                            },
                            "I"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs font-mono",
                            title: "Inline Code (`code`)",
                            onclick: move |_| {
                                let cur = (state.editing_block_draft)();
                                state.editing_block_draft.set(format!("`{cur}`"));
                            },
                            "</>"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            title: "Heading (# )",
                            onclick: move |_| {
                                let cur = (state.editing_block_draft)();
                                if !cur.starts_with("# ") {
                                    state.editing_block_draft.set(format!("# {cur}"));
                                }
                            },
                            "H1"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            title: "Bullet List (- )",
                            onclick: move |_| {
                                let cur = (state.editing_block_draft)();
                                if !cur.starts_with("- ") {
                                    state.editing_block_draft.set(format!("- {cur}"));
                                }
                            },
                            "List"
                        }
                    }

                    div { class: "flex items-center gap-1.5",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            onclick: move |_| state.cancel_block_edit(),
                            "Cancel"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            class: "h-6 px-2.5 text-xs",
                            onclick: move |_| state.commit_block_edit(),
                            "Done"
                        }
                    }
                }

                textarea {
                    value: "{draft}",
                    rows: "{rows}",
                    autofocus: true,
                    class: "w-full resize-y bg-background text-foreground rounded border border-input p-2.5 font-mono text-sm leading-relaxed focus:outline-none focus:ring-1 focus:ring-ring",
                    oninput: move |e| state.editing_block_draft.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| {
                        if e.key() == Key::Escape {
                            e.stop_propagation();
                            state.cancel_block_edit();
                        } else if e.modifiers().ctrl() && e.key() == Key::Enter {
                            e.stop_propagation();
                            state.commit_block_edit();
                        }
                    },
                }
            }
        };
    }

    let raw_for_click = block.raw.clone();
    let block_id = block.id;
    let start = block.raw_start;
    let end = block.raw_end;

    rsx! {
        div {
            class: if editable {
                "doc-block group relative rounded-lg px-2.5 py-1.5 -mx-2.5 hover:bg-accent/35 transition-colors cursor-text"
            } else {
                "doc-block rounded-lg px-2.5 py-1.5 -mx-2.5"
            },
            onclick: move |_| {
                if editable {
                    state.start_editing_block(block_id, start, end, raw_for_click.clone());
                }
            },
            {render_block_preview(&block.kind)}
        }
    }
}

fn render_block_preview(kind: &BlockKind) -> Element {
    match kind {
        BlockKind::Frontmatter { entries } => rsx! {
            YamlCard { title: "Properties (YAML Frontmatter)", entries: entries.clone() }
        },
        BlockKind::YamlSection { entries } => rsx! {
            YamlCard { title: "YAML", entries: entries.clone() }
        },
        BlockKind::Heading { level, text } => match level {
            1 => rsx! { h1 { class: "text-2xl font-bold tracking-tight pb-1 border-b border-border", "{text}" } },
            2 => rsx! { h2 { class: "text-xl font-semibold tracking-tight pt-1", "{text}" } },
            3 => rsx! { h3 { class: "text-lg font-semibold", "{text}" } },
            _ => rsx! { h4 { class: "text-base font-semibold text-foreground/90", "{text}" } },
        },
        BlockKind::Paragraph { spans } => rsx! {
            p { class: "text-sm leading-relaxed text-foreground/90",
                {render_inline_spans(spans)}
            }
        },
        BlockKind::List { ordered, items } => {
            if *ordered {
                rsx! {
                    ol { class: "list-decimal pl-6 space-y-1 text-sm text-foreground/90",
                        for item in items {
                            li { {render_inline_spans(&item.spans)} }
                        }
                    }
                }
            } else {
                rsx! {
                    ul { class: "space-y-1 text-sm text-foreground/90",
                        for item in items {
                            li { class: "flex items-start gap-2",
                                match item.checked {
                                    Some(true) => rsx! { span { class: "text-primary font-mono text-xs mt-0.5", "☑" } },
                                    Some(false) => rsx! { span { class: "text-muted-foreground font-mono text-xs mt-0.5", "☐" } },
                                    None => rsx! { span { class: "text-muted-foreground mt-0.5", "•" } },
                                }
                                span { {render_inline_spans(&item.spans)} }
                            }
                        }
                    }
                }
            }
        }
        BlockKind::Blockquote { text } => rsx! {
            blockquote { class: "border-l-2 border-primary/60 pl-4 italic text-sm text-muted-foreground",
                "{text}"
            }
        },
        BlockKind::CodeBlock { language, code } => rsx! {
            div { class: "rounded-md border border-border bg-muted/50 overflow-hidden",
                if let Some(lang) = language {
                    div { class: "px-3 py-1 border-b border-border text-[10px] uppercase tracking-wider text-muted-foreground font-mono",
                        "{lang}"
                    }
                }
                pre { class: "p-3 text-xs font-mono overflow-x-auto text-foreground",
                    "{code}"
                }
            }
        },
        BlockKind::HorizontalRule => rsx! {
            Separator { class: "my-2" }
        },
        BlockKind::PlainText { text } => rsx! {
            p { class: "text-sm leading-relaxed text-foreground/90 whitespace-pre-wrap",
                "{text}"
            }
        },
    }
}

fn render_inline_spans(spans: &[InlineSpan]) -> Element {
    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => rsx! { "{t}" },
                InlineSpan::Bold(t) => rsx! { strong { class: "font-semibold text-foreground", "{t}" } },
                InlineSpan::Italic(t) => rsx! { em { class: "italic", "{t}" } },
                InlineSpan::Code(c) => rsx! {
                    code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-primary", "{c}" }
                },
                InlineSpan::WikiLink(target) => rsx! {
                    span { class: "text-primary underline decoration-primary/40 underline-offset-2 font-medium",
                        "[[{target}]]"
                    }
                },
                InlineSpan::Link { label, .. } => rsx! {
                    span { class: "text-info underline underline-offset-2", "{label}" }
                },
            }
        }
    }
}

#[component]
fn YamlCard(title: String, entries: Vec<YamlEntry>) -> Element {
    rsx! {
        div { class: "rounded-xl border border-border bg-card/60 p-3 space-y-2",
            div { class: "text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                "{title}"
            }
            div { class: "space-y-1.5 text-xs",
                for entry in entries {
                    div { class: "flex items-start gap-3",
                        span { class: "w-28 shrink-0 font-mono text-muted-foreground truncate",
                            "{entry.key}"
                        }
                        if !entry.items.is_empty() {
                            div { class: "flex flex-wrap gap-1",
                                for item in entry.items {
                                    Badge { variant: BadgeVariant::Secondary, class: "text-[11px] px-1.5 py-0 font-normal",
                                        "{item}"
                                    }
                                }
                            }
                        } else {
                            span { class: "text-foreground/90 font-mono", "{entry.value}" }
                        }
                    }
                }
            }
        }
    }
}
