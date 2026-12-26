use dioxus::prelude::*;
use mindvault_core::{
    parse_document_blocks, replace_block_raw, BlockKind, DocumentBlock, InlineSpan,
};

use crate::state::{EditorMode, WebState};

/// Hybrid / Split / Source Markdown & YAML document editor for the web workspace.
#[component]
pub fn DocumentView() -> Element {
    let mut state = use_context::<WebState>();
    let Some(note) = state.active_note() else {
        return rsx! {};
    };

    let mode = (state.editor_mode)();
    let content = note.content.clone();
    let blocks = parse_document_blocks(note.kind, &content);
    let editing_id = (state.editing_block_id)();
    let mut block_draft = use_signal(String::new);

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if mode == EditorMode::Source || mode == EditorMode::Split {
                div {
                    class: if mode == EditorMode::Split {
                        "w-1/2 h-full border-r border-border flex flex-col min-h-0"
                    } else {
                        "flex-1 h-full flex flex-col min-h-0"
                    },
                    textarea {
                        value: "{content}",
                        placeholder: "Start writing Markdown...",
                        class: "flex-1 w-full h-full resize-none bg-background text-foreground p-6 font-mono text-sm leading-relaxed outline-none",
                        oninput: move |e| state.update_active_content(e.value()),
                    }
                }
            }

            if mode == EditorMode::Hybrid || mode == EditorMode::Split {
                div {
                    class: if mode == EditorMode::Split {
                        "w-1/2 h-full overflow-y-auto"
                    } else {
                        "flex-1 h-full overflow-y-auto"
                    },
                    article { class: "max-w-3xl mx-auto px-8 py-6 space-y-3",
                        for block in blocks {
                            {
                                let bid = block.id;
                                let raw = block.raw.clone();
                                let is_editing = mode == EditorMode::Hybrid && editing_id == Some(bid);
                                let full_content = content.clone();
                                let start = block.raw_start;
                                let end = block.raw_end;

                                if is_editing {
                                    rsx! {
                                        div { key: "{bid}", class: "rounded-lg border border-primary/60 bg-muted/30 p-2 space-y-1.5",
                                            textarea {
                                                autofocus: true,
                                                rows: "4",
                                                class: "w-full bg-transparent font-mono text-xs text-foreground outline-none resize-y",
                                                value: "{block_draft}",
                                                oninput: move |e| block_draft.set(e.value()),
                                                onblur: move |_| {
                                                    let updated = replace_block_raw(&full_content, start, end, &block_draft());
                                                    state.update_active_content(updated);
                                                    state.editing_block_id.set(None);
                                                },
                                            }
                                        }
                                    }
                                } else {
                                    rsx! {
                                        div {
                                            key: "{bid}",
                                            class: if mode == EditorMode::Hybrid {
                                                "rounded-md px-2 py-1 -mx-2 hover:bg-accent/30 cursor-text transition-colors"
                                            } else {
                                                "py-0.5"
                                            },
                                            onclick: move |_| {
                                                if mode == EditorMode::Hybrid {
                                                    block_draft.set(raw.clone());
                                                    state.editing_block_id.set(Some(bid));
                                                }
                                            },
                                            BlockPreview { block }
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

#[component]
fn BlockPreview(block: DocumentBlock) -> Element {
    match block.kind {
        BlockKind::Frontmatter { entries } | BlockKind::YamlSection { entries } => rsx! {
            div { class: "rounded-lg border border-border bg-muted/40 p-3 text-xs space-y-1",
                for entry in entries {
                    div { class: "flex items-baseline gap-2",
                        span { class: "font-mono text-muted-foreground shrink-0", "{entry.key}:" }
                        if entry.items.is_empty() {
                            span { class: "text-foreground", "{entry.value}" }
                        } else {
                            div { class: "flex flex-wrap gap-1",
                                for item in entry.items {
                                    span { class: "px-1.5 py-0.5 rounded bg-accent text-accent-foreground text-[11px]",
                                        "{item}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        BlockKind::Heading { level, text } => match level {
            1 => {
                rsx! { h1 { class: "text-2xl font-bold tracking-tight pb-2 border-b border-border", "{text}" } }
            }
            2 => rsx! { h2 { class: "text-xl font-semibold pt-2", "{text}" } },
            3 => rsx! { h3 { class: "text-lg font-semibold pt-1", "{text}" } },
            _ => rsx! { h4 { class: "text-base font-medium", "{text}" } },
        },
        BlockKind::Paragraph { spans } => rsx! {
            p { class: "text-sm leading-relaxed text-foreground/90",
                SpanList { spans }
            }
        },
        BlockKind::List { ordered, items } => {
            if ordered {
                rsx! {
                    ol { class: "list-decimal pl-6 space-y-1 text-sm",
                        for item in items {
                            li { SpanList { spans: item.spans } }
                        }
                    }
                }
            } else {
                rsx! {
                    ul { class: "list-disc pl-6 space-y-1 text-sm",
                        for item in items {
                            li { SpanList { spans: item.spans } }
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
        BlockKind::Callout { title, body, .. } => rsx! {
            div { class: "rounded-lg border-l-4 border-primary/60 bg-primary/10 px-4 py-3 space-y-1",
                div { class: "text-xs font-semibold uppercase tracking-wide text-primary", "{title}" }
                if !body.is_empty() {
                    div { class: "text-sm whitespace-pre-wrap text-foreground/90", "{body}" }
                }
            }
        },
        BlockKind::Table { headers, rows } => rsx! {
            div { class: "overflow-x-auto rounded-lg border border-border",
                table { class: "w-full text-left text-xs border-collapse",
                    thead { class: "bg-muted/60 border-b border-border",
                        tr {
                            for cell in headers {
                                th { class: "px-3 py-2 font-semibold", SpanList { spans: cell } }
                            }
                        }
                    }
                    tbody { class: "divide-y divide-border/60",
                        for row in rows {
                            tr {
                                for cell in row {
                                    td { class: "px-3 py-2", SpanList { spans: cell } }
                                }
                            }
                        }
                    }
                }
            }
        },
        BlockKind::CodeBlock { language, code } => rsx! {
            pre { class: "rounded-lg border border-border bg-muted/50 p-3 overflow-x-auto text-xs font-mono",
                if let Some(lang) = language {
                    if !lang.is_empty() {
                        div { class: "text-[10px] uppercase text-muted-foreground mb-1", "{lang}" }
                    }
                }
                code { "{code}" }
            }
        },
        BlockKind::HorizontalRule => rsx! { hr { class: "border-border my-3" } },
        BlockKind::PlainText { text } => rsx! {
            pre { class: "text-xs font-mono whitespace-pre-wrap text-foreground/90", "{text}" }
        },
    }
}

#[component]
fn SpanList(spans: Vec<InlineSpan>) -> Element {
    let mut state = use_context::<WebState>();
    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => rsx! { "{t}" },
                InlineSpan::Bold(t) => rsx! { strong { class: "font-semibold", "{t}" } },
                InlineSpan::Italic(t) => rsx! { em { class: "italic", "{t}" } },
                InlineSpan::Strikethrough(t) => rsx! { del { class: "line-through opacity-70", "{t}" } },
                InlineSpan::Highlight(t) => rsx! {
                    mark { class: "rounded bg-yellow-400/25 px-1 text-foreground", "{t}" }
                },
                InlineSpan::Tag(tag) => rsx! {
                    span { class: "inline-flex items-center rounded-full bg-primary/15 px-2 py-0.5 text-xs font-medium text-primary", "#{tag}" }
                },
                InlineSpan::Embed(target) => {
                    let tgt = target.clone();
                    rsx! {
                        button {
                            r#type: "button",
                            class: "text-primary underline decoration-primary/40 hover:decoration-primary cursor-pointer",
                            onclick: move |e: MouseEvent| {
                                e.stop_propagation();
                                state.open_wikilink(&tgt);
                            },
                            "![[{target}]]"
                        }
                    }
                }
                InlineSpan::Code(t) => rsx! {
                    code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs", "{t}" }
                },
                InlineSpan::Math(expr) => rsx! {
                    span { class: "font-serif italic px-1 rounded bg-muted/40 text-primary", "{expr}" }
                },
                InlineSpan::Superscript(t) => rsx! { sup { "{t}" } },
                InlineSpan::Subscript(t) => rsx! { sub { "{t}" } },
                InlineSpan::Kbd(t) => rsx! {
                    kbd { class: "rounded border border-border bg-muted px-1 py-0.5 text-[10px] font-mono", "{t}" }
                },
                InlineSpan::FootnoteRef(id) => rsx! {
                    sup { class: "text-[10px] text-primary font-mono", "[{id}]" }
                },
                InlineSpan::Html(html) => rsx! {
                    span { dangerous_inner_html: "{html}" }
                },
                InlineSpan::WikiLink(target) => {
                    let tgt = target.clone();
                    rsx! {
                        button {
                            r#type: "button",
                            class: "text-primary underline decoration-primary/40 hover:decoration-primary cursor-pointer",
                            onclick: move |e: MouseEvent| {
                                e.stop_propagation();
                                state.open_wikilink(&tgt);
                            },
                            "[[{target}]]"
                        }
                    }
                }
                InlineSpan::Link { label, .. } => rsx! {
                    span { class: "text-primary underline", "{label}" }
                },
            }
        }
    }
}
