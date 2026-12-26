use dioxus::prelude::*;
use mindvault_core::canvas::{
    edge_svg_path, smooth_svg_path, ArrowKind, CanvasDocument, CanvasNode, CanvasNodeKind, Rect,
    Vec2, VectorShape,
};
use mindvault_core::{
    parse_document_blocks, parse_inline_line, BlockKind, DocumentBlock, DocumentKind, InlineSpan,
    YamlEntry,
};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::components::ui::separator::Separator;
use ui::icons::{
    ArrowRightIcon, ChevronDownIcon, ChevronRightIcon, CloseIcon, InfoIcon, ListTreeIcon,
    PlusIcon, SquareCheckIcon, SquareIcon, TagIcon,
};

use crate::components::{MediaViewer, PdfViewer};
use crate::editor::{EditorConfig as CmEditorConfig, EditorMode as CmEditorMode, MarkdownEditor};
use crate::state::{EditorMode, LeftPanel, WorkspaceState};

/// Renders the active document in Obsidian-style Live Preview, Source, or Split mode.
#[component]
pub fn DocumentView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let doc_kind = (state.active_doc_kind)();
    if doc_kind == DocumentKind::Pdf {
        return rsx! { PdfViewer {} };
    }
    if doc_kind.is_media() {
        return rsx! { MediaViewer {} };
    }
    let mode = (state.editor_mode)();
    let editable = (state.active_doc_editable)();
    let content = (state.active_note_content)();
    let font_size = (state.editor_font_size)();
    let line_width = (state.editor_line_width)();
    let active_note = (state.active_note_path)();
    let width_style = if line_width == 0 {
        "max-width: 100%;".to_string()
    } else {
        format!("max-width: {line_width}px;")
    };

    let mut tracked_title_path = use_signal(|| Option::<std::path::PathBuf>::None);
    let mut inline_title = use_signal(String::new);
    let mut editing_line = use_signal(|| Option::<usize>::None);

    if tracked_title_path() != active_note {
        tracked_title_path.set(active_note.clone());
        let is_empty_note = active_note.is_some() && content.trim().is_empty();
        editing_line.set(if is_empty_note { Some(0) } else { None });
        let stem = active_note
            .as_ref()
            .and_then(|p| p.file_stem().or_else(|| p.file_name()))
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        inline_title.set(stem);
    }

    let blocks_memo = use_memo(move || {
        let k = (state.active_doc_kind)();
        let m = (state.editor_mode)();
        let ed = (state.active_doc_editable)();
        if ed && ((k == DocumentKind::Markdown && m == EditorMode::Hybrid) || m == EditorMode::Source) {
            return Vec::new();
        }
        let c = (state.active_note_content)();
        parse_document_blocks(k, &c)
    });
    let blocks = blocks_memo();
    let block_count = blocks.len();
    let content_len = content.len();

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if (mode == EditorMode::Source || mode == EditorMode::Split) && editable {
                div {
                    class: if mode == EditorMode::Split {
                        "w-1/2 h-full border-r border-border flex flex-col min-h-0 overflow-y-auto"
                    } else {
                        "flex-1 h-full flex flex-col min-h-0 overflow-y-auto"
                    },
                    div {
                        style: if mode == EditorMode::Split {
                            "max-width: 100%;".to_string()
                        } else {
                            width_style.clone()
                        },
                        class: "w-full mx-auto px-10 py-8 flex-1 flex flex-col min-h-0",
                        if active_note.is_some() && mode == EditorMode::Source {
                            input {
                                r#type: "text",
                                placeholder: "Untitled",
                                class: "w-full mb-5 bg-transparent text-3xl font-bold tracking-tight text-foreground placeholder:text-muted-foreground/35 outline-none",
                                value: "{inline_title}",
                                oninput: move |e| {
                                    let val = e.value();
                                    inline_title.set(val.clone());
                                    state.rename_active_document(val, false);
                                    tracked_title_path.set((state.active_note_path)());
                                },
                                onkeydown: move |e: KeyboardEvent| {
                                    if e.key() == Key::Enter {
                                        state.rename_active_document(inline_title(), true);
                                        tracked_title_path.set((state.active_note_path)());
                                    }
                                },
                                onblur: move |_| {
                                    state.rename_active_document(inline_title(), true);
                                    tracked_title_path.set(None);
                                },
                            }
                        }
                        if doc_kind == DocumentKind::Markdown && mode == EditorMode::Source {
                            MarkdownEditor {
                                content: content.clone(),
                                doc_id: active_note.as_ref().map(|p| p.display().to_string()),
                                mode: CmEditorMode::Source,
                                theme: if (state.dark_mode)() {
                                    "dark".to_string()
                                } else {
                                    "light".to_string()
                                },
                                config: CmEditorConfig {
                                    font_size: font_size as u16,
                                    ..Default::default()
                                },
                                on_change: move |updated| {
                                    state.push_note_undo();
                                    state.active_note_content.set(updated);
                                    state.is_dirty.set(true);
                                },
                            }
                        } else {
                            textarea {
                            "data-note-editor": "true",
                            value: "{content}",
                            placeholder: "Start writing...",
                            style: "font-size: {font_size}px;",
                            class: if (state.word_wrap)() {
                                "flex-1 w-full min-h-[65vh] resize-none bg-transparent text-foreground font-mono leading-relaxed focus:outline-none placeholder:text-muted-foreground/35 whitespace-pre-wrap"
                            } else {
                                "flex-1 w-full min-h-[65vh] resize-none bg-transparent text-foreground font-mono leading-relaxed focus:outline-none placeholder:text-muted-foreground/35 whitespace-pre overflow-x-auto"
                            },
                            oninput: move |e| {
                                state.push_note_undo();
                                state.active_note_content.set(e.value());
                                state.is_dirty.set(true);
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                let ctrl = e.modifiers().ctrl() || e.modifiers().meta();
                                if e.key() == Key::Tab {
                                    e.prevent_default();
                                    let _ = document::eval(
                                        r#"
                                        const ta = document.activeElement;
                                        if (ta && ta.tagName === 'TEXTAREA') {
                                            const s = ta.selectionStart ?? 0;
                                            const end = ta.selectionEnd ?? 0;
                                            ta.setRangeText('  ', s, end, 'end');
                                            ta.dispatchEvent(new Event('input', { bubbles: true }));
                                        }
                                        "#,
                                    );
                                } else if ctrl {
                                    if let Key::Character(ref ch) = e.key() {
                                        if ch.eq_ignore_ascii_case("b") {
                                            e.prevent_default();
                                            let _ = document::eval(
                                                r#"
                                                const ta = document.activeElement;
                                                if (ta && ta.tagName === 'TEXTAREA') {
                                                    const s = ta.selectionStart ?? 0;
                                                    const end = ta.selectionEnd ?? 0;
                                                    const sel = ta.value.slice(s, end);
                                                    ta.setRangeText('**' + sel + '**', s, end, 'select');
                                                    ta.dispatchEvent(new Event('input', { bubbles: true }));
                                                }
                                                "#,
                                            );
                                        } else if ch.eq_ignore_ascii_case("i") {
                                            e.prevent_default();
                                            let _ = document::eval(
                                                r#"
                                                const ta = document.activeElement;
                                                if (ta && ta.tagName === 'TEXTAREA') {
                                                    const s = ta.selectionStart ?? 0;
                                                    const end = ta.selectionEnd ?? 0;
                                                    const sel = ta.value.slice(s, end);
                                                    ta.setRangeText('*' + sel + '*', s, end, 'select');
                                                    ta.dispatchEvent(new Event('input', { bubbles: true }));
                                                }
                                                "#,
                                            );
                                        }
                                    }
                                }
                            },
                        }
                        }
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
                    ScrollAreaViewport { class: "gpu-layer h-full w-full overflow-y-auto overflow-x-hidden focus:outline-none focus-visible:outline-none focus-visible:ring-0",
                        div {
                            "data-print-note": "true",
                            style: "{width_style} font-size: {font_size}px;",
                            class: "px-10 py-8 mx-auto min-h-full w-full min-w-0 flex flex-col break-words [overflow-wrap:anywhere]",
                            if !editable {
                                div { class: "mb-4 flex items-center justify-between rounded-md border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground",
                                    span { "PDF document converted to text preview (read-only)." }
                                    Badge { variant: BadgeVariant::Outline, class: "text-[10px]", "PDF" }
                                }
                            } else if active_note.is_some() {
                                input {
                                    r#type: "text",
                                    placeholder: "Untitled",
                                    class: "w-full mb-2 bg-transparent text-3xl font-bold tracking-tight text-foreground placeholder:text-muted-foreground/35 outline-none",
                                    value: "{inline_title}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        inline_title.set(val.clone());
                                        state.rename_active_document(val, false);
                                        tracked_title_path.set((state.active_note_path)());
                                    },
                                    onkeydown: move |e: KeyboardEvent| {
                                        if e.key() == Key::Enter || e.key() == Key::ArrowDown {
                                            e.prevent_default();
                                            state.rename_active_document(inline_title(), true);
                                            tracked_title_path.set((state.active_note_path)());
                                            editing_line.set(Some(0));
                                        }
                                    },
                                    onblur: move |_| {
                                        state.rename_active_document(inline_title(), true);
                                        tracked_title_path.set(None);
                                    },
                                }
                            }

                            if doc_kind == DocumentKind::Markdown && mode == EditorMode::Hybrid && editable {
                                MarkdownNotepadEditor { font_size, editing_line }
                            } else if blocks.is_empty() && editable {
                                textarea {
                                    value: "{content}",
                                    placeholder: "",
                                    style: "font-size: {font_size}px;",
                                    class: "flex-1 w-full min-h-[65vh] resize-none bg-transparent text-foreground leading-relaxed focus:outline-none",
                                    oninput: move |e| {
                                        state.active_note_content.set(e.value());
                                        state.is_dirty.set(true);
                                    },
                                }
                            } else {
                                div { class: "space-y-2.5",
                                    for block in blocks {
                                        BlockItem { block, editable, font_size }
                                    }
                                }
                                if editable {
                                    if (state.editing_block_id)() == Some(block_count) {
                                        div { class: "py-0.5 mt-2",
                                            InlineBlockTextarea {
                                                font_size,
                                                placeholder: "Continue writing...".to_string(),
                                            }
                                        }
                                    } else {
                                        TrailingBlockTrigger {
                                            block_count,
                                            content_len,
                                            ends_with_double_nl: content.is_empty() || content.ends_with("\n\n"),
                                            ends_with_nl: content.ends_with('\n'),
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
fn InlineBlockTextarea(font_size: u32, #[props(default)] placeholder: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let draft = (state.editing_block_draft)();
    let rows = draft.lines().count().clamp(1, 20);

    rsx! {
        textarea {
            value: "{draft}",
            rows: "{rows}",
            autofocus: true,
            onmounted: move |evt| async move {
                let _ = evt.set_focus(true).await;
            },
            placeholder: "{placeholder}",
            style: "font-size: {font_size}px;",
            class: "w-full bg-transparent text-foreground outline-none resize-none leading-relaxed font-mono placeholder:text-muted-foreground/35",
            oninput: move |e| state.editing_block_draft.set(e.value()),
            onblur: move |_| state.commit_block_edit(),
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
}

#[component]
fn TrailingBlockTrigger(
    block_count: usize,
    content_len: usize,
    ends_with_double_nl: bool,
    ends_with_nl: bool,
) -> Element {
    let mut state = use_context::<WorkspaceState>();

    rsx! {
        div {
            class: "flex-1 min-h-[220px] cursor-text",
            onclick: move |_| {
                if !ends_with_double_nl {
                    let mut updated = (state.active_note_content)();
                    updated.push_str(if ends_with_nl { "\n" } else { "\n\n" });
                    let new_len = updated.len();
                    state.active_note_content.set(updated);
                    state.start_editing_block(block_count, new_len, new_len, String::new());
                } else {
                    state.start_editing_block(block_count, content_len, content_len, String::new());
                }
            },
        }
    }
}

#[component]
fn BlockItem(block: DocumentBlock, editable: bool, font_size: u32) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let is_editing = (state.editing_block_id)() == Some(block.id);

    if is_editing {
        return rsx! {
            div { class: "py-0.5",
                InlineBlockTextarea { font_size }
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
                "doc-block group relative py-0.5 cursor-text"
            } else {
                "doc-block py-0.5"
            },
            onclick: move |_| {
                if editable {
                    state.start_editing_block(block_id, start, end, raw_for_click.clone());
                }
            },
            {render_block_preview(&block, state)}
        }
    }
}

fn callout_style(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "TIP" | "HINT" | "IMPORTANT" => ("border-emerald-500/60 bg-emerald-500/10", "text-emerald-400"),
        "WARNING" | "CAUTION" | "ATTENTION" => ("border-amber-500/60 bg-amber-500/10", "text-amber-400"),
        "DANGER" | "ERROR" | "BUG" | "FAIL" => ("border-red-500/60 bg-red-500/10", "text-red-400"),
        "SUCCESS" | "CHECK" | "DONE" => ("border-green-500/60 bg-green-500/10", "text-green-400"),
        "QUESTION" | "HELP" | "FAQ" => ("border-violet-500/60 bg-violet-500/10", "text-violet-400"),
        "QUOTE" | "CITE" => ("border-zinc-500/60 bg-zinc-500/10", "text-zinc-300"),
        _ => ("border-primary/60 bg-primary/10", "text-primary"),
    }
}

fn render_block_preview(block: &DocumentBlock, mut state: WorkspaceState) -> Element {
    let raw_start = block.raw_start;
    let raw_end = block.raw_end;

    match &block.kind {
        BlockKind::Frontmatter { entries } => rsx! {
            YamlCard { title: "Properties", entries: entries.clone() }
        },
        BlockKind::YamlSection { entries } => rsx! {
            YamlCard { title: "YAML", entries: entries.clone() }
        },
        BlockKind::Heading { level, text } => match level {
            1 => {
                rsx! { h1 { class: "text-2xl font-bold tracking-tight mt-5 mb-2 pb-1.5 border-b border-border/60", "{text}" } }
            }
            2 => rsx! { h2 { class: "text-xl font-semibold tracking-tight mt-4 mb-1.5 pb-1 border-b border-border/45", "{text}" } },
            3 => rsx! { h3 { class: "text-lg font-semibold mt-3 mb-1", "{text}" } },
            _ => rsx! { h4 { class: "text-base font-semibold text-foreground/90 mt-2.5", "{text}" } },
        },
        BlockKind::Paragraph { spans } => {
            let canvas_links = collect_canvas_wikilinks(spans, &state);
            let schema_links = collect_schema_wikilinks(spans, &state);
            rsx! {
                div { class: "space-y-2",
                    p { class: "text-sm leading-relaxed text-foreground/90",
                        {render_inline_spans(spans, state)}
                    }
                    for target in canvas_links {
                        CanvasEmbedFrame { target }
                    }
                    for target in schema_links {
                        SchemaEmbedCard { target }
                    }
                }
            }
        }
        BlockKind::List { ordered, items } => {
            if *ordered {
                rsx! {
                    ol { class: "list-decimal pl-6 space-y-1 text-sm text-foreground/90",
                        for item in items {
                            li { {render_inline_spans(&item.spans, state)} }
                        }
                    }
                }
            } else {
                let mut task_idx = 0usize;
                rsx! {
                    ul { class: "space-y-1 text-sm text-foreground/90",
                        for item in items {
                            {
                                let current_task_idx = if item.checked.is_some() {
                                    let idx = task_idx;
                                    task_idx += 1;
                                    Some(idx)
                                } else {
                                    None
                                };
                                rsx! {
                                    li { class: "flex items-start gap-2",
                                        match (item.checked, current_task_idx) {
                                            (Some(true), Some(idx)) => rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "text-primary mt-0.5 hover:opacity-80 cursor-pointer",
                                                    onclick: move |e| {
                                                        e.stop_propagation();
                                                        state.toggle_task_checkbox(raw_start, raw_end, idx);
                                                    },
                                                    SquareCheckIcon { size: 15 }
                                                }
                                            },
                                            (Some(false), Some(idx)) => rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "text-muted-foreground mt-0.5 hover:text-foreground cursor-pointer",
                                                    onclick: move |e| {
                                                        e.stop_propagation();
                                                        state.toggle_task_checkbox(raw_start, raw_end, idx);
                                                    },
                                                    SquareIcon { size: 15 }
                                                }
                                            },
                                            _ => rsx! { span { class: "text-muted-foreground mt-0.5", "•" } },
                                        }
                                        span {
                                            class: if item.checked == Some(true) { "line-through text-muted-foreground" } else { "" },
                                            {render_inline_spans(&item.spans, state)}
                                        }
                                    }
                                }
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
        BlockKind::Callout { kind, title, body } => {
            let (box_cls, title_cls) = callout_style(kind);
            rsx! {
                div { class: "rounded-lg border-l-4 px-4 py-3 space-y-1.5 {box_cls}",
                    div { class: "flex items-center gap-2 text-xs font-semibold uppercase tracking-wide {title_cls}",
                        InfoIcon { size: 14 }
                        span { "{title}" }
                    }
                    if !body.is_empty() {
                        div { class: "text-sm leading-relaxed text-foreground/90 whitespace-pre-wrap",
                            "{body}"
                        }
                    }
                }
            }
        }
        BlockKind::Table { headers, rows } => rsx! {
            div { class: "overflow-x-auto rounded-lg border border-border",
                table { class: "w-full text-left text-xs border-collapse",
                    thead { class: "bg-muted/60 border-b border-border",
                        tr {
                            for cell in headers {
                                th { class: "px-3 py-2 font-semibold text-foreground",
                                    {render_inline_spans(cell, state)}
                                }
                            }
                        }
                    }
                    tbody { class: "divide-y divide-border/60",
                        for row in rows {
                            tr { class: "hover:bg-muted/25",
                                for cell in row {
                                    td { class: "px-3 py-2 text-foreground/90",
                                        {render_inline_spans(cell, state)}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        BlockKind::CodeBlock { language, code } => {
            if language
                .as_deref()
                .is_some_and(|l| l.eq_ignore_ascii_case("mermaid"))
            {
                rsx! { MermaidDiagramCard { code: code.clone() } }
            } else {
                rsx! {
                    div { class: "rounded-lg border border-border/80 bg-muted/40 overflow-hidden",
                        div { class: "px-3 py-1.5 border-b border-border/70 bg-muted/50 flex items-center justify-between text-[10px] uppercase tracking-wider text-muted-foreground font-mono",
                            span {
                                if let Some(lang) = language { "{lang}" } else { "code" }
                            }
                            {
                                let code_copy = code.clone();
                                rsx! {
                                    button {
                                        r#type: "button",
                                        class: "rounded px-1.5 py-0.5 text-[10px] normal-case tracking-normal hover:bg-accent hover:text-foreground cursor-pointer",
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            WorkspaceState::copy_to_clipboard(&code_copy);
                                            state.notify("Copied code");
                                        },
                                        "Copy"
                                    }
                                }
                            }
                        }
                        pre { class: "p-3.5 text-xs font-mono leading-relaxed overflow-x-auto text-foreground",
                            "{code}"
                        }
                    }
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

/// Parse an optional Obsidian-style embed size suffix (`|500`, `|500px`, `|h=500`, `|x500`, `|800x500`).
fn parse_embed_dimensions(raw: &str) -> Option<(Option<f64>, f64)> {
    let (_, rhs) = raw.split_once('|')?;
    let s = rhs.trim().to_ascii_lowercase();
    let s = s
        .strip_prefix("h=")
        .or_else(|| s.strip_prefix("h:"))
        .or_else(|| s.strip_prefix("height="))
        .or_else(|| s.strip_prefix("height:"))
        .unwrap_or(&s)
        .trim();
    if let Some((w_str, h_str)) = s.split_once('x') {
        let h = h_str.trim().trim_end_matches("px").parse::<f64>().ok()?;
        let w = if w_str.trim().is_empty() {
            None
        } else {
            w_str.trim().trim_end_matches("px").parse::<f64>().ok()
        };
        return Some((w.map(|v| v.clamp(200.0, 2000.0)), h.clamp(140.0, 960.0)));
    }
    let h = s.trim_end_matches("px").parse::<f64>().ok()?;
    Some((None, h.clamp(140.0, 960.0)))
}

/// Format a WikiLink (`[[target|alias]]` or `[[target#heading]]`) the way Obsidian renders it.
fn format_wikilink_display(raw: &str) -> String {
    if parse_embed_dimensions(raw).is_none() {
        if let Some((_, alias)) = raw.split_once('|') {
            let alias = alias.trim();
            if !alias.is_empty() {
                return alias.to_string();
            }
        }
    }
    let target = raw.split('|').next().unwrap_or(raw).trim();
    if let Some((note, heading)) = target.split_once('#') {
        let note = note.trim();
        let heading = heading.trim();
        if note.is_empty() {
            return heading.to_string();
        }
        if !heading.is_empty() {
            return format!("{note} > {heading}");
        }
    }
    target.to_string()
}

fn render_highlighted_text(text: &str, query: &str, match_case: bool) -> Element {
    let q = query.trim();
    if q.is_empty() {
        return rsx! { "{text}" };
    }
    let haystack = if match_case {
        text.to_string()
    } else {
        text.to_ascii_lowercase()
    };
    let needle = if match_case {
        q.to_string()
    } else {
        q.to_ascii_lowercase()
    };
    if !haystack.contains(&needle) {
        return rsx! { "{text}" };
    }

    let mut parts: Vec<(String, bool)> = Vec::new();
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(&needle) {
        let abs = start + pos;
        if abs > start {
            parts.push((text[start..abs].to_string(), false));
        }
        let end = (abs + needle.len()).min(text.len());
        parts.push((text[abs..end].to_string(), true));
        start = end;
    }
    if start < text.len() {
        parts.push((text[start..].to_string(), false));
    }

    rsx! {
        for (chunk, is_match) in parts {
            if is_match {
                mark {
                    "data-find-match": "true",
                    class: "rounded-xs bg-yellow-400/35 px-0.5 text-foreground",
                    "{chunk}"
                }
            } else {
                "{chunk}"
            }
        }
    }
}

fn render_inline_spans(spans: &[InlineSpan], mut state: WorkspaceState) -> Element {
    let find_query = if (state.find_in_note_open)() {
        (state.find_in_note_query)()
    } else {
        String::new()
    };
    let match_case = (state.find_match_case)();
    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => render_highlighted_text(t, &find_query, match_case),
                InlineSpan::Bold(t) => rsx! { strong { class: "font-semibold text-foreground", "{t}" } },
                InlineSpan::Italic(t) => rsx! { em { class: "italic", "{t}" } },
                InlineSpan::Strikethrough(t) => rsx! { del { class: "line-through text-muted-foreground", "{t}" } },
                InlineSpan::Highlight(t) => rsx! {
                    mark { class: "rounded bg-yellow-400/25 px-1 text-foreground", "{t}" }
                },
                InlineSpan::Code(c) => rsx! {
                    code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-primary", "{c}" }
                },
                InlineSpan::Math(expr) => rsx! {
                    span { class: "inline-flex items-baseline gap-0.5 font-serif text-[1.03em] text-foreground px-0.5",
                        {render_latex_math(expr)}
                    }
                },
                InlineSpan::Superscript(t) => rsx! {
                    sup { class: "text-[0.75em] align-super", "{t}" }
                },
                InlineSpan::Subscript(t) => rsx! {
                    sub { class: "text-[0.75em] align-sub", "{t}" }
                },
                InlineSpan::Kbd(t) => rsx! {
                    kbd { class: "inline-flex items-center rounded border border-border bg-muted/80 px-1.5 py-0.5 font-mono text-[11px] font-medium text-foreground shadow-2xs",
                        "{t}"
                    }
                },
                InlineSpan::FootnoteRef(id) => rsx! {
                    sup { class: "ml-0.5 rounded bg-primary/15 px-1 text-[10px] font-mono text-primary",
                        "[{id}]"
                    }
                },
                InlineSpan::Html(html) => {
                    let safe = sanitize_html_fragment(html);
                    rsx! {
                        span {
                            class: "inline-block align-baseline [&_a]:text-primary [&_a]:underline [&_u]:underline [&_abbr]:underline [&_abbr]:decoration-dotted [&_abbr]:cursor-help [&_mark]:bg-yellow-400/30 [&_mark]:px-0.5 [&_code]:font-mono [&_code]:bg-muted [&_code]:px-1 [&_code]:rounded",
                            dangerous_inner_html: "{safe}"
                        }
                    }
                }
                InlineSpan::Tag(tag) => rsx! {
                    span { class: "inline-flex items-center rounded-full bg-primary/15 px-2 py-0.5 text-xs font-medium text-primary",
                        "#{tag}"
                    }
                },
                InlineSpan::WikiLink(target) => {
                    let target_owned = target.clone();
                    let display_text = format_wikilink_display(target);
                    rsx! {
                        button {
                            r#type: "button",
                            class: "text-primary underline decoration-primary/45 underline-offset-2 hover:decoration-primary cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                state.open_wikilink(&target_owned);
                            },
                            "{display_text}"
                        }
                    }
                }
                InlineSpan::Embed(target) => {
                    let target_owned = target.clone();
                    if WorkspaceState::is_schema_link(target) || state.resolve_database_link(target).is_some() {
                        rsx! {
                            SchemaEmbedCard { target: target_owned }
                        }
                    } else if state.resolve_canvas_link(target).is_some() {
                        rsx! {
                            CanvasEmbedFrame { target: target_owned }
                        }
                    } else if state.resolve_note_link(target).is_some() {
                        rsx! {
                            NoteEmbedCard { target: target_owned }
                        }
                    } else {
                        rsx! {
                            button {
                                r#type: "button",
                                class: "inline-flex items-center gap-1 rounded border border-primary/30 bg-primary/10 px-1.5 py-0.5 text-xs font-medium text-primary hover:bg-primary/20 cursor-pointer",
                                onclick: move |e| {
                                    e.stop_propagation();
                                    state.open_wikilink(&target_owned);
                                },
                                "![[{target}]]"
                            }
                        }
                    }
                }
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
        div { class: "rounded-lg border border-border bg-card/60 p-3 space-y-2",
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

/// Split optional YAML frontmatter (`---\n...\n---\n`) from the Markdown body and extract `tags`.
fn split_frontmatter_and_body(content: &str) -> (String, Vec<String>, String) {
    let after_open = if let Some(s) = content.strip_prefix("---\r\n") {
        (5usize, s)
    } else if let Some(s) = content.strip_prefix("---\n") {
        (4usize, s)
    } else {
        return (String::new(), Vec::new(), content.to_string());
    };

    let (open_len, rest) = after_open;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed == "---" {
            let fm_raw = content[..open_len + offset + line.len()].to_string();
            let yaml_body = &rest[..offset];
            let mut tags = Vec::new();
            let mut in_tags = false;
            for yline in yaml_body.lines() {
                let t = yline.trim();
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                if let Some(after_k) = t.strip_prefix("tags:") {
                    in_tags = true;
                    let inline = after_k.trim().trim_matches(&['[', ']'][..]);
                    for part in inline.split(',') {
                        let tag = part.trim().trim_start_matches('#');
                        if !tag.is_empty() {
                            tags.push(tag.to_string());
                        }
                    }
                } else if in_tags {
                    if let Some(item) = t.strip_prefix("- ") {
                        let tag = item.trim().trim_start_matches('#');
                        if !tag.is_empty() {
                            tags.push(tag.to_string());
                        }
                    } else if t.contains(':') {
                        in_tags = false;
                    }
                }
            }
            let body = content[fm_raw.len()..].to_string();
            return (fm_raw, tags, body);
        }
        offset += line.len();
    }

    (String::new(), Vec::new(), content.to_string())
}

/// Smart list/blockquote continuation when pressing Enter on a line.
fn next_list_continuation(line: &str) -> (Option<String>, String) {
    let indent_len = line.len() - line.trim_start().len();
    let trimmed = &line[indent_len..];

    for prefix in ["- [ ] ", "- [x] ", "- [X] ", "* [ ] ", "* [x] ", "* [X] "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            if rest.trim().is_empty() {
                return (Some(String::new()), String::new());
            }
            let bullet = &prefix[..2];
            return (
                None,
                if bullet == "* " {
                    "* [ ] ".to_string()
                } else {
                    "- [ ] ".to_string()
                },
            );
        }
    }
    for prefix in ["- ", "* ", "> "] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            if rest.trim().is_empty() {
                return (Some(String::new()), String::new());
            }
            return (None, prefix.to_string());
        }
    }
    if let Some((num_str, rest)) = trimmed.split_once(". ") {
        if !num_str.is_empty() && num_str.bytes().all(|b| b.is_ascii_digit()) {
            if rest.trim().is_empty() {
                return (Some(String::new()), String::new());
            }
            let next_num = num_str.parse::<usize>().unwrap_or(1) + 1;
            return (None, format!("{next_num}. "));
        }
    }
    (None, String::new())
}

/// Mutate the Markdown body lines in-place without cloning `Vec<String>` into every line's closure.
fn mutate_body_lines<R>(
    mut state: WorkspaceState,
    f: impl FnOnce(&mut Vec<String>) -> R,
) -> R {
    state.push_note_undo();
    let content = (state.active_note_content)();
    let (fm_raw, _, body) = split_frontmatter_and_body(&content);
    let mut lines: Vec<String> = if body.is_empty() {
        vec![String::new()]
    } else {
        body.split('\n')
            .map(|s| s.trim_end_matches('\r').to_string())
            .collect()
    };
    let res = f(&mut lines);
    let new_body = lines.join("\n");
    state.active_note_content.set(format!("{fm_raw}{new_body}"));
    state.is_dirty.set(true);
    res
}

fn active_line_editor_class(line: &str, in_code_fence: bool) -> &'static str {
    if in_code_fence {
        return "w-full bg-muted/40 rounded px-2 py-0.5 text-foreground font-mono leading-relaxed outline-none resize-none overflow-hidden";
    }
    let trimmed = line.trim_start();
    if trimmed.starts_with("# ") {
        "w-full bg-transparent text-2xl font-bold tracking-tight text-foreground outline-none resize-none overflow-hidden"
    } else if trimmed.starts_with("## ") {
        "w-full bg-transparent text-xl font-semibold tracking-tight text-foreground outline-none resize-none overflow-hidden"
    } else if trimmed.starts_with("### ") {
        "w-full bg-transparent text-lg font-semibold text-foreground outline-none resize-none overflow-hidden"
    } else if trimmed.starts_with("> ") {
        "w-full bg-transparent border-l-2 border-primary/60 pl-3 italic text-muted-foreground leading-relaxed outline-none resize-none overflow-hidden"
    } else {
        "w-full bg-transparent text-foreground leading-relaxed outline-none resize-none overflow-hidden placeholder:text-muted-foreground/35"
    }
}

fn line_has_inline_markdown(line: &str) -> bool {
    line.contains("**")
        || line.contains("~~")
        || line.contains("==")
        || line.contains('`')
        || line.contains("[[")
        || line.contains("](")
}

enum NotepadSegment {
    Line(usize),
    Table {
        start: usize,
        headers: Vec<Vec<InlineSpan>>,
        rows: Vec<(usize, Vec<Vec<InlineSpan>>)>,
    },
    CodeBlock {
        start: usize,
        language: Option<String>,
        code: String,
    },
    Callout {
        start: usize,
        kind: String,
        title: String,
        body: String,
    },
    MathBlock {
        start: usize,
        expr: String,
    },
    Blockquote {
        start: usize,
        body_lines: Vec<String>,
    },
    HtmlBlock {
        start: usize,
        html: String,
    },
}

fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    t.contains('|')
        && t.contains('-')
        && t.bytes()
            .all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t'))
}

fn parse_pipe_row(line: &str) -> Vec<Vec<InlineSpan>> {
    let t = line.trim();
    let inner = t.strip_prefix('|').unwrap_or(t);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner
        .split('|')
        .map(|cell| {
            let c = cell.trim();
            parse_inline_line(c).unwrap_or_else(|| vec![InlineSpan::Text(c.to_string())])
        })
        .collect()
}

fn group_markdown_lines(lines: &[String], editing_line: Option<usize>) -> Vec<NotepadSegment> {
    let mut out = Vec::new();
    let n = lines.len();
    let mut i = 0usize;

    while i < n {
        let trimmed = lines[i].trim_start();

        // 1. Fenced code block
        if trimmed.starts_with("```") {
            let lang_raw = trimmed.trim_start_matches('`').trim();
            let language = if lang_raw.is_empty() {
                None
            } else {
                Some(lang_raw.to_string())
            };
            let mut j = i + 1;
            while j < n && !lines[j].trim_start().starts_with("```") {
                j += 1;
            }
            let end = if j < n { j } else { n - 1 };
            let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
            if !editing_inside {
                let code_end = if j < n { j } else { n };
                let code = lines[i + 1..code_end].join("\n");
                out.push(NotepadSegment::CodeBlock {
                    start: i,
                    language,
                    code,
                });
                i = end + 1;
                continue;
            } else {
                for k in i..=end {
                    out.push(NotepadSegment::Line(k));
                }
                i = end + 1;
                continue;
            }
        }

        // 1b. Display Math block ($$ ... $$)
        if trimmed.starts_with("$$") {
            let after_open = trimmed.trim_start_matches('$').trim();
            if after_open.ends_with("$$") && after_open.len() >= 2 {
                let expr = after_open.trim_end_matches('$').trim().to_string();
                if editing_line != Some(i) {
                    out.push(NotepadSegment::MathBlock { start: i, expr });
                    i += 1;
                    continue;
                }
            } else {
                let mut j = i + 1;
                while j < n && !lines[j].trim().ends_with("$$") {
                    j += 1;
                }
                if j < n {
                    let editing_inside = editing_line.is_some_and(|el| el >= i && el <= j);
                    if !editing_inside {
                        let expr = lines[(i + 1)..j].join("\n");
                        out.push(NotepadSegment::MathBlock { start: i, expr });
                        i = j + 1;
                        continue;
                    }
                }
            }
        }

        // 2. Markdown table
        if trimmed.starts_with('|') && i + 1 < n && is_table_separator(&lines[i + 1]) {
            let mut end = i + 1;
            while end + 1 < n && lines[end + 1].trim().starts_with('|') {
                end += 1;
            }
            let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
            if !editing_inside {
                let headers = parse_pipe_row(&lines[i]);
                let rows = ((i + 2)..=end)
                    .map(|r| (r, parse_pipe_row(&lines[r])))
                    .collect();
                out.push(NotepadSegment::Table {
                    start: i,
                    headers,
                    rows,
                });
                i = end + 1;
                continue;
            } else {
                for k in i..=end {
                    out.push(NotepadSegment::Line(k));
                }
                i = end + 1;
                continue;
            }
        }

        // 3. Obsidian multi-line callout
        if let Some(after_q) = trimmed.strip_prefix("> [!") {
            if let Some(close_idx) = after_q.find(']') {
                let kind = after_q[..close_idx].trim().to_ascii_uppercase();
                let custom_title = after_q[close_idx + 1..].trim();
                let title = if custom_title.is_empty() {
                    kind.clone()
                } else {
                    custom_title.to_string()
                };
                let mut end = i;
                while end + 1 < n && lines[end + 1].trim_start().starts_with('>') {
                    end += 1;
                }
                let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
                if !editing_inside {
                    let body = lines[(i + 1)..=end]
                        .iter()
                        .map(|l| {
                            let lt = l.trim_start();
                            lt.strip_prefix("> ")
                                .or_else(|| lt.strip_prefix('>'))
                                .unwrap_or(lt)
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    out.push(NotepadSegment::Callout {
                        start: i,
                        kind,
                        title,
                        body,
                    });
                    i = end + 1;
                    continue;
                }
            }
        }

        // 4. Multi-line Blockquote (supports nested headings, lists, code blocks, etc.)
        if trimmed.starts_with('>') {
            let mut end = i;
            while end + 1 < n && lines[end + 1].trim_start().starts_with('>') {
                end += 1;
            }
            let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
            if !editing_inside {
                let body_lines: Vec<String> = lines[i..=end]
                    .iter()
                    .map(|l| {
                        let lt = l.trim_start();
                        lt.strip_prefix("> ")
                            .or_else(|| lt.strip_prefix('>'))
                            .unwrap_or(lt)
                            .to_string()
                    })
                    .collect();
                out.push(NotepadSegment::Blockquote {
                    start: i,
                    body_lines,
                });
                i = end + 1;
                continue;
            }
        }

        // 5. HTML Block or HTML Comment (<!-- ... -->, <div>, <details>, <table>, <p>, <center>, etc.)
        if trimmed.starts_with('<') && !trimmed.starts_with("<kbd>") {
            if trimmed.starts_with("<!--") {
                let mut end = i;
                while end < n && !lines[end].contains("-->") {
                    end += 1;
                }
                let end = end.min(n - 1);
                let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
                if !editing_inside {
                    out.push(NotepadSegment::HtmlBlock {
                        start: i,
                        html: String::new(),
                    });
                    i = end + 1;
                    continue;
                }
            } else if let Some(tag) = extract_block_html_tag(trimmed) {
                let close_tag = format!("</{tag}>");
                let mut end = i;
                let single_line_self_close = matches!(tag.as_str(), "hr" | "br" | "img")
                    || trimmed.contains("/>")
                    || trimmed.to_ascii_lowercase().contains(&close_tag);
                if !single_line_self_close {
                    while end + 1 < n && !lines[end].to_ascii_lowercase().contains(&close_tag) {
                        end += 1;
                    }
                }
                let editing_inside = editing_line.is_some_and(|el| el >= i && el <= end);
                if !editing_inside {
                    let html = lines[i..=end].join("\n");
                    out.push(NotepadSegment::HtmlBlock { start: i, html });
                    i = end + 1;
                    continue;
                }
            }
        }

        out.push(NotepadSegment::Line(i));
        i += 1;
    }

    out
}

fn heading_level(line: &str) -> Option<u8> {
    let trimmed = line.trim_start();
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes).is_some_and(|b| *b == b' ' || *b == b'\t') {
        Some(hashes as u8)
    } else {
        None
    }
}

/// Real-time line-by-line Obsidian Markdown notepad editor:
/// Title (above) -> Optional Tags (styled links) -> Line-by-line editable body.
#[component]
fn MarkdownNotepadEditor(font_size: u32, mut editing_line: Signal<Option<usize>>) -> Element {
    let state = use_context::<WorkspaceState>();
    let content = (state.active_note_content)();
    let active_note = (state.active_note_path)();
    let mut tracked_note = use_signal(|| Option::<std::path::PathBuf>::None);
    let mut collapsed_headings = use_signal(std::collections::HashSet::<usize>::new);
    let mut drag_origin = use_signal(|| Option::<(f64, f64)>::None);
    let mut selection_anchor_line = use_signal(|| Option::<usize>::None);
    if tracked_note() != active_note {
        tracked_note.set(active_note);
        collapsed_headings.write().clear();
        selection_anchor_line.set(None);
    }
    if let Some(target_line) = (state.pending_goto_line)() {
        let mut st = state;
        st.pending_goto_line.set(None);
        editing_line.set(Some(target_line));
        let _ = document::eval(&format!(
            "requestAnimationFrame(() => {{ document.querySelector('[data-line-idx=\"{target_line}\"]')?.scrollIntoView({{ block: 'center' }}); }});"
        ));
    }

    let (fm_raw, tags, body) = split_frontmatter_and_body(&content);
    let lines: Vec<String> = if body.is_empty() {
        vec![String::new()]
    } else {
        body.split('\n')
            .map(|s| s.trim_end_matches('\r').to_string())
            .collect()
    };
    let line_count = lines.len();

    // Track fenced code blocks across lines so lines inside ``` render as code.
    let mut fence_flags = Vec::with_capacity(line_count);
    let mut in_fence = false;
    for l in &lines {
        let is_fence_marker = l.trim_start().starts_with("```");
        fence_flags.push(in_fence || is_fence_marker);
        if is_fence_marker {
            in_fence = !in_fence;
        }
    }

    // Compute which lines are hidden under a collapsed heading (# H1, ## H2, ..., ###### H6).
    let mut hidden_by_heading = vec![false; line_count];
    {
        let collapsed = collapsed_headings.read();
        let mut collapsed_stack: Vec<u8> = Vec::new();
        for i in 0..line_count {
            if !fence_flags[i] {
                if let Some(lvl) = heading_level(&lines[i]) {
                    while let Some(&top) = collapsed_stack.last() {
                        if top >= lvl {
                            collapsed_stack.pop();
                        } else {
                            break;
                        }
                    }
                    let hidden = !collapsed_stack.is_empty();
                    hidden_by_heading[i] = hidden;
                    if !hidden && collapsed.contains(&i) {
                        collapsed_stack.push(lvl);
                    }
                    continue;
                }
            }
            hidden_by_heading[i] = !collapsed_stack.is_empty();
        }
    }

    let segments = group_markdown_lines(&lines, editing_line());

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0",
            // Obsidian-style collapsible Properties panel (tags, aliases, and custom YAML fields)
            NotePropertiesPanel {
                fm_raw: fm_raw.clone(),
                tags,
                body,
            }

            // Main Content: Unified selectable page with click-to-edit lines
            div {
                class: "mt-3 space-y-1 min-w-0 break-words [overflow-wrap:anywhere] select-text cursor-text",
                onmousedown: move |e| {
                    let c = e.client_coordinates();
                    drag_origin.set(Some((c.x, c.y)));
                },
                for segment in segments {
                    match segment {
                        NotepadSegment::Table { start, headers, rows } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                                rsx! {
                            div {
                                key: "table-{start}",
                                "data-line-idx": "{start}",
                                class: "my-2 overflow-x-auto",
                                table { class: "w-full text-left border-collapse",
                                    style: "font-size: {font_size}px;",
                                    thead {
                                        tr { class: "border-b border-border",
                                            for cell in headers {
                                                th {
                                                    class: "py-2 pr-6 font-semibold text-foreground cursor-text",
                                                    onclick: move |e| {
                                                        if is_plain_click(drag_origin(), &e) {
                                                            editing_line.set(Some(start));
                                                        }
                                                    },
                                                    {render_inline_spans(&cell, state)}
                                                }
                                            }
                                        }
                                    }
                                    tbody { class: "divide-y divide-border/60",
                                        for (row_idx, row) in rows {
                                            tr {
                                                class: "cursor-text",
                                                onclick: move |e| {
                                                    if is_plain_click(drag_origin(), &e) {
                                                        editing_line.set(Some(row_idx));
                                                    }
                                                },
                                                for cell in row {
                                                    td { class: "py-2.5 pr-6 text-foreground/90",
                                                        {render_inline_spans(&cell, state)}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                                }
                            }
                        },
                        NotepadSegment::CodeBlock { start, language, code } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else if language
                                .as_deref()
                                .is_some_and(|l| l.eq_ignore_ascii_case("mermaid"))
                            {
                                rsx! {
                                    div {
                                        key: "mermaid-{start}",
                                        class: "my-2 cursor-text",
                                        onclick: move |e| {
                                                        if is_plain_click(drag_origin(), &e) {
                                                            editing_line.set(Some(start));
                                                        }
                                                    },
                                        MermaidDiagramCard { code }
                                    }
                                }
                            } else {
                                rsx! {
                            div {
                                key: "code-{start}",
                                "data-line-idx": "{start}",
                                class: "my-2 rounded-lg border border-border/80 bg-muted/40 overflow-hidden cursor-text",
                                onclick: move |e| {
                                                        if is_plain_click(drag_origin(), &e) {
                                                            editing_line.set(Some(start));
                                                        }
                                                    },
                                div { class: "px-3 py-1.5 border-b border-border/70 bg-muted/50 flex items-center justify-between text-[10px] uppercase tracking-wider text-muted-foreground font-mono",
                                    span {
                                        if let Some(lang) = language { "{lang}" } else { "code" }
                                    }
                                    {
                                        let code_copy = code.clone();
                                        let mut st = state;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: "rounded px-1.5 py-0.5 text-[10px] normal-case tracking-normal hover:bg-accent hover:text-foreground cursor-pointer",
                                                onclick: move |e| {
                                                    e.stop_propagation();
                                                    WorkspaceState::copy_to_clipboard(&code_copy);
                                                    st.notify("Copied code");
                                                },
                                                "Copy"
                                            }
                                        }
                                    }
                                }
                                pre { class: "p-3.5 text-xs font-mono leading-relaxed overflow-x-auto text-foreground",
                                    "{code}"
                                }
                            }
                                }
                            }
                        },
                        NotepadSegment::MathBlock { start, expr } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                                rsx! {
                                    div {
                                        key: "math-{start}",
                                        "data-line-idx": "{start}",
                                        class: "my-3 py-1.5 text-center font-serif text-lg text-foreground cursor-text overflow-x-auto",
                                        onclick: move |e| {
                                                        if is_plain_click(drag_origin(), &e) {
                                                            editing_line.set(Some(start));
                                                        }
                                                    },
                                        span { class: "inline-flex items-baseline justify-center gap-0.5",
                                            {render_latex_math(&expr)}
                                        }
                                    }
                                }
                            }
                        },
                        NotepadSegment::Callout { start, kind, title, body } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                            let (box_cls, title_cls) = callout_style(&kind);
                            rsx! {
                                div {
                                    key: "callout-{start}",
                                    "data-line-idx": "{start}",
                                    class: "my-2 rounded-lg border-l-4 px-4 py-3 space-y-1.5 cursor-text {box_cls}",
                                    onclick: move |e| {
                                                        if is_plain_click(drag_origin(), &e) {
                                                            editing_line.set(Some(start));
                                                        }
                                                    },
                                    div { class: "flex items-center gap-2 text-xs font-semibold uppercase tracking-wide {title_cls}",
                                        InfoIcon { size: 14 }
                                        span { "{title}" }
                                    }
                                    if !body.is_empty() {
                                        div { class: "text-sm leading-relaxed text-foreground/90 whitespace-pre-wrap",
                                            "{body}"
                                        }
                                    }
                                }
                            }
                            }
                        }
                        NotepadSegment::Blockquote { start, body_lines } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                                rsx! {
                                    blockquote {
                                        key: "blockquote-{start}",
                                        "data-line-idx": "{start}",
                                        class: "my-2 rounded-r-lg border-l-4 border-primary/50 bg-muted/25 px-4 py-3 space-y-1.5 cursor-text",
                                        onclick: move |e| {
                                            if is_plain_click(drag_origin(), &e) {
                                                editing_line.set(Some(start));
                                            }
                                        },
                                        {render_nested_markdown_lines(&body_lines, font_size, state)}
                                    }
                                }
                            }
                        }
                        NotepadSegment::HtmlBlock { start, html } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) || html.is_empty() {
                                rsx! {}
                            } else {
                                let safe = sanitize_html_fragment(&html);
                                rsx! {
                                    div {
                                        key: "html-{start}",
                                        "data-line-idx": "{start}",
                                        class: "my-2 text-sm leading-relaxed text-foreground/90 cursor-text [&_a]:text-primary [&_a]:underline [&_dl]:space-y-1 [&_dt]:font-semibold [&_dt]:text-foreground [&_dd]:pl-6 [&_dd]:text-muted-foreground [&_table]:w-full [&_table]:border-collapse [&_th]:border [&_th]:border-border [&_th]:px-2 [&_th]:py-1 [&_td]:border [&_td]:border-border [&_td]:px-2 [&_td]:py-1 [&_details]:rounded-md [&_details]:border [&_details]:border-border [&_details]:p-2.5 [&_summary]:cursor-pointer [&_summary]:font-medium",
                                        onclick: move |e| {
                                            if is_plain_click(drag_origin(), &e) {
                                                editing_line.set(Some(start));
                                            }
                                        },
                                        dangerous_inner_html: "{safe}"
                                    }
                                }
                            }
                        }
                        NotepadSegment::Line(idx) => {
                            if hidden_by_heading.get(idx).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                            let is_editing = editing_line() == Some(idx);
                            let line_val = lines[idx].clone();
                            let in_code_fence = fence_flags[idx];
                            let is_heading = !in_code_fence && heading_level(&line_val).is_some();
                            let is_heading_collapsed = is_heading && collapsed_headings.read().contains(&idx);

                        if is_editing {
                            let approx_rows = ((line_val.chars().count() / 76) + 1).clamp(1, 8);
                            let line_cls = active_line_editor_class(&line_val, in_code_fence);
                            let show_live_preview = !in_code_fence
                                && (line_has_inline_markdown(&line_val)
                                    || heading_level(&line_val).is_some()
                                    || line_val.trim_start().starts_with("- ")
                                    || line_val.trim_start().starts_with("* ")
                                    || line_val.trim_start().starts_with("> ")
                                    || line_val.trim() == "---"
                                    || line_val.trim() == "***"
                                    || line_val.trim() == "___");
                            let live_preview_line = line_val.clone();

                            rsx! {
                                div { key: "edit-line-{idx}", class: "py-0.5",
                                    textarea {
                                        value: "{line_val}",
                                        rows: "{approx_rows}",
                                        autofocus: true,
                                        onmounted: move |evt| async move {
                                            let _ = evt.set_focus(true).await;
                                        },
                                        placeholder: if line_count == 1 && line_val.is_empty() { "Start writing..." } else { "" },
                                        style: if line_val.trim_start().starts_with("#") { "" } else { "font-size: {font_size}px;" },
                                        class: "{line_cls}",
                                        oninput: move |e| {
                                            let val = e.value();
                                            if val.contains('\n') {
                                                // Multi-line paste: split into lines and convert immediately to formatted preview
                                                let pasted: Vec<String> = val
                                                    .split('\n')
                                                    .map(|s| s.trim_end_matches('\r').to_string())
                                                    .collect();
                                                let last_idx = idx + pasted.len().saturating_sub(1);
                                                mutate_body_lines(state, |ls| {
                                                    if idx < ls.len() {
                                                        ls.splice(idx..=idx, pasted);
                                                    }
                                                });
                                                editing_line.set(Some(last_idx));
                                            } else {
                                                mutate_body_lines(state, |ls| {
                                                    if idx < ls.len() {
                                                        ls[idx] = val.trim_end_matches('\r').to_string();
                                                    }
                                                });
                                            }
                                        },
                                        onblur: move |_| {
                                            if editing_line() == Some(idx) {
                                                editing_line.set(None);
                                            }
                                        },
                                        onkeydown: move |e: KeyboardEvent| {
                                            match e.key() {
                                                Key::ArrowUp if e.modifiers().alt() => {
                                                    if idx > 0 {
                                                        e.prevent_default();
                                                        mutate_body_lines(state, |ls| {
                                                            if idx < ls.len() {
                                                                ls.swap(idx, idx - 1);
                                                            }
                                                        });
                                                        editing_line.set(Some(idx - 1));
                                                    }
                                                }
                                                Key::ArrowDown if e.modifiers().alt() => {
                                                    if idx + 1 < line_count {
                                                        e.prevent_default();
                                                        mutate_body_lines(state, |ls| {
                                                            if idx + 1 < ls.len() {
                                                                ls.swap(idx, idx + 1);
                                                            }
                                                        });
                                                        editing_line.set(Some(idx + 1));
                                                    }
                                                }
                                                Key::Character(ref ch)
                                                    if (e.modifiers().ctrl() || e.modifiers().meta())
                                                        && ch == "/" =>
                                                {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            let t = ls[idx].trim();
                                                            if t.starts_with("<!--") && t.ends_with("-->") {
                                                                let inner = t
                                                                    .strip_prefix("<!--")
                                                                    .and_then(|s| s.strip_suffix("-->"))
                                                                    .unwrap_or(t)
                                                                    .trim();
                                                                ls[idx] = inner.to_string();
                                                            } else {
                                                                ls[idx] = format!("<!-- {} -->", ls[idx]);
                                                            }
                                                        }
                                                    });
                                                }
                                                Key::Character(ref ch)
                                                    if (e.modifiers().ctrl() || e.modifiers().meta())
                                                        && e.modifiers().shift()
                                                        && ch.eq_ignore_ascii_case("k") =>
                                                {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if ls.len() > 1 && idx < ls.len() {
                                                            ls.remove(idx);
                                                        } else if idx < ls.len() {
                                                            ls[idx].clear();
                                                        }
                                                    });
                                                    editing_line.set(Some(idx.min(line_count.saturating_sub(2))));
                                                }
                                                Key::Enter if e.modifiers().ctrl() || e.modifiers().meta() => {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            ls.insert(idx + 1, String::new());
                                                        }
                                                    });
                                                    editing_line.set(Some(idx + 1));
                                                }
                                                Key::ArrowUp if e.modifiers().shift() => {
                                                    if idx > 0 {
                                                        e.prevent_default();
                                                        editing_line.set(None);
                                                        selection_anchor_line.set(Some(idx));
                                                        select_line_range_js(idx - 1, idx);
                                                    }
                                                }
                                                Key::ArrowDown if e.modifiers().shift() => {
                                                    if idx + 1 < line_count {
                                                        e.prevent_default();
                                                        editing_line.set(None);
                                                        selection_anchor_line.set(Some(idx));
                                                        select_line_range_js(idx, idx + 1);
                                                    }
                                                }
                                                Key::ArrowUp => {
                                                    if idx > 0 {
                                                        e.prevent_default();
                                                        editing_line.set(Some(idx - 1));
                                                    }
                                                }
                                                Key::ArrowDown => {
                                                    if idx + 1 < line_count {
                                                        e.prevent_default();
                                                        editing_line.set(Some(idx + 1));
                                                    }
                                                }
                                                Key::Enter => {
                                                    e.prevent_default();
                                                    let move_next = mutate_body_lines(state, |ls| {
                                                        if idx >= ls.len() {
                                                            return false;
                                                        }
                                                        let current = ls[idx].clone();
                                                        let (cleared, cont_prefix) = next_list_continuation(&current);
                                                        if let Some(empty_line) = cleared {
                                                            ls[idx] = empty_line;
                                                            false
                                                        } else {
                                                            let indent_len = current.len() - current.trim_start().len();
                                                            let indent = &current[..indent_len];
                                                            let next_line = if cont_prefix.is_empty() {
                                                                String::new()
                                                            } else {
                                                                format!("{indent}{cont_prefix}")
                                                            };
                                                            ls.insert(idx + 1, next_line);
                                                            true
                                                        }
                                                    });
                                                    if move_next {
                                                        editing_line.set(Some(idx + 1));
                                                    }
                                                }
                                                Key::Backspace => {
                                                    let removed = mutate_body_lines(state, |ls| {
                                                        if idx > 0 && idx < ls.len() && ls[idx].is_empty() {
                                                            ls.remove(idx);
                                                            true
                                                        } else {
                                                            false
                                                        }
                                                    });
                                                    if removed {
                                                        e.prevent_default();
                                                        editing_line.set(Some(idx - 1));
                                                    }
                                                }
                                                Key::Tab if e.modifiers().shift() => {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            if let Some(stripped) = ls[idx].strip_prefix("  ") {
                                                                ls[idx] = stripped.to_string();
                                                            } else if let Some(stripped) = ls[idx].strip_prefix('\t') {
                                                                ls[idx] = stripped.to_string();
                                                            }
                                                        }
                                                    });
                                                }
                                                Key::Tab => {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            ls[idx] = format!("  {}", ls[idx]);
                                                        }
                                                    });
                                                }
                                                Key::Character(ref ch)
                                                    if (e.modifiers().ctrl() || e.modifiers().meta())
                                                        && ch.eq_ignore_ascii_case("d") =>
                                                {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            let dup = ls[idx].clone();
                                                            ls.insert(idx + 1, dup);
                                                        }
                                                    });
                                                    editing_line.set(Some(idx + 1));
                                                }
                                                Key::Escape => {
                                                    e.stop_propagation();
                                                    editing_line.set(None);
                                                }
                                                _ => {}
                                            }
                                        },
                                    }
                                    if show_live_preview {
                                        div { class: "mt-1 pl-2 border-l-2 border-primary/40 opacity-85 pointer-events-none",
                                            {render_notepad_markdown_line(
                                                &live_preview_line,
                                                idx,
                                                false,
                                                font_size,
                                                state,
                                            )}
                                        }
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                div {
                                    key: "view-line-{idx}",
                                    "data-line-idx": "{idx}",
                                    style: "content-visibility: auto; contain-intrinsic-size: auto 26px;",
                                    class: "group relative py-0.5 cursor-text min-h-[1.65em]",
                                    onclick: move |e| {
                                        if e.modifiers().shift() {
                                            e.prevent_default();
                                            let anchor = selection_anchor_line().unwrap_or(idx);
                                            selection_anchor_line.set(Some(anchor));
                                            select_line_range_js(anchor, idx);
                                        } else if is_plain_click(drag_origin(), &e) {
                                            selection_anchor_line.set(Some(idx));
                                            editing_line.set(Some(idx));
                                        }
                                    },
                                    if is_heading {
                                        button {
                                            r#type: "button",
                                            title: if is_heading_collapsed { "Expand section" } else { "Collapse section" },
                                            class: if is_heading_collapsed {
                                                "absolute -left-5 top-1.5 h-4 w-4 rounded inline-flex items-center justify-center text-primary opacity-90 hover:bg-accent cursor-pointer"
                                            } else {
                                                "absolute -left-5 top-1.5 h-4 w-4 rounded inline-flex items-center justify-center text-muted-foreground opacity-0 group-hover:opacity-80 hover:!opacity-100 hover:bg-accent cursor-pointer"
                                            },
                                            onclick: move |e| {
                                                e.stop_propagation();
                                                let mut set = collapsed_headings.write();
                                                if !set.remove(&idx) {
                                                    set.insert(idx);
                                                }
                                            },
                                            if is_heading_collapsed {
                                                ChevronRightIcon { size: 13 }
                                            } else {
                                                ChevronDownIcon { size: 13 }
                                            }
                                        }
                                    }
                                    {render_notepad_markdown_line(
                                        &line_val,
                                        idx,
                                        in_code_fence,
                                        font_size,
                                        state,
                                    )}
                                }
                            }
                        }
                            }
                        }
                    }
                }
            }

            // Clicking below the last line focuses/appends a line like Notepad
            div {
                class: "flex-1 min-h-[240px] cursor-text",
                onclick: move |_| {
                    let target_idx = mutate_body_lines(state, |ls| {
                        if ls.last().is_some_and(|l| l.is_empty()) {
                            ls.len() - 1
                        } else {
                            ls.push(String::new());
                            ls.len() - 1
                        }
                    });
                    editing_line.set(Some(target_idx));
                },
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum YamlPropValue {
    Text(String),
    List(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct YamlProp {
    key: String,
    value: YamlPropValue,
}

const COMMON_PROPERTY_KEYS: &[&str] = &[
    "tags",
    "aliases",
    "title",
    "status",
    "type",
    "created",
    "updated",
    "author",
    "category",
    "source",
    "summary",
    "section",
    "module",
];

fn is_list_property_key(key: &str) -> bool {
    matches!(key.trim().to_ascii_lowercase().as_str(), "tags" | "aliases")
}

fn parse_frontmatter_props(fm_raw: &str) -> Vec<YamlProp> {
    let mut props: Vec<YamlProp> = Vec::new();
    let trimmed_fm = fm_raw.trim();
    if trimmed_fm.is_empty() {
        return props;
    }
    let inner = trimmed_fm
        .strip_prefix("---")
        .unwrap_or(trimmed_fm)
        .strip_suffix("---")
        .unwrap_or(trimmed_fm);

    let mut current_idx: Option<usize> = None;
    for raw_line in inner.lines() {
        let t = raw_line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(item) = t.strip_prefix("- ") {
            if let Some(idx) = current_idx {
                let val = item.trim().trim_matches(&['"', '\''][..]).to_string();
                match &mut props[idx].value {
                    YamlPropValue::List(items) => {
                        if !val.is_empty() {
                            items.push(val);
                        }
                    }
                    YamlPropValue::Text(prev) => {
                        let mut items = Vec::new();
                        if !prev.is_empty() {
                            items.push(std::mem::take(prev));
                        }
                        if !val.is_empty() {
                            items.push(val);
                        }
                        props[idx].value = YamlPropValue::List(items);
                    }
                }
            }
            continue;
        }
        if let Some((k, rest)) = t.split_once(':') {
            let key = k.trim().to_string();
            if key.is_empty() {
                current_idx = None;
                continue;
            }
            let val_part = rest.trim();
            let value = if (val_part.starts_with('[') && val_part.ends_with(']'))
                || (val_part.is_empty() && is_list_property_key(&key))
                || is_list_property_key(&key)
            {
                let inner_list = val_part.trim_matches(&['[', ']'][..]);
                let items: Vec<String> = inner_list
                    .split(',')
                    .map(|p| {
                        let s = p.trim().trim_matches(&['"', '\''][..]);
                        if key.eq_ignore_ascii_case("tags") {
                            s.trim_start_matches('#').to_string()
                        } else {
                            s.to_string()
                        }
                    })
                    .filter(|s| !s.is_empty())
                    .collect();
                YamlPropValue::List(items)
            } else {
                YamlPropValue::Text(val_part.trim_matches(&['"', '\''][..]).to_string())
            };
            props.push(YamlProp { key, value });
            current_idx = Some(props.len() - 1);
        }
    }
    props
}

fn serialize_frontmatter_props(props: &[YamlProp], body: &str) -> String {
    if props.is_empty() {
        return body.to_string();
    }
    let mut out = String::from("---\n");
    for prop in props {
        match &prop.value {
            YamlPropValue::List(items) => {
                if items.is_empty() {
                    out.push_str(&format!("{}: []\n", prop.key));
                } else {
                    out.push_str(&format!("{}:\n", prop.key));
                    for item in items {
                        out.push_str(&format!("  - {item}\n"));
                    }
                }
            }
            YamlPropValue::Text(val) => {
                if val.is_empty() {
                    out.push_str(&format!("{}:\n", prop.key));
                } else {
                    out.push_str(&format!("{}: {val}\n", prop.key));
                }
            }
        }
    }
    out.push_str("---\n");
    out.push_str(body);
    out
}

#[component]
fn NotePropertiesPanel(fm_raw: String, tags: Vec<String>, body: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mut collapsed = use_signal(|| false);
    let mut adding_prop = use_signal(|| false);
    let mut new_prop_key = use_signal(String::new);
    let mut active_list_add = use_signal(|| Option::<String>::None);
    let mut list_item_draft = use_signal(String::new);
    let mut last_prop_trigger = use_signal(|| (state.trigger_add_property)());
    let cur_prop_trigger = (state.trigger_add_property)();
    if cur_prop_trigger != last_prop_trigger() {
        last_prop_trigger.set(cur_prop_trigger);
        collapsed.set(false);
        adding_prop.set(true);
    }

    let mut props = parse_frontmatter_props(&fm_raw);
    if !tags.is_empty() && !props.iter().any(|p| p.key.eq_ignore_ascii_case("tags")) {
        props.push(YamlProp {
            key: "tags".to_string(),
            value: YamlPropValue::List(tags),
        });
    }

    let existing_keys: std::collections::HashSet<String> =
        props.iter().map(|p| p.key.to_ascii_lowercase()).collect();
    let key_query = new_prop_key().trim().to_ascii_lowercase();
    let suggestions: Vec<&'static str> = COMMON_PROPERTY_KEYS
        .iter()
        .copied()
        .filter(|k| {
            !existing_keys.contains(&k.to_ascii_lowercase())
                && (key_query.is_empty() || k.contains(&key_query))
        })
        .collect();

    let props_for_add = props.clone();
    let body_for_add = body.clone();
    let commit_new_prop = move |raw_key: String| {
        let key = raw_key.trim().replace(' ', "_");
        if !key.is_empty()
            && !props_for_add
                .iter()
                .any(|p| p.key.eq_ignore_ascii_case(&key))
        {
            let mut next = props_for_add.clone();
            let value = if is_list_property_key(&key) {
                YamlPropValue::List(Vec::new())
            } else {
                YamlPropValue::Text(String::new())
            };
            next.push(YamlProp { key, value });
            state.active_note_content.set(serialize_frontmatter_props(&next, &body_for_add));
            state.is_dirty.set(true);
        }
        adding_prop.set(false);
        new_prop_key.set(String::new());
    };

    rsx! {
        div { class: "pb-3 mb-3 border-b border-border/50 text-xs select-none",
            button {
                r#type: "button",
                class: "flex items-center gap-1 text-[12px] font-semibold text-foreground/90 hover:text-foreground mb-1.5 cursor-pointer",
                onclick: move |_| collapsed.set(!collapsed()),
                if collapsed() {
                    ChevronRightIcon { size: 13, class: "text-muted-foreground" }
                } else {
                    ChevronDownIcon { size: 13, class: "text-muted-foreground" }
                }
                "Properties"
                if !props.is_empty() {
                    span { class: "ml-1 text-[10px] font-normal text-muted-foreground",
                        "({props.len()})"
                    }
                }
            }

            if !collapsed() {
                div { class: "space-y-1",
                    for (idx, prop) in props.iter().enumerate() {
                        {
                            let key_name = prop.key.clone();
                            let is_tags = key_name.eq_ignore_ascii_case("tags");
                            let is_aliases = key_name.eq_ignore_ascii_case("aliases");
                            let props_del = props.clone();
                            let body_del = body.clone();
                            rsx! {
                                div {
                                    key: "prop-{key_name}",
                                    class: "group flex items-start gap-2 rounded-md px-1.5 py-1 hover:bg-muted/35 transition-colors",
                                    // Left column: icon + key name
                                    div { class: "w-32 shrink-0 flex items-center gap-1.5 text-muted-foreground pt-0.5",
                                        if is_tags {
                                            TagIcon { size: 13, class: "shrink-0 opacity-75" }
                                        } else if is_aliases {
                                            ArrowRightIcon { size: 13, class: "shrink-0 opacity-75" }
                                        } else {
                                            ListTreeIcon { size: 13, class: "shrink-0 opacity-75" }
                                        }
                                        span { class: "truncate text-[12px]", "{key_name}" }
                                        button {
                                            r#type: "button",
                                            title: "Remove property",
                                            class: "ml-auto opacity-0 group-hover:opacity-70 hover:!opacity-100 hover:text-destructive cursor-pointer",
                                            onclick: move |_| {
                                                let mut next = props_del.clone();
                                                if idx < next.len() {
                                                    next.remove(idx);
                                                }
                                                state.active_note_content.set(serialize_frontmatter_props(&next, &body_del));
                                                state.is_dirty.set(true);
                                            },
                                            CloseIcon { size: 11 }
                                        }
                                    }

                                    // Right column: value editor (chips or text)
                                    div { class: "flex-1 min-w-0",
                                        match &prop.value {
                                            YamlPropValue::List(items) => {
                                                let key_for_add = key_name.clone();
                                                let is_adding_here = active_list_add().as_deref() == Some(key_name.as_str());
                                                let props_list_add = props.clone();
                                                let body_list_add = body.clone();
                                                rsx! {
                                                    div { class: "flex flex-wrap items-center gap-1.5",
                                                        for (item_idx, item) in items.iter().enumerate() {
                                                            {
                                                                let item_display = item.clone();
                                                                let item_search = item.clone();
                                                                let props_rem = props.clone();
                                                                let body_rem = body.clone();
                                                                let pill_class = if is_tags {
                                                                    "inline-flex items-center gap-1 rounded-full bg-primary/15 px-2.5 py-0.5 text-[11px] font-medium text-primary"
                                                                } else {
                                                                    "inline-flex items-center gap-1 rounded-md bg-muted/70 px-2 py-0.5 text-[11px] text-foreground"
                                                                };
                                                                rsx! {
                                                                    span { class: "{pill_class}",
                                                                        if is_tags {
                                                                            button {
                                                                                r#type: "button",
                                                                                class: "hover:underline cursor-pointer",
                                                                                onclick: move |_| {
                                                                                    state.search_query.set(format!("#{item_search}"));
                                                                                    state.left_sidebar_open.set(true);
                                                                                    state.left_panel.set(LeftPanel::Search);
                                                                                },
                                                                                "{item_display}"
                                                                            }
                                                                        } else {
                                                                            span { "{item_display}" }
                                                                        }
                                                                        button {
                                                                            r#type: "button",
                                                                            title: "Remove",
                                                                            class: "opacity-60 hover:opacity-100 hover:text-destructive cursor-pointer",
                                                                            onclick: move |_| {
                                                                                let mut next = props_rem.clone();
                                                                                if let Some(YamlProp { value: YamlPropValue::List(ref mut list), .. }) = next.get_mut(idx) {
                                                                                    if item_idx < list.len() {
                                                                                        list.remove(item_idx);
                                                                                    }
                                                                                }
                                                                                state.active_note_content.set(serialize_frontmatter_props(&next, &body_rem));
                                                                                state.is_dirty.set(true);
                                                                            },
                                                                            CloseIcon { size: 10 }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }

                                                        if is_adding_here {
                                                            input {
                                                                r#type: "text",
                                                                placeholder: if is_tags { "tag" } else { "value" },
                                                                autofocus: true,
                                                                onmounted: move |evt| async move {
                                                                    let _ = evt.set_focus(true).await;
                                                                },
                                                                class: "h-5 w-28 rounded-full border border-border bg-background px-2 text-[11px] text-foreground outline-none focus:ring-1 focus:ring-primary",
                                                                value: "{list_item_draft}",
                                                                oninput: move |e| list_item_draft.set(e.value()),
                                                                onblur: move |_| {
                                                                    active_list_add.set(None);
                                                                    list_item_draft.set(String::new());
                                                                },
                                                                onkeydown: move |e: KeyboardEvent| {
                                                                    if e.key() == Key::Enter {
                                                                        let raw_val = list_item_draft().trim().to_string();
                                                                        let clean = if is_tags {
                                                                            raw_val.trim_start_matches('#').to_string()
                                                                        } else {
                                                                            raw_val
                                                                        };
                                                                        if !clean.is_empty() {
                                                                            let mut next = props_list_add.clone();
                                                                            if let Some(YamlProp { value: YamlPropValue::List(ref mut list), .. }) = next.get_mut(idx) {
                                                                                if !list.contains(&clean) {
                                                                                    list.push(clean);
                                                                                }
                                                                            }
                                                                            state.active_note_content.set(serialize_frontmatter_props(&next, &body_list_add));
                                                                            state.is_dirty.set(true);
                                                                        }
                                                                        active_list_add.set(None);
                                                                        list_item_draft.set(String::new());
                                                                    } else if e.key() == Key::Escape {
                                                                        active_list_add.set(None);
                                                                        list_item_draft.set(String::new());
                                                                    }
                                                                },
                                                            }
                                                        } else {
                                                            button {
                                                                r#type: "button",
                                                                class: "inline-flex items-center gap-0.5 rounded-full px-1.5 py-0.5 text-[11px] text-muted-foreground hover:text-foreground hover:bg-muted/60 cursor-pointer",
                                                                onclick: move |_| {
                                                                    list_item_draft.set(String::new());
                                                                    active_list_add.set(Some(key_for_add.clone()));
                                                                },
                                                                PlusIcon { size: 10 }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            YamlPropValue::Text(val) => {
                                                let props_txt = props.clone();
                                                let body_txt = body.clone();
                                                rsx! {
                                                    input {
                                                        r#type: "text",
                                                        value: "{val}",
                                                        placeholder: "Empty",
                                                        class: "w-full bg-transparent text-[12px] text-foreground placeholder:text-muted-foreground/50 outline-none rounded px-1 py-0.5 focus:bg-background/80 focus:ring-1 focus:ring-primary/50",
                                                        oninput: move |e| {
                                                            let mut next = props_txt.clone();
                                                            if let Some(p) = next.get_mut(idx) {
                                                                p.value = YamlPropValue::Text(e.value());
                                                            }
                                                            state.active_note_content.set(serialize_frontmatter_props(&next, &body_txt));
                                                            state.is_dirty.set(true);
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // + Add property row with searchable dropdown
                    if adding_prop() {
                        div { class: "relative mt-1",
                            div { class: "flex items-center rounded-md border border-primary/60 bg-background overflow-hidden",
                                div { class: "w-36 shrink-0 flex items-center gap-1.5 bg-muted/40 px-2 py-1 border-r border-border",
                                    ListTreeIcon { size: 12, class: "text-muted-foreground shrink-0" }
                                    input {
                                        r#type: "text",
                                        placeholder: "property_name",
                                        autofocus: true,
                                        onmounted: move |evt| async move {
                                            let _ = evt.set_focus(true).await;
                                        },
                                        value: "{new_prop_key}",
                                        class: "w-full bg-transparent text-[12px] text-foreground outline-none",
                                        oninput: move |e| new_prop_key.set(e.value()),
                                        onkeydown: {
                                            let mut commit = commit_new_prop.clone();
                                            move |e: KeyboardEvent| {
                                                if e.key() == Key::Enter {
                                                    commit(new_prop_key());
                                                } else if e.key() == Key::Escape {
                                                    adding_prop.set(false);
                                                    new_prop_key.set(String::new());
                                                }
                                            }
                                        },
                                    }
                                }
                                div { class: "flex-1 px-2.5 py-1 text-[12px] text-muted-foreground/60 flex items-center justify-between",
                                    span { "Empty" }
                                    button {
                                        r#type: "button",
                                        class: "text-muted-foreground hover:text-foreground cursor-pointer",
                                        onclick: move |_| {
                                            adding_prop.set(false);
                                            new_prop_key.set(String::new());
                                        },
                                        CloseIcon { size: 11 }
                                    }
                                }
                            }

                            if !suggestions.is_empty() {
                                div { class: "absolute left-0 top-full mt-1 z-30 w-52 max-h-52 overflow-y-auto rounded-lg border border-border bg-popover p-1 shadow-lg",
                                    for sug in suggestions {
                                        {
                                            let sug_owned = sug.to_string();
                                            let mut commit = commit_new_prop.clone();
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center gap-2 rounded-md px-2 py-1.5 text-left text-[12px] text-foreground hover:bg-accent cursor-pointer",
                                                    onclick: move |_| commit(sug_owned.clone()),
                                                    ListTreeIcon { size: 12, class: "text-muted-foreground shrink-0" }
                                                    span { "{sug}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        button {
                            r#type: "button",
                            class: "mt-1 inline-flex items-center gap-1.5 rounded-md px-1.5 py-1 text-[12px] text-muted-foreground hover:text-foreground hover:bg-muted/40 transition-colors cursor-pointer",
                            onclick: move |_| adding_prop.set(true),
                            PlusIcon { size: 12 }
                            "Add property"
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone)]
enum MathNode {
    Var(String),
    Text(String),
    Sup(Vec<MathNode>),
    Sub(Vec<MathNode>),
    Frac(Vec<MathNode>, Vec<MathNode>),
    Sqrt(Vec<MathNode>),
}

fn read_math_group(chars: &[char], idx: &mut usize) -> Vec<MathNode> {
    while *idx < chars.len() && chars[*idx].is_whitespace() {
        *idx += 1;
    }
    if *idx >= chars.len() {
        return Vec::new();
    }
    if chars[*idx] == '{' {
        *idx += 1;
        let mut depth = 1usize;
        let start = *idx;
        while *idx < chars.len() && depth > 0 {
            if chars[*idx] == '{' {
                depth += 1;
            } else if chars[*idx] == '}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            *idx += 1;
        }
        let inner: String = chars[start..*idx].iter().collect();
        if *idx < chars.len() && chars[*idx] == '}' {
            *idx += 1;
        }
        parse_math_nodes(&inner)
    } else if chars[*idx] == '\\' {
        let mut cmd = String::new();
        *idx += 1;
        while *idx < chars.len() && chars[*idx].is_ascii_alphabetic() {
            cmd.push(chars[*idx]);
            *idx += 1;
        }
        vec![MathNode::Text(latex_symbol(&cmd).to_string())]
    } else {
        let ch = chars[*idx];
        *idx += 1;
        if ch.is_ascii_alphabetic() {
            vec![MathNode::Var(ch.to_string())]
        } else {
            vec![MathNode::Text(ch.to_string())]
        }
    }
}

fn latex_symbol(cmd: &str) -> &str {
    match cmd {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" | "varepsilon" => "ε",
        "theta" => "θ",
        "lambda" => "λ",
        "mu" => "μ",
        "pi" => "π",
        "sigma" => "σ",
        "phi" => "φ",
        "omega" => "ω",
        "Delta" => "Δ",
        "Sigma" | "sum" => "∑",
        "prod" => "∏",
        "int" => "∫",
        "infty" => "∞",
        "pm" => "±",
        "mp" => "∓",
        "times" => "×",
        "div" => "÷",
        "cdot" => "·",
        "le" | "leq" => "≤",
        "ge" | "geq" => "≥",
        "neq" | "ne" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "to" | "rightarrow" => "→",
        "leftarrow" => "←",
        "Rightarrow" => "⇒",
        "forall" => "∀",
        "exists" => "∃",
        "in" => "∈",
        "notin" => "∉",
        "subset" => "⊂",
        "cup" => "∪",
        "cap" => "∩",
        "partial" => "∂",
        "nabla" => "∇",
        _ => cmd,
    }
}

fn parse_math_nodes(expr: &str) -> Vec<MathNode> {
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '\\' {
            i += 1;
            let mut cmd = String::new();
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                cmd.push(chars[i]);
                i += 1;
            }
            if cmd == "frac" {
                let num = read_math_group(&chars, &mut i);
                let den = read_math_group(&chars, &mut i);
                out.push(MathNode::Frac(num, den));
            } else if cmd == "sqrt" {
                let inner = read_math_group(&chars, &mut i);
                out.push(MathNode::Sqrt(inner));
            } else if !cmd.is_empty() {
                out.push(MathNode::Text(latex_symbol(&cmd).to_string()));
            }
            continue;
        }
        if ch == '^' {
            i += 1;
            let grp = read_math_group(&chars, &mut i);
            out.push(MathNode::Sup(grp));
            continue;
        }
        if ch == '_' {
            i += 1;
            let grp = read_math_group(&chars, &mut i);
            out.push(MathNode::Sub(grp));
            continue;
        }
        if ch.is_ascii_alphabetic() {
            out.push(MathNode::Var(ch.to_string()));
            i += 1;
            continue;
        }
        if matches!(ch, '+' | '-' | '=' | '<' | '>') {
            out.push(MathNode::Text(format!(" {ch} ")));
            i += 1;
            continue;
        }
        let mut num_or_punct = String::new();
        while i < chars.len()
            && !chars[i].is_whitespace()
            && !chars[i].is_ascii_alphabetic()
            && !matches!(chars[i], '\\' | '^' | '_' | '+' | '-' | '=' | '<' | '>')
        {
            num_or_punct.push(chars[i]);
            i += 1;
        }
        out.push(MathNode::Text(num_or_punct));
    }
    out
}

fn render_math_nodes(nodes: Vec<MathNode>) -> Element {
    rsx! {
        for node in nodes {
            match node {
                MathNode::Var(v) => rsx! { span { class: "italic", "{v}" } },
                MathNode::Text(t) => rsx! { span { "{t}" } },
                MathNode::Sup(inner) => rsx! {
                    sup { class: "text-[0.7em] leading-none ml-0.5 align-super",
                        {render_math_nodes(inner)}
                    }
                },
                MathNode::Sub(inner) => rsx! {
                    sub { class: "text-[0.7em] leading-none ml-0.5 align-sub",
                        {render_math_nodes(inner)}
                    }
                },
                MathNode::Frac(num, den) => rsx! {
                    span { class: "inline-flex flex-col items-center justify-center align-middle mx-1 text-[0.85em] leading-tight",
                        span { class: "px-1 border-b border-current pb-0.5",
                            {render_math_nodes(num)}
                        }
                        span { class: "px-1 pt-0.5",
                            {render_math_nodes(den)}
                        }
                    }
                },
                MathNode::Sqrt(inner) => rsx! {
                    span { class: "inline-flex items-center mx-0.5",
                        span { class: "mr-0.5", "√" }
                        span { class: "border-t border-current px-0.5",
                            {render_math_nodes(inner)}
                        }
                    }
                },
            }
        }
    }
}

fn render_latex_math(expr: &str) -> Element {
    let nodes = parse_math_nodes(expr);
    render_math_nodes(nodes)
}

fn render_nested_markdown_lines(
    lines: &[String],
    font_size: u32,
    state: WorkspaceState,
) -> Element {
    let segments = group_markdown_lines(lines, None);
    rsx! {
        for seg in segments {
            match seg {
                NotepadSegment::Table { headers, rows, .. } => rsx! {
                    div { class: "my-1.5 overflow-x-auto",
                        table { class: "w-full text-left border-collapse text-xs",
                            thead {
                                tr { class: "border-b border-border",
                                    for cell in headers {
                                        th { class: "py-1.5 pr-4 font-semibold text-foreground",
                                            {render_inline_spans(&cell, state)}
                                        }
                                    }
                                }
                            }
                            tbody { class: "divide-y divide-border/60",
                                for (_, row) in rows {
                                    tr {
                                        for cell in row {
                                            td { class: "py-1.5 pr-4 text-foreground/90",
                                                {render_inline_spans(&cell, state)}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                NotepadSegment::CodeBlock { language, code, .. } => {
                    if language
                        .as_deref()
                        .is_some_and(|l| l.eq_ignore_ascii_case("mermaid"))
                    {
                        rsx! { MermaidDiagramCard { code } }
                    } else {
                        rsx! {
                            div { class: "my-1.5 rounded-md border border-border bg-muted/50 overflow-hidden",
                                if let Some(lang) = language {
                                    div { class: "px-3 py-1 border-b border-border text-[10px] uppercase tracking-wider text-muted-foreground font-mono",
                                        "{lang}"
                                    }
                                }
                                pre { class: "p-3 text-xs font-mono overflow-x-auto text-foreground",
                                    "{code}"
                                }
                            }
                        }
                    }
                }
                NotepadSegment::MathBlock { expr, .. } => rsx! {
                    div { class: "my-2 py-1 text-center font-serif text-base text-foreground",
                        span { class: "inline-flex items-baseline justify-center gap-0.5",
                            {render_latex_math(&expr)}
                        }
                    }
                },
                NotepadSegment::Callout { kind, title, body, .. } => {
                    let (box_cls, title_cls) = callout_style(&kind);
                    rsx! {
                        div { class: "my-1.5 rounded-lg border-l-4 px-3 py-2 space-y-1 {box_cls}",
                            div { class: "flex items-center gap-2 text-xs font-semibold uppercase tracking-wide {title_cls}",
                                InfoIcon { size: 13 }
                                span { "{title}" }
                            }
                            if !body.is_empty() {
                                div { class: "text-sm leading-relaxed text-foreground/90 whitespace-pre-wrap",
                                    "{body}"
                                }
                            }
                        }
                    }
                }
                NotepadSegment::Blockquote { body_lines, .. } => rsx! {
                    blockquote { class: "my-1.5 border-l-2 border-primary/50 pl-3 space-y-1",
                        {render_nested_markdown_lines(&body_lines, font_size, state)}
                    }
                },
                NotepadSegment::HtmlBlock { html, .. } => {
                    if html.is_empty() {
                        rsx! {}
                    } else {
                        let safe = sanitize_html_fragment(&html);
                        rsx! {
                            div {
                                class: "my-1 text-sm text-foreground/90",
                                dangerous_inner_html: "{safe}"
                            }
                        }
                    }
                }
                NotepadSegment::Line(idx) => {
                    let l = &lines[idx];
                    if l.trim().is_empty() {
                        rsx! { div { class: "h-2" } }
                    } else {
                        render_notepad_markdown_line(l, idx, false, font_size, state)
                    }
                }
            }
        }
    }
}

fn extract_block_html_tag(trimmed: &str) -> Option<String> {
    let rest = trimmed.strip_prefix('<')?;
    if rest.starts_with('/') || rest.starts_with('!') || rest.starts_with('?') {
        return None;
    }
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    if matches!(
        name.as_str(),
        "div" | "details" | "summary" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
            | "table" | "thead" | "tbody" | "tr" | "ul" | "ol" | "li" | "dl" | "dt" | "dd"
            | "blockquote" | "figure" | "figcaption" | "center" | "section" | "article"
            | "header" | "footer" | "aside" | "pre" | "hr" | "br" | "img"
    ) {
        Some(name)
    } else {
        None
    }
}

fn sanitize_html_fragment(raw: &str) -> String {
    let mut out = raw.to_string();
    loop {
        let low = out.to_ascii_lowercase();
        let Some(start) = low.find("<script") else {
            break;
        };
        let end = low[start..]
            .find("</script>")
            .map(|rel| start + rel + 9)
            .unwrap_or(out.len());
        out.replace_range(start..end, "");
    }
    out
}

fn select_line_range_js(a: usize, b: usize) {
    let lo = a.min(b);
    let hi = a.max(b);
    let _ = document::eval(&format!(
        r#"requestAnimationFrame(() => {{
            const noteEl = document.querySelector('[data-print-note="true"]');
            const sel = window.getSelection && window.getSelection();
            if (!noteEl || !sel) return;
            const els = Array.from(noteEl.querySelectorAll('[data-line-idx]'));
            let startEl = null;
            let endEl = null;
            for (const el of els) {{
                const idx = parseInt(el.getAttribute('data-line-idx'), 10);
                if (idx >= {lo} && startEl === null) startEl = el;
                if (idx <= {hi}) endEl = el;
            }}
            if (startEl && endEl) {{
                const r = document.createRange();
                r.setStartBefore(startEl);
                r.setEndAfter(endEl);
                sel.removeAllRanges();
                sel.addRange(r);
            }}
        }});"#
    ));
}

fn is_plain_click(origin: Option<(f64, f64)>, e: &MouseEvent) -> bool {
    let Some((ox, oy)) = origin else {
        return true;
    };
    let c = e.client_coordinates();
    let dx = c.x - ox;
    let dy = c.y - oy;
    (dx * dx + dy * dy) < 25.0
}

fn render_notepad_markdown_line(
    line: &str,
    idx: usize,
    in_code_fence: bool,
    font_size: u32,
    state: WorkspaceState,
) -> Element {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return rsx! { div { class: "h-6" } };
    }

    if in_code_fence {
        if trimmed.starts_with("```") {
            let lang = trimmed.trim_start_matches('`').trim();
            return rsx! {
                div { class: "text-[10px] font-mono uppercase tracking-wider text-muted-foreground/70 bg-muted/40 px-2 py-0.5 rounded",
                    if lang.is_empty() { "code" } else { "{lang}" }
                }
            };
        }
        return rsx! {
            pre { class: "font-mono text-xs bg-muted/40 px-3 py-0.5 text-foreground/90 overflow-x-auto",
                "{line}"
            }
        };
    }

    if trimmed == "---" || trimmed == "***" || trimmed == "___" {
        return rsx! { Separator { class: "my-2" } };
    }

    // Footnote definition: `[^id]: text`
    if let Some(after) = trimmed.strip_prefix("[^") {
        if let Some((id, rest)) = after.split_once("]:") {
            let id = id.trim();
            let body = rest.trim();
            if !id.is_empty() {
                let spans = parse_inline_line(body)
                    .unwrap_or_else(|| vec![InlineSpan::Text(body.to_string())]);
                return rsx! {
                    div { class: "flex items-start gap-2 text-xs text-muted-foreground border-l-2 border-border pl-2.5 py-0.5",
                        span { class: "font-mono text-primary shrink-0", "[^{id}]:" }
                        span { {render_inline_spans(&spans, state)} }
                    }
                };
            }
        }
    }

    // Definition list description: `: definition`
    if let Some(def) = trimmed.strip_prefix(": ") {
        let spans =
            parse_inline_line(def).unwrap_or_else(|| vec![InlineSpan::Text(def.to_string())]);
        return rsx! {
            div {
                style: "font-size: {font_size}px;",
                class: "pl-6 text-foreground/90 border-l border-border/60 ml-2",
                {render_inline_spans(&spans, state)}
            }
        };
    }

    if let Some(h) = trimmed
        .strip_prefix("###### ")
        .or_else(|| trimmed.strip_prefix("##### "))
        .or_else(|| trimmed.strip_prefix("#### "))
    {
        return rsx! { h4 { class: "text-base font-semibold text-foreground/90 mt-2.5", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("### ") {
        return rsx! { h3 { class: "text-lg font-semibold text-foreground mt-3.5 mb-0.5", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("## ") {
        return rsx! { h2 { class: "text-xl font-semibold tracking-tight text-foreground mt-4 mb-1.5 pb-1 border-b border-border/45", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("# ") {
        return rsx! { h1 { class: "text-2xl font-bold tracking-tight text-foreground mt-5 mb-2 pb-1.5 border-b border-border/60", "{h}" } };
    }

    if let Some(q) = trimmed.strip_prefix("> ") {
        if let Some(after_open) = q.trim().strip_prefix("[!") {
            if let Some(close_idx) = after_open.find(']') {
                let kind = after_open[..close_idx].trim().to_ascii_uppercase();
                let rest = after_open[close_idx + 1..].trim();
                let title = if rest.is_empty() { kind.clone() } else { rest.to_string() };
                let (box_cls, title_cls) = callout_style(&kind);
                return rsx! {
                    div { class: "rounded-md border-l-4 px-3 py-1.5 flex items-center gap-2 text-xs font-semibold {box_cls} {title_cls}",
                        InfoIcon { size: 14 }
                        span { "{title}" }
                    }
                };
            }
        }
        let spans = parse_inline_line(q).unwrap_or_else(|| vec![InlineSpan::Text(q.to_string())]);
        return rsx! {
            blockquote { class: "border-l-2 border-primary/60 pl-3 italic text-muted-foreground",
                style: "font-size: {font_size}px;",
                {render_inline_spans(&spans, state)}
            }
        };
    }

    let indent_len = line.len() - line.trim_start().len();
    let indent_px = (indent_len / 2) * 16;
    let trimmed_start = &line[indent_len..];

    for (prefix, checked) in [
        ("- [ ] ", false),
        ("* [ ] ", false),
        ("- [x] ", true),
        ("- [X] ", true),
        ("* [x] ", true),
        ("* [X] ", true),
    ] {
        if let Some(rest) = trimmed_start.strip_prefix(prefix) {
            let spans = parse_inline_line(rest)
                .unwrap_or_else(|| vec![InlineSpan::Text(rest.to_string())]);
            let bullet = &prefix[..2];
            return rsx! {
                div {
                    style: "padding-left: {indent_px}px; font-size: {font_size}px;",
                    class: "flex items-start gap-2 leading-relaxed",
                    button {
                        r#type: "button",
                        class: if checked { "text-primary mt-1 cursor-pointer" } else { "text-muted-foreground hover:text-foreground mt-1 cursor-pointer" },
                        onclick: move |e| {
                            e.stop_propagation();
                            mutate_body_lines(state, |ls| {
                                if idx < ls.len() {
                                    let new_marker = if checked { "[ ] " } else { "[x] " };
                                    let indent = &ls[idx][..indent_len];
                                    let body_part = &ls[idx][indent_len + 6..];
                                    ls[idx] = format!("{indent}{bullet}{new_marker}{body_part}");
                                }
                            });
                        },
                        if checked {
                            SquareCheckIcon { size: 15 }
                        } else {
                            SquareIcon { size: 15 }
                        }
                    }
                    span {
                        class: if checked { "line-through text-muted-foreground" } else { "text-foreground/90" },
                        {render_inline_spans(&spans, state)}
                    }
                }
            };
        }
    }

    if let Some(rest) = trimmed_start
        .strip_prefix("- ")
        .or_else(|| trimmed_start.strip_prefix("* "))
    {
        let spans =
            parse_inline_line(rest).unwrap_or_else(|| vec![InlineSpan::Text(rest.to_string())]);
        return rsx! {
            div {
                style: "padding-left: {indent_px}px; font-size: {font_size}px;",
                class: "flex items-start gap-2 leading-relaxed text-foreground/90",
                span { class: "text-muted-foreground mt-0.5", "•" }
                span { {render_inline_spans(&spans, state)} }
            }
        };
    }

    if let Some((num_str, rest)) = trimmed_start.split_once(". ") {
        if !num_str.is_empty() && num_str.bytes().all(|b| b.is_ascii_digit()) {
            let spans = parse_inline_line(rest)
                .unwrap_or_else(|| vec![InlineSpan::Text(rest.to_string())]);
            return rsx! {
                div {
                    style: "padding-left: {indent_px}px; font-size: {font_size}px;",
                    class: "flex items-start gap-2 leading-relaxed text-foreground/90",
                    span { class: "text-muted-foreground font-mono text-xs mt-1", "{num_str}." }
                    span { {render_inline_spans(&spans, state)} }
                }
            };
        }
    }

    let spans = parse_inline_line(line).unwrap_or_else(|| vec![InlineSpan::Text(line.to_string())]);
    let canvas_links = collect_canvas_wikilinks(&spans, &state);
    let schema_links = collect_schema_wikilinks(&spans, &state);
    rsx! {
        div { class: "space-y-2",
            div {
                style: "font-size: {font_size}px;",
                class: "leading-relaxed text-foreground/90",
                {render_inline_spans(&spans, state)}
            }
            for target in canvas_links {
                CanvasEmbedFrame { target }
            }
            for target in schema_links {
                SchemaEmbedCard { target }
            }
        }
    }
}

fn collect_schema_wikilinks(spans: &[InlineSpan], state: &WorkspaceState) -> Vec<String> {
    let mut out = Vec::new();
    for span in spans {
        if let InlineSpan::WikiLink(target) = span {
            if (WorkspaceState::is_schema_link(target)
                || state.resolve_database_link(target).is_some())
                && !out.contains(target)
            {
                out.push(target.clone());
            }
        }
    }
    out
}

fn collect_canvas_wikilinks(spans: &[InlineSpan], state: &WorkspaceState) -> Vec<String> {
    let mut out = Vec::new();
    for span in spans {
        if let InlineSpan::WikiLink(target) = span {
            if state.resolve_canvas_link(target).is_some() && !out.contains(target) {
                out.push(target.clone());
            }
        }
    }
    out
}

fn find_canvas_fragment_node<'a>(doc: &'a CanvasDocument, frag: &str) -> Option<&'a CanvasNode> {
    let f_lower = frag.trim().to_ascii_lowercase();
    if f_lower.is_empty() {
        return None;
    }
    doc.nodes
        .iter()
        .find(|n| n.id == frag || n.id.eq_ignore_ascii_case(frag))
        .or_else(|| {
            doc.nodes.iter().find(|n| {
                let title = n.title_or_text().trim();
                !title.is_empty() && title.eq_ignore_ascii_case(frag.trim())
            })
        })
        .or_else(|| {
            doc.nodes.iter().find(|n| {
                let first_line = n.title_or_text().lines().next().unwrap_or("").trim();
                !first_line.is_empty() && first_line.eq_ignore_ascii_case(frag.trim())
            })
        })
        .or_else(|| {
            doc.nodes.iter().find(|n| {
                let title = n.title_or_text().to_ascii_lowercase();
                !title.is_empty() && title.contains(&f_lower)
            })
        })
}

fn rects_intersect(a: Rect, b: Rect) -> bool {
    a.x <= b.x + b.w && a.x + a.w >= b.x && a.y <= b.y + b.h && a.y + a.h >= b.y
}

#[component]
fn CanvasEmbedFrame(target: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let parsed_dims = parse_embed_dimensions(&target);
    let initial_height = parsed_dims.map(|(_, h)| h).unwrap_or(320.0);
    let mut frame_height = use_signal(move || initial_height);
    let mut resizing = use_signal(|| false);
    let mut drag_start_y = use_signal(|| 0.0_f64);
    let mut drag_start_h = use_signal(move || initial_height);

    use_effect(use_reactive!(|initial_height| {
        frame_height.set(initial_height);
    }));

    let doc_memo = use_memo(use_reactive!(|target| {
        let (rel_path, fragment_opt) = state.resolve_canvas_link(&target)?;
        let info = (state.vault)()?;
        let full_path = info.root_path.join(&rel_path);
        let raw = std::fs::read_to_string(&full_path).ok()?;
        let doc = CanvasDocument::from_json(&raw);
        let canvas_name = rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Canvas")
            .to_string();
        Some((canvas_name, fragment_opt, doc))
    }));
    let Some((canvas_name, fragment_opt, doc)) = doc_memo() else {
        return rsx! {};
    };
    let dark = (state.dark_mode)();

    // Determine which nodes to include in this frame.
    let mut selected_nodes: Vec<&CanvasNode> = Vec::new();
    let mut frame_bounds: Option<Rect> = None;

    if let Some(frag) = fragment_opt.as_deref() {
        if let Some(target_node) = find_canvas_fragment_node(&doc, frag) {
            let target_rect = target_node.bounds();
            let is_container = matches!(
                target_node.kind,
                CanvasNodeKind::Frame { .. } | CanvasNodeKind::Section { .. }
            );
            for n in &doc.nodes {
                if n.id == target_node.id || (is_container && rects_intersect(target_rect, n.bounds())) {
                    selected_nodes.push(n);
                }
            }
            frame_bounds = Some(target_rect);
        }
    }

    if selected_nodes.is_empty() {
        selected_nodes = doc.nodes.iter().collect();
    }

    // Sort so Frames/Sections render behind other items.
    selected_nodes.sort_by_key(|n| match n.kind {
        CanvasNodeKind::Section { .. } => 0u8,
        CanvasNodeKind::Frame { .. } => 1u8,
        _ => 2u8,
    });

    let included_ids: std::collections::HashSet<&str> =
        selected_nodes.iter().map(|n| n.id.as_str()).collect();

    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    if let Some(fb) = frame_bounds {
        min_x = min_x.min(fb.x);
        min_y = min_y.min(fb.y);
        max_x = max_x.max(fb.x + fb.w);
        max_y = max_y.max(fb.y + fb.h);
    }
    for n in &selected_nodes {
        let b = n.bounds();
        min_x = min_x.min(b.x);
        min_y = min_y.min(b.y);
        max_x = max_x.max(b.x + b.w);
        max_y = max_y.max(b.y + b.h);
    }
    if !min_x.is_finite() {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 640.0;
        max_y = 360.0;
    }
    let pad = 28.0;
    let vx = min_x - pad;
    let vy = min_y - pad;
    let vw = (max_x - min_x + pad * 2.0).max(160.0);
    let vh = (max_y - min_y + pad * 2.0).max(120.0);
    let view_box = format!("{vx:.1} {vy:.1} {vw:.1} {vh:.1}");

    let edges_to_render: Vec<_> = doc
        .edges
        .iter()
        .filter(|e| {
            included_ids.contains(e.from_node.as_str())
                && included_ids.contains(e.to_node.as_str())
        })
        .collect();

    let target_open = target.clone();
    let frag_badge = fragment_opt.clone();
    let cur_height = (frame_height)().round() as i32;
    let svg_w = ((cur_height as f64) * (vw / vh)).round().max(160.0) as i32;

    rsx! {
        div {
            class: "my-2 overflow-hidden rounded-lg border border-border bg-card/70 shadow-sm",
            onclick: move |e| e.stop_propagation(),
            if (resizing)() {
                div {
                    class: "fixed inset-0 z-50 cursor-ns-resize select-none",
                    onmousemove: move |e| {
                        let dy = e.client_coordinates().y - (drag_start_y)();
                        let next = ((drag_start_h)() + dy).clamp(140.0, 960.0);
                        frame_height.set(next);
                    },
                    onmouseup: move |e| {
                        e.stop_propagation();
                        resizing.set(false);
                    },
                }
            }
            div { class: "flex items-center justify-between gap-2 border-b border-border bg-muted/40 px-3 py-1.5",
                div { class: "flex items-center gap-2 min-w-0",
                    span { class: "inline-flex items-center rounded bg-primary/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-primary",
                        "Canvas"
                    }
                    span { class: "truncate text-xs font-medium text-foreground",
                        "{canvas_name}"
                    }
                    if let Some(frag) = frag_badge {
                        span { class: "truncate rounded bg-muted px-1.5 py-0.5 text-[11px] font-mono text-muted-foreground",
                            "#{frag}"
                        }
                    }
                }
                div { class: "flex shrink-0 items-center gap-1.5",
                    div { class: "inline-flex items-center rounded border border-border bg-background/60 text-[11px]",
                        button {
                            r#type: "button",
                            title: "Shrink preview",
                            class: "px-1.5 py-0.5 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                let next = ((frame_height)() - 80.0).clamp(140.0, 960.0);
                                frame_height.set(next);
                            },
                            "−"
                        }
                        span { class: "px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground border-x border-border",
                            "{cur_height}px"
                        }
                        button {
                            r#type: "button",
                            title: "Expand preview",
                            class: "px-1.5 py-0.5 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                let next = ((frame_height)() + 80.0).clamp(140.0, 960.0);
                                frame_height.set(next);
                            },
                            "+"
                        }
                    }
                    button {
                        r#type: "button",
                        class: "inline-flex shrink-0 items-center gap-1 rounded border border-border bg-background/80 px-2 py-0.5 text-[11px] font-medium text-foreground hover:bg-accent cursor-pointer",
                        onclick: move |e| {
                            e.stop_propagation();
                            state.open_wikilink(&target_open);
                        },
                        "Open in Canvas"
                    }
                }
            }
            div {
                class: "relative w-full overflow-auto bg-background/60 p-2",
                style: "height: {cur_height}px;",
                if selected_nodes.is_empty() {
                    div { class: "flex h-full items-center justify-center text-xs text-muted-foreground",
                        "No items in this canvas frame."
                    }
                } else {
                    svg {
                        class: "block select-none rounded",
                        style: "width: {svg_w}px; min-width: 100%; height: 100%;",
                        view_box: "{view_box}",
                        preserve_aspect_ratio: "xMidYMid meet",
                        // Render nodes
                        for node in selected_nodes {
                            {render_canvas_embed_node(node, dark)}
                        }
                        // Render edges
                        for edge in edges_to_render {
                            if let Some((path_d, label_pt)) = edge_svg_path(&doc, edge) {
                                {
                                    let stroke_col = edge
                                        .stroke_color
                                        .clone()
                                        .unwrap_or_else(|| if dark { "#8b949e".to_string() } else { "#64748b".to_string() });
                                    let sw = edge.stroke_width.max(1.2);
                                    let dash = if edge.dashed { "6 4" } else { "" };
                                    let end_pt = edge_end_point(&doc, edge);
                                    let show_end_dot = matches!(edge.arrow_kind, ArrowKind::End | ArrowKind::Both);
                                    rsx! {
                                        g {
                                            path {
                                                d: "{path_d}",
                                                fill: "none",
                                                stroke: "{stroke_col}",
                                                stroke_width: "{sw}",
                                                stroke_dasharray: "{dash}",
                                                stroke_linecap: "round",
                                            }
                                            if show_end_dot {
                                                circle {
                                                    cx: "{end_pt.0}",
                                                    cy: "{end_pt.1}",
                                                    r: "3.5",
                                                    fill: "{stroke_col}",
                                                }
                                            }
                                            if !edge.label.trim().is_empty() {
                                                text {
                                                    x: "{label_pt.x}",
                                                    y: "{label_pt.y - 6.0}",
                                                    text_anchor: "middle",
                                                    font_size: "11",
                                                    fill: "{stroke_col}",
                                                    "{edge.label}"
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
            div {
                title: "Drag to resize preview height",
                class: "flex h-2.5 w-full items-center justify-center border-t border-border/60 bg-muted/30 hover:bg-muted/70 cursor-ns-resize select-none",
                onmousedown: move |e| {
                    e.prevent_default();
                    e.stop_propagation();
                    resizing.set(true);
                    drag_start_y.set(e.client_coordinates().y);
                    drag_start_h.set((frame_height)());
                },
                div { class: "h-0.5 w-10 rounded-full bg-muted-foreground/40" }
            }
        }
    }
}

fn edge_end_point(doc: &CanvasDocument, edge: &mindvault_core::canvas::CanvasEdge) -> (f64, f64) {
    if let Some(p) = edge.to_pos {
        return (p.x, p.y);
    }
    if let Some(n) = doc.nodes.iter().find(|n| n.id == edge.to_node) {
        let p = n.anchor(edge.to_side);
        (p.x, p.y)
    } else {
        (0.0, 0.0)
    }
}

fn render_canvas_embed_node(node: &CanvasNode, dark: bool) -> Element {
    let x = node.x;
    let y = node.y;
    let w = node.width.max(1.0);
    let h = node.height.max(1.0);
    let fill = node.effective_fill(dark);
    let border = node.effective_border(dark);
    let text_col = node.effective_text_color(dark);
    let sw = node.border_width.max(1.0);

    match &node.kind {
        CanvasNodeKind::Frame { title } | CanvasNodeKind::Section { title } => {
            let is_frame = matches!(node.kind, CanvasNodeKind::Frame { .. });
            let trimmed = title.trim();
            let display = if trimmed.is_empty() {
                if is_frame { "Frame" } else { "Section" }
            } else {
                trimmed
            };
            let dash = if is_frame { "" } else { "6 4" };
            rsx! {
                g {
                    rect {
                        x: "{x}",
                        y: "{y}",
                        width: "{w}",
                        height: "{h}",
                        rx: "10",
                        ry: "10",
                        fill: "{fill}",
                        stroke: "{border}",
                        stroke_width: "{sw}",
                        stroke_dasharray: "{dash}",
                    }
                    text {
                        x: "{x + 10.0}",
                        y: "{y + 18.0}",
                        font_size: "12",
                        font_weight: "600",
                        fill: "{text_col}",
                        "{display}"
                    }
                }
            }
        }
        CanvasNodeKind::Shape { shape, label } => {
            let label = label.trim();
            let cx = x + w * 0.5;
            let cy = y + h * 0.5;
            rsx! {
                g {
                    match shape {
                        VectorShape::Ellipse => rsx! {
                            ellipse {
                                cx: "{cx}",
                                cy: "{cy}",
                                rx: "{w * 0.5}",
                                ry: "{h * 0.5}",
                                fill: "{fill}",
                                stroke: "{border}",
                                stroke_width: "{sw}",
                            }
                        },
                        VectorShape::Diamond => {
                            let pts = format!("{cx},{y} {},{cy} {cx},{} {x},{cy}", x + w, y + h);
                            rsx! {
                                polygon {
                                    points: "{pts}",
                                    fill: "{fill}",
                                    stroke: "{border}",
                                    stroke_width: "{sw}",
                                }
                            }
                        }
                        VectorShape::Hexagon => {
                            let inset = (w * 0.2).min(28.0);
                            let pts = format!(
                                "{},{} {},{} {},{} {},{} {},{} {},{}",
                                x + inset, y,
                                x + w - inset, y,
                                x + w, cy,
                                x + w - inset, y + h,
                                x + inset, y + h,
                                x, cy
                            );
                            rsx! {
                                polygon {
                                    points: "{pts}",
                                    fill: "{fill}",
                                    stroke: "{border}",
                                    stroke_width: "{sw}",
                                }
                            }
                        }
                        VectorShape::Rectangle | VectorShape::RoundedRect | VectorShape::Pill => {
                            let rx = match shape {
                                VectorShape::Rectangle => 2.0,
                                VectorShape::RoundedRect => 10.0,
                                VectorShape::Pill => (h * 0.5).min(999.0),
                                _ => 8.0,
                            };
                            rsx! {
                                rect {
                                    x: "{x}",
                                    y: "{y}",
                                    width: "{w}",
                                    height: "{h}",
                                    rx: "{rx}",
                                    ry: "{rx}",
                                    fill: "{fill}",
                                    stroke: "{border}",
                                    stroke_width: "{sw}",
                                }
                            }
                        }
                    }
                    if !label.is_empty() {
                        text {
                            x: "{cx}",
                            y: "{cy + 4.0}",
                            text_anchor: "middle",
                            font_size: "12",
                            fill: "{text_col}",
                            "{label}"
                        }
                    }
                }
            }
        }
        CanvasNodeKind::Path { points, closed } => {
            let world_pts: Vec<Vec2> = points
                .iter()
                .map(|p| Vec2::new(x + p.x * w, y + p.y * h))
                .collect();
            let d = smooth_svg_path(&world_pts, *closed);
            let fill_attr = if *closed { fill.as_str() } else { "none" };
            rsx! {
                path {
                    d: "{d}",
                    fill: "{fill_attr}",
                    stroke: "{border}",
                    stroke_width: "{sw.max(2.0)}",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
            }
        }
        CanvasNodeKind::Code { code, language } => {
            let lang = if language.trim().is_empty() { "code" } else { language.as_str() };
            let lines: Vec<&str> = code.lines().take(5).collect();
            rsx! {
                g {
                    rect {
                        x: "{x}",
                        y: "{y}",
                        width: "{w}",
                        height: "{h}",
                        rx: "8",
                        ry: "8",
                        fill: "{fill}",
                        stroke: "{border}",
                        stroke_width: "{sw}",
                    }
                    text {
                        x: "{x + 10.0}",
                        y: "{y + 18.0}",
                        font_size: "10",
                        font_family: "monospace",
                        fill: "{border}",
                        "{lang}"
                    }
                    for (i, line) in lines.into_iter().enumerate() {
                        text {
                            x: "{x + 10.0}",
                            y: "{y + 34.0 + (i as f64) * 14.0}",
                            font_size: "11",
                            font_family: "monospace",
                            fill: "{text_col}",
                            "{line}"
                        }
                    }
                }
            }
        }
        CanvasNodeKind::Text { .. }
        | CanvasNodeKind::Image { .. }
        | CanvasNodeKind::File { .. }
        | CanvasNodeKind::Schema { .. } => {
            let title = node.title_or_text();
            let lines: Vec<&str> = title.lines().take(4).collect();
            rsx! {
                g {
                    rect {
                        x: "{x}",
                        y: "{y}",
                        width: "{w}",
                        height: "{h}",
                        rx: "8",
                        ry: "8",
                        fill: "{fill}",
                        stroke: "{border}",
                        stroke_width: "{sw}",
                    }
                    for (i, line) in lines.into_iter().enumerate() {
                        text {
                            x: "{x + 10.0}",
                            y: "{y + 22.0 + (i as f64) * 16.0}",
                            font_size: "12",
                            fill: "{text_col}",
                            "{line}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SchemaEmbedCard(target: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let parsed_dims = parse_embed_dimensions(&target);
    let initial_height = parsed_dims.map(|(_, h)| h).unwrap_or(340.0);
    let mut frame_height = use_signal(move || initial_height);
    let mut resizing = use_signal(|| false);
    let mut drag_start_y = use_signal(|| 0.0_f64);
    let mut drag_start_h = use_signal(move || initial_height);

    use_effect(use_reactive!(|initial_height| {
        frame_height.set(initial_height);
    }));

    let resolved_db = state.resolve_database_link(&target);
    let schema = if let Some((ref rel_path, _)) = resolved_db {
        if (state.active_note_path)().as_ref() == Some(rel_path) {
            mindvault_core::db_builder::DbSchemaDocument::from_json(&(state.active_note_content)())
        } else if let Some(info) = (state.vault)() {
            std::fs::read_to_string(info.root_path.join(rel_path))
                .map(|raw| mindvault_core::db_builder::DbSchemaDocument::from_json(&raw))
                .unwrap_or_else(|_| (state.db_schema)())
        } else {
            (state.db_schema)()
        }
    } else {
        (state.db_schema)()
    };
    let open_path = resolved_db.as_ref().map(|(p, _)| p.clone());
    let dark = (state.dark_mode)();

    const CARD_W: f64 = 264.0;
    const HDR_H: f64 = 34.0;
    const ROW_H: f64 = 26.0;

    // Compute bounding box of the entire ERD canvas
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for tbl in &schema.tables {
        let th = HDR_H + (tbl.columns.len().max(1) as f64) * ROW_H + 4.0;
        min_x = min_x.min(tbl.x);
        min_y = min_y.min(tbl.y);
        max_x = max_x.max(tbl.x + CARD_W);
        max_y = max_y.max(tbl.y + th);
    }
    let (vx, vy, vw, vh) = if schema.tables.is_empty() || min_x == f64::MAX {
        (0.0, 0.0, 640.0, 320.0)
    } else {
        let pad = 36.0;
        (
            min_x - pad,
            min_y - pad,
            (max_x - min_x + pad * 2.0).max(320.0),
            (max_y - min_y + pad * 2.0).max(200.0),
        )
    };

    // Precompute SVG relationship lines
    struct EmbedRel {
        d: String,
        sx: f64,
        sy: f64,
        ex: f64,
        ey: f64,
        src_dir: f64,
        dst_dir: f64,
        color: String,
    }
    let mut rels: Vec<EmbedRel> = Vec::new();
    for src_t in &schema.tables {
        for (src_col_idx, col) in src_t.columns.iter().enumerate() {
            let Some(ref target_t_name) = col.ref_table else {
                continue;
            };
            let Some(dst_t) = schema
                .tables
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(target_t_name))
            else {
                continue;
            };
            let dst_col_idx = col
                .ref_column
                .as_ref()
                .and_then(|rc| dst_t.columns.iter().position(|c| c.name.eq_ignore_ascii_case(rc)))
                .unwrap_or(0);

            let sy = src_t.y + HDR_H + (src_col_idx as f64) * ROW_H + ROW_H * 0.5;
            let ey = dst_t.y + HDR_H + (dst_col_idx as f64) * ROW_H + ROW_H * 0.5;
            let src_center = src_t.x + CARD_W * 0.5;
            let dst_center = dst_t.x + CARD_W * 0.5;
            let (sx, ex, c1x, c2x, src_dir, dst_dir) = if dst_center >= src_center {
                let sx = src_t.x + CARD_W;
                let ex = dst_t.x;
                let dx = ((ex - sx).abs() * 0.5).max(48.0);
                (sx, ex, sx + dx, ex - dx, 1.0, -1.0)
            } else {
                let sx = src_t.x;
                let ex = dst_t.x + CARD_W;
                let dx = ((ex - sx).abs() * 0.5).max(48.0);
                (sx, ex, sx - dx, ex + dx, -1.0, 1.0)
            };
            rels.push(EmbedRel {
                d: format!("M {sx:.1} {sy:.1} C {c1x:.1} {sy:.1}, {c2x:.1} {ey:.1}, {ex:.1} {ey:.1}"),
                sx,
                sy,
                ex,
                ey,
                src_dir,
                dst_dir,
                color: src_t.color.clone(),
            });
        }
    }

    let card_bg = if dark { "#18181b" } else { "#ffffff" };
    let hdr_bg = if dark { "#27272a" } else { "#f4f4f5" };
    let card_stroke = if dark { "#3f3f46" } else { "#e4e4e7" };
    let text_col = if dark { "#f4f4f5" } else { "#18181b" };
    let muted_col = if dark { "#a1a1aa" } else { "#71717a" };
    let canvas_bg = if dark { "#09090b" } else { "#fafafa" };
    let cur_h = frame_height();

    rsx! {
        div {
            class: "my-3 rounded-xl border border-border bg-card/80 overflow-hidden shadow-sm select-none",
            if resizing() {
                div {
                    class: "fixed inset-0 z-50 cursor-ns-resize",
                    onmousemove: move |e| {
                        let dy = e.client_coordinates().y - drag_start_y();
                        frame_height.set((drag_start_h() + dy).clamp(180.0, 960.0));
                    },
                    onmouseup: move |e| {
                        e.stop_propagation();
                        resizing.set(false);
                    },
                }
            }

            // Header bar
            div { class: "px-3.5 py-2 border-b border-border/60 bg-muted/25 flex items-center justify-between gap-2",
                div { class: "flex items-center gap-2 min-w-0",
                    span { class: "h-2 w-2 rounded-full bg-primary shrink-0" }
                    span { class: "text-xs font-semibold font-mono text-foreground truncate",
                        "{schema.name}"
                    }
                    Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                        "{schema.engine.label()}"
                    }
                    span { class: "text-[11px] font-mono text-muted-foreground",
                        "{schema.tables.len()} tables · {rels.len()} FKs"
                    }
                }
                div { class: "flex items-center gap-1.5 shrink-0",
                    div { class: "inline-flex items-center rounded border border-border bg-background/60 text-[11px]",
                        button {
                            r#type: "button",
                            title: "Shrink preview",
                            class: "px-1.5 py-0.5 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                frame_height.set((cur_h - 60.0).max(180.0));
                            },
                            "−"
                        }
                        span { class: "px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground border-x border-border",
                            "{cur_h.round() as i32}px"
                        }
                        button {
                            r#type: "button",
                            title: "Expand preview",
                            class: "px-1.5 py-0.5 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                frame_height.set((cur_h + 60.0).min(960.0));
                            },
                            "+"
                        }
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-background px-2.5 py-0.5 text-[11px] font-medium text-primary hover:bg-accent cursor-pointer",
                        onclick: move |e| {
                            e.stop_propagation();
                            if let Some(ref p) = open_path {
                                state.open_note(p.clone());
                            } else {
                                state.open_db_builder_tab();
                            }
                        },
                        "Open in ERD Studio"
                    }
                }
            }

            // Full ERD Canvas SVG Viewport
            div {
                style: "height: {cur_h}px; background-color: {canvas_bg};",
                class: "w-full overflow-hidden",
                if schema.tables.is_empty() {
                    div { class: "h-full flex items-center justify-center text-xs text-muted-foreground",
                        "Empty database schema"
                    }
                } else {
                    svg {
                        class: "w-full h-full",
                        view_box: "{vx} {vy} {vw} {vh}",
                        preserve_aspect_ratio: "xMidYMid meet",

                        // Relationship connectors
                        for rel in rels {
                            {
                                let cx = rel.sx + rel.src_dir * 8.0;
                                let tx = rel.ex + rel.dst_dir * 7.0;
                                rsx! {
                                    g { opacity: "0.85",
                                        path {
                                            d: "{rel.d}",
                                            fill: "none",
                                            stroke: "{rel.color}",
                                            stroke_width: "2",
                                        }
                                        line { x1: "{rel.sx}", y1: "{rel.sy}", x2: "{cx}", y2: "{rel.sy - 4.5}", stroke: "{rel.color}", stroke_width: "2" }
                                        line { x1: "{rel.sx}", y1: "{rel.sy}", x2: "{cx}", y2: "{rel.sy + 4.5}", stroke: "{rel.color}", stroke_width: "2" }
                                        line { x1: "{tx}", y1: "{rel.ey - 4.5}", x2: "{tx}", y2: "{rel.ey + 4.5}", stroke: "{rel.color}", stroke_width: "2" }
                                        circle { cx: "{rel.ex}", cy: "{rel.ey}", r: "3.5", fill: "{rel.color}" }
                                    }
                                }
                            }
                        }

                        // Table / Model cards
                        for tbl in &schema.tables {
                            {
                                let th = HDR_H + (tbl.columns.len().max(1) as f64) * ROW_H + 4.0;
                                let tx = tbl.x;
                                let ty = tbl.y;
                                rsx! {
                                    g {
                                        rect {
                                            x: "{tx}",
                                            y: "{ty}",
                                            width: "{CARD_W}",
                                            height: "{th}",
                                            rx: "8",
                                            ry: "8",
                                            fill: "{card_bg}",
                                            stroke: "{card_stroke}",
                                            stroke_width: "1.2",
                                        }
                                        rect {
                                            x: "{tx}",
                                            y: "{ty}",
                                            width: "{CARD_W}",
                                            height: "{HDR_H}",
                                            rx: "8",
                                            ry: "8",
                                            fill: "{hdr_bg}",
                                        }
                                        rect {
                                            x: "{tx}",
                                            y: "{ty}",
                                            width: "{CARD_W}",
                                            height: "3.5",
                                            rx: "2",
                                            fill: "{tbl.color}",
                                        }
                                        text {
                                            x: "{tx + 12.0}",
                                            y: "{ty + 22.0}",
                                            font_size: "12",
                                            font_weight: "600",
                                            font_family: "monospace",
                                            fill: "{text_col}",
                                            "{tbl.name}"
                                        }
                                        text {
                                            x: "{tx + CARD_W - 12.0}",
                                            y: "{ty + 22.0}",
                                            text_anchor: "end",
                                            font_size: "10",
                                            font_family: "monospace",
                                            fill: "{muted_col}",
                                            "{tbl.columns.len()}"
                                        }
                                        for (ci, col) in tbl.columns.iter().enumerate() {
                                            {
                                                let ry = ty + HDR_H + (ci as f64) * ROW_H;
                                                let badge = if col.primary_key {
                                                    Some(("PK", "#f59e0b"))
                                                } else if col.ref_table.is_some() {
                                                    Some(("FK", "#38bdf8"))
                                                } else if col.unique {
                                                    Some(("UQ", "#34d399"))
                                                } else {
                                                    None
                                                };
                                                let ty_str = col.display_type(schema.engine);
                                                rsx! {
                                                    g {
                                                        line {
                                                            x1: "{tx}",
                                                            y1: "{ry}",
                                                            x2: "{tx + CARD_W}",
                                                            y2: "{ry}",
                                                            stroke: "{card_stroke}",
                                                            stroke_width: "0.6",
                                                        }
                                                        if let Some((b_txt, b_col)) = badge {
                                                            text {
                                                                x: "{tx + 10.0}",
                                                                y: "{ry + 17.0}",
                                                                font_size: "9",
                                                                font_weight: "700",
                                                                font_family: "monospace",
                                                                fill: "{b_col}",
                                                                "{b_txt}"
                                                            }
                                                        }
                                                        text {
                                                            x: "{tx + 30.0}",
                                                            y: "{ry + 17.0}",
                                                            font_size: "11",
                                                            font_family: "monospace",
                                                            fill: "{text_col}",
                                                            "{col.name}"
                                                        }
                                                        text {
                                                            x: "{tx + CARD_W - 10.0}",
                                                            y: "{ry + 17.0}",
                                                            text_anchor: "end",
                                                            font_size: "10",
                                                            font_family: "monospace",
                                                            fill: "{muted_col}",
                                                            "{ty_str}"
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

            // Bottom resize handle
            div {
                class: "h-2 w-full cursor-ns-resize bg-muted/20 hover:bg-primary/30 transition-colors flex items-center justify-center border-t border-border/50",
                onmousedown: move |e| {
                    e.stop_propagation();
                    resizing.set(true);
                    drag_start_y.set(e.client_coordinates().y);
                    drag_start_h.set(frame_height());
                },
                div { class: "w-10 h-0.5 rounded-full bg-border" }
            }
        }
    }
}

#[component]
fn NoteEmbedCard(target: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let embed_memo = use_memo(use_reactive!(|target| {
        let (rel_path, heading_opt) = state.resolve_note_link(&target)?;
        if (state.active_note_path)().as_ref() == Some(&rel_path) {
            return Some((String::new(), None, Vec::new(), true));
        }
        let info = (state.vault)()?;
        let raw = std::fs::read_to_string(info.root_path.join(&rel_path)).ok()?;
        let (_, _, body) = split_frontmatter_and_body(&raw);
        let snippet = match heading_opt.as_deref() {
            Some(h) => extract_markdown_section(&body, h),
            None => body,
        };
        let blocks = parse_document_blocks(DocumentKind::Markdown, &snippet);
        let title = rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Note")
            .to_string();
        Some((title, heading_opt, blocks, false))
    }));
    let Some((title, heading_opt, blocks, is_self)) = embed_memo() else {
        return rsx! {};
    };
    if is_self {
        return rsx! {
            div { class: "my-2 rounded-md border border-border bg-muted/30 px-3 py-2 text-xs text-muted-foreground",
                "Self-embed skipped: [[{target}]]"
            }
        };
    }
    let target_open = target.clone();

    rsx! {
        div {
            class: "my-2 overflow-hidden rounded-lg border border-border bg-card/60 shadow-xs",
            onclick: move |e| e.stop_propagation(),
            div { class: "flex items-center justify-between gap-2 border-b border-border bg-muted/35 px-3 py-1.5",
                div { class: "flex items-center gap-2 min-w-0",
                    span { class: "inline-flex items-center rounded bg-primary/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-primary",
                        "Note"
                    }
                    span { class: "truncate text-xs font-medium text-foreground",
                        "{title}"
                    }
                    if let Some(h) = heading_opt {
                        span { class: "truncate rounded bg-muted px-1.5 py-0.5 text-[11px] font-mono text-muted-foreground",
                            "#{h}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: "inline-flex shrink-0 items-center rounded border border-border bg-background/80 px-2 py-0.5 text-[11px] font-medium text-foreground hover:bg-accent cursor-pointer",
                    onclick: move |e| {
                        e.stop_propagation();
                        state.open_wikilink(&target_open);
                    },
                    "Open Note"
                }
            }
            div { class: "max-h-80 overflow-y-auto px-4 py-3 space-y-2 text-sm",
                if blocks.is_empty() {
                    span { class: "text-xs text-muted-foreground", "Empty note." }
                } else {
                    for block in blocks {
                        {render_block_preview(&block, state)}
                    }
                }
            }
        }
    }
}

fn extract_markdown_section(body: &str, heading: &str) -> String {
    let target_lower = heading.trim().to_ascii_lowercase();
    let mut capturing = false;
    let mut target_level = 0usize;
    let mut out = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim_start();
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        let is_heading = (1..=6).contains(&hashes)
            && trimmed
                .as_bytes()
                .get(hashes)
                .is_some_and(|b| *b == b' ' || *b == b'\t');
        if is_heading {
            let h_text = trimmed[hashes..].trim().to_ascii_lowercase();
            if !capturing && h_text == target_lower {
                capturing = true;
                target_level = hashes;
                out.push(line);
                continue;
            } else if capturing && hashes <= target_level {
                break;
            }
        }
        if capturing {
            out.push(line);
        }
    }
    if out.is_empty() {
        body.to_string()
    } else {
        out.join("\n")
    }
}

#[component]
fn MermaidDiagramCard(code: String) -> Element {
    let mut show_source = use_signal(|| false);
    let state = use_context::<WorkspaceState>();
    let dark = (state.dark_mode)();

    let first_line = code
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("%%"))
        .unwrap_or("")
        .to_ascii_lowercase();

    enum MermaidKind {
        Pie(MermaidPie),
        Git(MermaidGitGraph),
        Sequence(MermaidSequence),
        Gantt(MermaidGantt),
        Mindmap(MermaidMindmap),
        Flow(MermaidGraph),
    }

    let kind = if first_line.starts_with("pie") {
        MermaidKind::Pie(parse_mermaid_pie(&code))
    } else if first_line.starts_with("gitgraph") {
        MermaidKind::Git(parse_mermaid_gitgraph(&code))
    } else if first_line.starts_with("sequencediagram") {
        MermaidKind::Sequence(parse_mermaid_sequence(&code))
    } else if first_line.starts_with("gantt") {
        MermaidKind::Gantt(parse_mermaid_gantt(&code))
    } else if first_line.starts_with("mindmap") {
        MermaidKind::Mindmap(parse_mermaid_mindmap(&code))
    } else if first_line.starts_with("classdiagram") {
        MermaidKind::Flow(parse_mermaid_class_as_flow(&code))
    } else if first_line.starts_with("erdiagram") {
        MermaidKind::Flow(parse_mermaid_er_as_flow(&code))
    } else {
        MermaidKind::Flow(parse_mermaid_flowchart(&code))
    };

    let is_empty = match &kind {
        MermaidKind::Pie(p) => p.slices.is_empty(),
        MermaidKind::Git(g) => g.commits.is_empty(),
        MermaidKind::Sequence(s) => s.participants.is_empty(),
        MermaidKind::Gantt(g) => g.tasks.is_empty(),
        MermaidKind::Mindmap(m) => m.nodes.is_empty(),
        MermaidKind::Flow(f) => f.nodes.is_empty(),
    };

    rsx! {
        div {
            class: "my-2 overflow-hidden rounded-lg border border-border bg-card/60",
            onclick: move |e| e.stop_propagation(),
            div { class: "flex items-center justify-between border-b border-border bg-muted/40 px-3 py-1.5 text-[11px]",
                span { class: "font-mono uppercase tracking-wider text-muted-foreground",
                    match &kind {
                        MermaidKind::Pie(_) => "Mermaid · Pie",
                        MermaidKind::Git(_) => "Mermaid · GitGraph",
                        MermaidKind::Sequence(_) => "Mermaid · Sequence",
                        MermaidKind::Gantt(_) => "Mermaid · Gantt",
                        MermaidKind::Mindmap(_) => "Mermaid · Mindmap",
                        MermaidKind::Flow(_) => "Mermaid",
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded border border-border bg-background/80 px-2 py-0.5 text-[10px] font-medium text-foreground hover:bg-accent cursor-pointer",
                    onclick: move |e| {
                        e.stop_propagation();
                        show_source.set(!show_source());
                    },
                    if show_source() { "Diagram" } else { "Source" }
                }
            }
            if show_source() || is_empty {
                pre { class: "p-3 text-xs font-mono overflow-x-auto text-foreground",
                    "{code}"
                }
            } else {
                match &kind {
                    MermaidKind::Pie(p) => render_mermaid_pie_svg(p, dark),
                    MermaidKind::Git(g) => render_mermaid_gitgraph_svg(g, dark),
                    MermaidKind::Sequence(s) => render_mermaid_sequence_svg(s, dark),
                    MermaidKind::Gantt(g) => render_mermaid_gantt_svg(g, dark),
                    MermaidKind::Mindmap(m) => render_mermaid_mindmap_svg(m, dark),
                    MermaidKind::Flow(f) => render_mermaid_svg(f, dark),
                }
            }
        }
    }
}

struct MermaidSequence {
    participants: Vec<String>,
    messages: Vec<(usize, usize, String, bool)>,
}

fn parse_mermaid_sequence(code: &str) -> MermaidSequence {
    let mut participants: Vec<String> = Vec::new();
    let mut messages = Vec::new();
    let mut get_p = |name: &str| -> usize {
        let n = name.trim();
        if let Some(i) = participants.iter().position(|p| p == n) {
            i
        } else {
            participants.push(n.to_string());
            participants.len() - 1
        }
    };

    for line in code.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        let low = t.to_ascii_lowercase();
        if low.starts_with("sequencediagram")
            || low.starts_with("autonumber")
            || low.starts_with("note ")
            || low.starts_with("loop ")
            || low.starts_with("alt ")
            || low.starts_with("else")
            || low == "end"
        {
            continue;
        }
        if let Some(rest) = t.strip_prefix("participant ").or_else(|| t.strip_prefix("actor ")) {
            let name = rest.split(" as ").next().unwrap_or(rest).trim();
            if !name.is_empty() {
                get_p(name);
            }
            continue;
        }
        for (op, dashed) in [("-->>", true), ("->>", false), ("-->", true), ("->", false)] {
            if let Some((lhs, rhs)) = t.split_once(op) {
                let (to_name, msg) = rhs.split_once(':').unwrap_or((rhs, ""));
                let u = get_p(lhs.trim());
                let v = get_p(to_name.trim());
                messages.push((u, v, msg.trim().to_string(), dashed));
                break;
            }
        }
    }
    MermaidSequence {
        participants,
        messages,
    }
}

fn render_mermaid_sequence_svg(seq: &MermaidSequence, dark: bool) -> Element {
    let col_w = 140.0_f64;
    let pad = 32.0_f64;
    let top_y = 24.0_f64;
    let box_h = 34.0_f64;
    let row_h = 44.0_f64;
    let n = seq.participants.len();
    let m = seq.messages.len();
    let vw = (pad * 2.0 + (n as f64) * col_w).max(280.0);
    let vh = top_y + box_h + 24.0 + (m as f64) * row_h + 28.0;
    let view_box = format!("0 0 {vw:.0} {vh:.0}");
    let box_fill = if dark { "#1e293b" } else { "#e8f2ff" };
    let box_stroke = if dark { "#818cf8" } else { "#60a5fa" };
    let text_col = if dark { "#f8fafc" } else { "#0f172a" };
    let line_col = if dark { "#64748b" } else { "#94a3b8" };
    let msg_col = if dark { "#cbd5e1" } else { "#334155" };

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-96 select-none",
                style: "min-width: 280px;",
                view_box: "{view_box}",
                for (i, name) in seq.participants.iter().enumerate() {
                    {
                        let cx = pad + (i as f64) * col_w + col_w * 0.5;
                        let bw = ((name.len() as f64) * 7.8 + 24.0).clamp(80.0, col_w - 16.0);
                        rsx! {
                            g {
                                line {
                                    x1: "{cx}",
                                    y1: "{top_y + box_h}",
                                    x2: "{cx}",
                                    y2: "{vh - 16.0}",
                                    stroke: "{line_col}",
                                    stroke_width: "1.2",
                                    stroke_dasharray: "4 4",
                                }
                                rect {
                                    x: "{cx - bw * 0.5}",
                                    y: "{top_y}",
                                    width: "{bw}",
                                    height: "{box_h}",
                                    rx: "6",
                                    fill: "{box_fill}",
                                    stroke: "{box_stroke}",
                                    stroke_width: "1.4",
                                }
                                text {
                                    x: "{cx}",
                                    y: "{top_y + box_h * 0.5 + 4.0}",
                                    text_anchor: "middle",
                                    font_size: "12",
                                    font_weight: "600",
                                    fill: "{text_col}",
                                    "{name}"
                                }
                            }
                        }
                    }
                }
                for (idx, (u, v, msg, dashed)) in seq.messages.iter().enumerate() {
                    {
                        let x1 = pad + (*u as f64) * col_w + col_w * 0.5;
                        let x2 = pad + (*v as f64) * col_w + col_w * 0.5;
                        let y = top_y + box_h + 30.0 + (idx as f64) * row_h;
                        let mx = (x1 + x2) * 0.5;
                        let dir = if x2 >= x1 { 1.0 } else { -1.0 };
                        let arrow = format!("{x2},{y} {},{} {},{}", x2 - 7.0 * dir, y - 4.0, x2 - 7.0 * dir, y + 4.0);
                        let dash = if *dashed { "5 4" } else { "" };
                        rsx! {
                            g {
                                line {
                                    x1: "{x1}",
                                    y1: "{y}",
                                    x2: "{x2}",
                                    y2: "{y}",
                                    stroke: "{msg_col}",
                                    stroke_width: "1.5",
                                    stroke_dasharray: "{dash}",
                                }
                                polygon { points: "{arrow}", fill: "{msg_col}" }
                                if !msg.is_empty() {
                                    text {
                                        x: "{mx}",
                                        y: "{y - 7.0}",
                                        text_anchor: "middle",
                                        font_size: "11",
                                        fill: "{msg_col}",
                                        "{msg}"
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

struct MermaidGantt {
    title: String,
    tasks: Vec<(String, usize)>,
}

fn parse_mermaid_gantt(code: &str) -> MermaidGantt {
    let mut title = String::new();
    let mut tasks = Vec::new();
    for line in code.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        let low = t.to_ascii_lowercase();
        if low.starts_with("gantt") || low.starts_with("dateformat") || low.starts_with("section ") {
            continue;
        }
        if let Some(rest) = t.strip_prefix("title ") {
            title = rest.trim().to_string();
            continue;
        }
        if let Some((name, meta)) = t.split_once(':') {
            let days = meta
                .split(',')
                .filter_map(|p| p.trim().strip_suffix('d'))
                .find_map(|d| d.trim().parse::<usize>().ok())
                .unwrap_or(5);
            tasks.push((name.trim().to_string(), days.clamp(1, 30)));
        }
    }
    MermaidGantt { title, tasks }
}

fn render_mermaid_gantt_svg(g: &MermaidGantt, dark: bool) -> Element {
    let row_h = 34.0_f64;
    let left_w = 160.0_f64;
    let top_y = if g.title.is_empty() { 20.0 } else { 44.0 };
    let total_days: usize = g.tasks.iter().map(|(_, d)| *d).sum::<usize>().max(10);
    let chart_w = 340.0_f64;
    let px_per_day = chart_w / (total_days as f64);
    let vw = left_w + chart_w + 32.0;
    let vh = top_y + (g.tasks.len() as f64) * row_h + 20.0;
    let view_box = format!("0 0 {vw:.0} {vh:.0}");
    let text_col = if dark { "#e2e8f0" } else { "#1e293b" };
    let mut cur_day = 0usize;

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-80 select-none",
                style: "min-width: 300px;",
                view_box: "{view_box}",
                if !g.title.is_empty() {
                    text {
                        x: "{vw * 0.5}",
                        y: "24",
                        text_anchor: "middle",
                        font_size: "13",
                        font_weight: "600",
                        fill: "{text_col}",
                        "{g.title}"
                    }
                }
                for (i, (name, days)) in g.tasks.iter().enumerate() {
                    {
                        let y = top_y + (i as f64) * row_h;
                        let bx = left_w + (cur_day as f64) * px_per_day;
                        let bw = ((*days as f64) * px_per_day).max(24.0);
                        cur_day += *days;
                        rsx! {
                            g {
                                text {
                                    x: "{left_w - 10.0}",
                                    y: "{y + 18.0}",
                                    text_anchor: "end",
                                    font_size: "11",
                                    fill: "{text_col}",
                                    "{name}"
                                }
                                rect {
                                    x: "{bx}",
                                    y: "{y + 4.0}",
                                    width: "{bw}",
                                    height: "20",
                                    rx: "5",
                                    fill: "#6366f1",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct MermaidMindmap {
    nodes: Vec<(usize, String)>, // (indent_level, label)
}

fn parse_mermaid_mindmap(code: &str) -> MermaidMindmap {
    let mut nodes = Vec::new();
    for line in code.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") || trimmed.eq_ignore_ascii_case("mindmap") {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let (_, label, _) = parse_mermaid_node_token(trimmed);
        nodes.push((indent / 2, label));
    }
    MermaidMindmap { nodes }
}

fn render_mermaid_mindmap_svg(m: &MermaidMindmap, dark: bool) -> Element {
    let row_h = 34.0_f64;
    let indent_w = 34.0_f64;
    let vw = 460.0_f64;
    let vh = (24.0 + (m.nodes.len() as f64) * row_h + 16.0).max(100.0);
    let view_box = format!("0 0 {vw:.0} {vh:.0}");
    let fill = if dark { "#1e293b" } else { "#e8f2ff" };
    let stroke = if dark { "#818cf8" } else { "#60a5fa" };
    let text_col = if dark { "#f8fafc" } else { "#0f172a" };

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-80 select-none",
                style: "min-width: 280px;",
                view_box: "{view_box}",
                for (i, (lvl, lbl)) in m.nodes.iter().enumerate() {
                    {
                        let x = 20.0 + (*lvl as f64) * indent_w;
                        let y = 18.0 + (i as f64) * row_h;
                        let bw = ((lbl.chars().count() as f64) * 7.6 + 24.0).clamp(80.0, 240.0);
                        rsx! {
                            g {
                                rect {
                                    x: "{x}",
                                    y: "{y}",
                                    width: "{bw}",
                                    height: "26",
                                    rx: "13",
                                    fill: "{fill}",
                                    stroke: "{stroke}",
                                    stroke_width: "1.4",
                                }
                                text {
                                    x: "{x + bw * 0.5}",
                                    y: "{y + 17.0}",
                                    text_anchor: "middle",
                                    font_size: "11",
                                    fill: "{text_col}",
                                    "{lbl}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn parse_mermaid_class_as_flow(code: &str) -> MermaidGraph {
    let mut normalized = String::from("flowchart TD\n");
    for line in code.lines() {
        let t = line.trim();
        if t.to_ascii_lowercase().starts_with("classdiagram") || t.is_empty() || t.starts_with("%%") {
            continue;
        }
        if let Some((a, b)) = t.split_once("<|--") {
            let b_clean = b.split(':').next().unwrap_or(b).trim();
            normalized.push_str(&format!("{} --> {}\n", a.trim(), b_clean));
        } else if let Some((a, b)) = t.split_once("--|>") {
            let b_clean = b.split(':').next().unwrap_or(b).trim();
            normalized.push_str(&format!("{} --> {}\n", a.trim(), b_clean));
        } else if let Some((a, b)) = t.split_once("-->") {
            let b_clean = b.split(':').next().unwrap_or(b).trim();
            normalized.push_str(&format!("{} --> {}\n", a.trim(), b_clean));
        }
    }
    parse_mermaid_flowchart(&normalized)
}

fn parse_mermaid_er_as_flow(code: &str) -> MermaidGraph {
    let mut normalized = String::from("flowchart LR\n");
    for line in code.lines() {
        let t = line.trim();
        if t.to_ascii_lowercase().starts_with("erdiagram") || t.is_empty() || t.starts_with("%%") {
            continue;
        }
        for op in ["||--o{", "}o--||", "||--|{", "}|--||", "||--||", "--"] {
            if let Some((a, rhs)) = t.split_once(op) {
                let (b, lbl) = rhs.split_once(':').unwrap_or((rhs, ""));
                let lbl = lbl.trim().trim_matches('"');
                if lbl.is_empty() {
                    normalized.push_str(&format!("{} --> {}\n", a.trim(), b.trim()));
                } else {
                    normalized.push_str(&format!("{} -->|{}| {}\n", a.trim(), lbl, b.trim()));
                }
                break;
            }
        }
    }
    parse_mermaid_flowchart(&normalized)
}

struct MermaidPie {
    title: String,
    slices: Vec<(String, f64)>,
}

fn parse_mermaid_pie(code: &str) -> MermaidPie {
    let mut title = String::new();
    let mut slices = Vec::new();
    for line in code.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        let low = t.to_ascii_lowercase();
        if low.starts_with("pie") {
            if let Some(idx) = low.find("title ") {
                title = t[idx + 6..].trim().to_string();
            }
            continue;
        }
        if low.starts_with("title ") {
            title = t[6..].trim().to_string();
            continue;
        }
        if low == "showdata" {
            continue;
        }
        if let Some((lbl_part, val_part)) = t.split_once(':') {
            let lbl = lbl_part.trim().trim_matches('"').trim_matches('\'').trim();
            if let Ok(val) = val_part.trim().parse::<f64>() {
                if val > 0.0 && !lbl.is_empty() {
                    slices.push((lbl.to_string(), val));
                }
            }
        }
    }
    MermaidPie { title, slices }
}

fn render_mermaid_pie_svg(pie: &MermaidPie, dark: bool) -> Element {
    let palette = [
        "#6366f1", "#10b981", "#f59e0b", "#ec4899", "#06b6d4", "#8b5cf6", "#ef4444", "#84cc16",
    ];
    let total: f64 = pie.slices.iter().map(|(_, v)| *v).sum();
    if total <= 0.0 {
        return rsx! {};
    }

    let cx = 140.0_f64;
    let cy = if pie.title.is_empty() { 130.0 } else { 148.0 };
    let r = 95.0_f64;
    let mut angle = -std::f64::consts::FRAC_PI_2;
    let mut paths: Vec<(String, &'static str, String, f64, f64, f64)> = Vec::new();

    for (i, (label, val)) in pie.slices.iter().enumerate() {
        let frac = *val / total;
        let sweep = frac * std::f64::consts::TAU;
        let end_angle = angle + sweep;
        let col = palette[i % palette.len()];
        let pct = frac * 100.0;

        let d = if pie.slices.len() == 1 {
            format!(
                "M {cx} {} A {r} {r} 0 1 1 {cx} {} A {r} {r} 0 1 1 {cx} {} Z",
                cy - r,
                cy + r,
                cy - r
            )
        } else {
            let x1 = cx + r * angle.cos();
            let y1 = cy + r * angle.sin();
            let x2 = cx + r * end_angle.cos();
            let y2 = cy + r * end_angle.sin();
            let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
            format!("M {cx:.2} {cy:.2} L {x1:.2} {y1:.2} A {r} {r} 0 {large_arc} 1 {x2:.2} {y2:.2} Z")
        };
        let mid_angle = angle + sweep * 0.5;
        let lx = cx + (r * 0.62) * mid_angle.cos();
        let ly = cy + (r * 0.62) * mid_angle.sin();
        paths.push((d, col, format!("{label}: {val} ({pct:.1}%)"), pct, lx, ly));
        angle = end_angle;
    }

    let legend_x = 270.0_f64;
    let legend_y0 = if pie.title.is_empty() { 45.0 } else { 62.0 };
    let vw = 520.0_f64;
    let vh = (cy + r + 30.0).max(legend_y0 + (pie.slices.len() as f64) * 26.0 + 20.0);
    let view_box = format!("0 0 {vw:.0} {vh:.0}");
    let text_col = if dark { "#f8fafc" } else { "#0f172a" };
    let sub_col = if dark { "#94a3b8" } else { "#475569" };
    let stroke_col = if dark { "#0f172a" } else { "#ffffff" };

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-80 select-none",
                style: "min-width: 300px;",
                view_box: "{view_box}",
                if !pie.title.is_empty() {
                    text {
                        x: "{vw * 0.5}",
                        y: "24",
                        text_anchor: "middle",
                        font_size: "14",
                        font_weight: "600",
                        fill: "{text_col}",
                        "{pie.title}"
                    }
                }
                for (d, col, _, pct, lx, ly) in &paths {
                    g {
                        path {
                            d: "{d}",
                            fill: "{col}",
                            stroke: "{stroke_col}",
                            stroke_width: "2",
                        }
                        if *pct >= 7.0 {
                            text {
                                x: "{lx}",
                                y: "{ly + 4.0}",
                                text_anchor: "middle",
                                font_size: "11",
                                font_weight: "600",
                                fill: "#ffffff",
                                "{pct:.0}%"
                            }
                        }
                    }
                }
                for (i, (_, col, legend_lbl, _, _, _)) in paths.iter().enumerate() {
                    {
                        let y = legend_y0 + (i as f64) * 26.0;
                        rsx! {
                            g {
                                rect {
                                    x: "{legend_x}",
                                    y: "{y}",
                                    width: "14",
                                    height: "14",
                                    rx: "3",
                                    fill: "{col}",
                                }
                                text {
                                    x: "{legend_x + 22.0}",
                                    y: "{y + 11.0}",
                                    font_size: "12",
                                    fill: "{sub_col}",
                                    "{legend_lbl}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct GitCommit {
    branch: usize,
    parent: Option<usize>,
    merge_parent: Option<usize>,
    id: String,
    tag: String,
    highlight: bool,
}

struct MermaidGitGraph {
    branches: Vec<String>,
    commits: Vec<GitCommit>,
}

fn extract_quoted_attr(line: &str, key: &str) -> Option<String> {
    let idx = line.find(key)?;
    let rest = line[idx + key.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(after_q) = rest.strip_prefix('"') {
        after_q.split('"').next().map(|s| s.to_string())
    } else if let Some(after_q) = rest.strip_prefix('\'') {
        after_q.split('\'').next().map(|s| s.to_string())
    } else {
        rest.split_whitespace().next().map(|s| s.to_string())
    }
}

fn parse_mermaid_gitgraph(code: &str) -> MermaidGitGraph {
    let mut branches = vec!["main".to_string()];
    let mut branch_heads: Vec<Option<usize>> = vec![None];
    let mut current_branch = 0usize;
    let mut commits: Vec<GitCommit> = Vec::new();
    let mut auto_id = 1usize;

    for line in code.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") {
            continue;
        }
        let low = t.to_ascii_lowercase();
        if low.starts_with("gitgraph") {
            continue;
        }
        if let Some(rest) = t.strip_prefix("branch ").or_else(|| t.strip_prefix("Branch ")) {
            let name = rest.split_whitespace().next().unwrap_or("").trim();
            if !name.is_empty() && !branches.iter().any(|b| b == name) {
                branches.push(name.to_string());
                branch_heads.push(branch_heads[current_branch]);
                current_branch = branches.len() - 1;
            }
            continue;
        }
        if let Some(rest) = t
            .strip_prefix("checkout ")
            .or_else(|| t.strip_prefix("switch "))
        {
            let name = rest.split_whitespace().next().unwrap_or("").trim();
            if let Some(idx) = branches.iter().position(|b| b == name) {
                current_branch = idx;
            }
            continue;
        }
        if let Some(rest) = t.strip_prefix("merge ") {
            let name = rest.split_whitespace().next().unwrap_or("").trim();
            if let Some(src_branch) = branches.iter().position(|b| b == name) {
                let c_idx = commits.len();
                let id = extract_quoted_attr(t, "id").unwrap_or_else(|| {
                    let s = format!("c{auto_id}");
                    auto_id += 1;
                    s
                });
                let tag = extract_quoted_attr(t, "tag").unwrap_or_default();
                commits.push(GitCommit {
                    branch: current_branch,
                    parent: branch_heads[current_branch],
                    merge_parent: branch_heads[src_branch],
                    id,
                    tag,
                    highlight: low.contains("highlight"),
                });
                branch_heads[current_branch] = Some(c_idx);
            }
            continue;
        }
        if low.starts_with("commit") || low.starts_with("cherry-pick") {
            let c_idx = commits.len();
            let id = extract_quoted_attr(t, "id").unwrap_or_else(|| {
                let s = format!("c{auto_id}");
                auto_id += 1;
                s
            });
            let tag = extract_quoted_attr(t, "tag").unwrap_or_default();
            commits.push(GitCommit {
                branch: current_branch,
                parent: branch_heads[current_branch],
                merge_parent: None,
                id,
                tag,
                highlight: low.contains("highlight"),
            });
            branch_heads[current_branch] = Some(c_idx);
        }
    }

    MermaidGitGraph { branches, commits }
}

fn render_mermaid_gitgraph_svg(git: &MermaidGitGraph, dark: bool) -> Element {
    let branch_colors = [
        "#6366f1", "#10b981", "#f59e0b", "#ec4899", "#06b6d4", "#8b5cf6",
    ];
    let left_pad = 120.0_f64;
    let top_pad = 44.0_f64;
    let step_x = 68.0_f64;
    let lane_h = 54.0_f64;

    let coords: Vec<(f64, f64)> = git
        .commits
        .iter()
        .enumerate()
        .map(|(i, c)| (left_pad + (i as f64) * step_x, top_pad + (c.branch as f64) * lane_h))
        .collect();

    let vw = (left_pad + (git.commits.len() as f64) * step_x + 48.0).max(320.0);
    let vh = (top_pad + (git.branches.len() as f64) * lane_h + 28.0).max(130.0);
    let view_box = format!("0 0 {vw:.0} {vh:.0}");
    let label_col = if dark { "#cbd5e1" } else { "#334155" };
    let lane_col = if dark { "rgba(148,163,184,0.16)" } else { "rgba(100,116,139,0.18)" };
    let dot_stroke = if dark { "#0f172a" } else { "#ffffff" };

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-80 select-none",
                style: "min-width: 300px;",
                view_box: "{view_box}",
                // Branch swimlanes and labels
                for (b_idx, b_name) in git.branches.iter().enumerate() {
                    {
                        let y = top_pad + (b_idx as f64) * lane_h;
                        let col = branch_colors[b_idx % branch_colors.len()];
                        rsx! {
                            g {
                                line {
                                    x1: "{left_pad - 12.0}",
                                    y1: "{y}",
                                    x2: "{vw - 20.0}",
                                    y2: "{y}",
                                    stroke: "{lane_col}",
                                    stroke_width: "1",
                                    stroke_dasharray: "4 4",
                                }
                                rect {
                                    x: "12",
                                    y: "{y - 11.0}",
                                    width: "88",
                                    height: "22",
                                    rx: "6",
                                    fill: "{col}",
                                }
                                text {
                                    x: "56",
                                    y: "{y + 4.0}",
                                    text_anchor: "middle",
                                    font_size: "11",
                                    font_weight: "600",
                                    fill: "#ffffff",
                                    "{b_name}"
                                }
                            }
                        }
                    }
                }
                // Parent & merge edges
                for (i, c) in git.commits.iter().enumerate() {
                    {
                        let (x2, y2) = coords[i];
                        let col = branch_colors[c.branch % branch_colors.len()];
                        rsx! {
                            if let Some(p) = c.parent {
                                {
                                    let (x1, y1) = coords[p];
                                    let d = if (y1 - y2).abs() < 1.0 {
                                        format!("M {x1:.1} {y1:.1} L {x2:.1} {y2:.1}")
                                    } else {
                                        let mx = (x1 + x2) * 0.5;
                                        format!("M {x1:.1} {y1:.1} C {mx:.1} {y1:.1}, {mx:.1} {y2:.1}, {x2:.1} {y2:.1}")
                                    };
                                    rsx! {
                                        path {
                                            d: "{d}",
                                            fill: "none",
                                            stroke: "{col}",
                                            stroke_width: "2.5",
                                        }
                                    }
                                }
                            }
                            if let Some(mp) = c.merge_parent {
                                {
                                    let (x1, y1) = coords[mp];
                                    let mcol = branch_colors[git.commits[mp].branch % branch_colors.len()];
                                    let mx = (x1 + x2) * 0.5;
                                    let d = format!("M {x1:.1} {y1:.1} C {mx:.1} {y1:.1}, {mx:.1} {y2:.1}, {x2:.1} {y2:.1}");
                                    rsx! {
                                        path {
                                            d: "{d}",
                                            fill: "none",
                                            stroke: "{mcol}",
                                            stroke_width: "2",
                                            stroke_dasharray: "4 3",
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                // Commit dots, IDs & tags
                for (i, c) in git.commits.iter().enumerate() {
                    {
                        let (x, y) = coords[i];
                        let col = branch_colors[c.branch % branch_colors.len()];
                        let r = if c.highlight { "9" } else { "7" };
                        rsx! {
                            g {
                                circle {
                                    cx: "{x}",
                                    cy: "{y}",
                                    r: "{r}",
                                    fill: "{col}",
                                    stroke: "{dot_stroke}",
                                    stroke_width: "2",
                                }
                                text {
                                    x: "{x}",
                                    y: "{y + 21.0}",
                                    text_anchor: "middle",
                                    font_size: "10",
                                    font_family: "monospace",
                                    fill: "{label_col}",
                                    "{c.id}"
                                }
                                if !c.tag.is_empty() {
                                    rect {
                                        x: "{x - (c.tag.len() as f64 * 3.5 + 6.0)}",
                                        y: "{y - 28.0}",
                                        width: "{c.tag.len() as f64 * 7.0 + 12.0}",
                                        height: "16",
                                        rx: "4",
                                        fill: "{col}",
                                    }
                                    text {
                                        x: "{x}",
                                        y: "{y - 17.0}",
                                        text_anchor: "middle",
                                        font_size: "10",
                                        font_weight: "600",
                                        fill: "#ffffff",
                                        "{c.tag}"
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum MermaidShape {
    Rect,
    Rounded,
    Diamond,
    Circle,
    Cylinder,
}

struct MermaidNode {
    id: String,
    label: String,
    shape: MermaidShape,
}

struct MermaidEdge {
    from: usize,
    to: usize,
    label: String,
    dashed: bool,
    thick: bool,
    has_arrow: bool,
}

struct MermaidGraph {
    nodes: Vec<MermaidNode>,
    edges: Vec<MermaidEdge>,
    horizontal: bool,
}

fn parse_mermaid_node_token(raw: &str) -> (String, String, MermaidShape) {
    let trimmed = raw.trim().trim_end_matches(';').trim();
    if let Some((a, b)) = trimmed.split_once("[(") {
        let lbl = b.trim_end_matches(")]").trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Cylinder);
    }
    if let Some((a, b)) = trimmed.split_once("((") {
        let lbl = b.trim_end_matches("))").trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Circle);
    }
    if let Some((a, b)) = trimmed.split_once("([") {
        let lbl = b.trim_end_matches("])").trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Rounded);
    }
    if let Some((a, b)) = trimmed.split_once('[') {
        let lbl = b.trim_end_matches(']').trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Rect);
    }
    if let Some((a, b)) = trimmed.split_once('(') {
        let lbl = b.trim_end_matches(')').trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Rounded);
    }
    if let Some((a, b)) = trimmed.split_once('{') {
        let lbl = b.trim_end_matches('}').trim_matches('"').trim();
        return (a.trim().to_string(), lbl.to_string(), MermaidShape::Diamond);
    }
    (trimmed.to_string(), trimmed.to_string(), MermaidShape::Rect)
}

fn find_next_mermaid_op(s: &str) -> Option<(usize, usize, bool, bool, bool)> {
    // Returns (byte_start, byte_len, dashed, thick, has_arrow)
    let ops = [
        ("-.->", true, false, true),
        ("-.-", true, false, false),
        ("==>", false, true, true),
        ("===", false, true, false),
        ("-->", false, false, true),
        ("---", false, false, false),
    ];
    let mut best: Option<(usize, usize, bool, bool, bool)> = None;
    for (pat, dashed, thick, arrow) in ops {
        if let Some(pos) = s.find(pat) {
            if best.is_none_or(|(bpos, _, _, _, _)| pos < bpos) {
                best = Some((pos, pat.len(), dashed, thick, arrow));
            }
        }
    }
    best
}

fn parse_mermaid_flowchart(code: &str) -> MermaidGraph {
    let mut nodes: Vec<MermaidNode> = Vec::new();
    let mut edges: Vec<MermaidEdge> = Vec::new();
    let mut horizontal = false;

    let mut get_or_insert = |raw: &str| -> usize {
        let (id, label, shape) = parse_mermaid_node_token(raw);
        if let Some(pos) = nodes.iter().position(|n| n.id == id) {
            if !label.is_empty() && nodes[pos].label == nodes[pos].id && label != id {
                nodes[pos].label = label;
                nodes[pos].shape = shape;
            }
            pos
        } else {
            nodes.push(MermaidNode { id, label, shape });
            nodes.len() - 1
        }
    };

    for line in code.lines() {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with("%%")
            || t.starts_with("subgraph ")
            || t == "end"
            || t.starts_with("style ")
            || t.starts_with("classDef ")
            || t.starts_with("class ")
        {
            continue;
        }
        let low = t.to_ascii_lowercase();
        if low.starts_with("graph ") || low.starts_with("flowchart ") {
            if low.contains(" lr") || low.contains(" rl") {
                horizontal = true;
            }
            continue;
        }

        // Parse chained edges on a single line (e.g. `A --> B -->|ok| C`)
        let mut rest = t;
        let mut prev_node: Option<usize> = None;
        let mut matched_op = false;
        while let Some((pos, op_len, dashed, thick, has_arrow)) = find_next_mermaid_op(rest) {
            matched_op = true;
            let lhs = rest[..pos].trim();
            let u = if !lhs.is_empty() {
                get_or_insert(lhs)
            } else if let Some(p) = prev_node {
                p
            } else {
                break;
            };
            let after_op = rest[pos + op_len..].trim_start();
            let (lbl, rhs_start) = if let Some(after_bar) = after_op.strip_prefix('|') {
                if let Some((l, rem)) = after_bar.split_once('|') {
                    (l.trim().to_string(), rem.trim_start())
                } else {
                    (String::new(), after_op)
                }
            } else {
                (String::new(), after_op)
            };

            // Determine where the target node ends (either at next operator or end of line)
            let next_op = find_next_mermaid_op(rhs_start);
            let target_slice = match next_op {
                Some((npos, _, _, _, _)) => rhs_start[..npos].trim(),
                None => rhs_start.trim(),
            };
            if target_slice.is_empty() {
                break;
            }
            let v = get_or_insert(target_slice);
            edges.push(MermaidEdge {
                from: u,
                to: v,
                label: lbl,
                dashed,
                thick,
                has_arrow,
            });
            prev_node = Some(v);
            match next_op {
                Some((npos, _, _, _, _)) => rest = &rhs_start[npos..],
                None => break,
            }
        }

        // Standalone node declaration without an edge (e.g. `A[Standalone Node]`)
        if !matched_op && (t.contains('[') || t.contains('(') || t.contains('{')) {
            let _ = get_or_insert(t);
        }
    }

    MermaidGraph {
        nodes,
        edges,
        horizontal,
    }
}

fn render_mermaid_svg(g: &MermaidGraph, dark: bool) -> Element {
    let n = g.nodes.len();
    let box_h = 44.0_f64;
    let layer_gap = 64.0_f64;
    let sibling_gap = 32.0_f64;
    let pad = 48.0_f64;

    let widths: Vec<f64> = g
        .nodes
        .iter()
        .map(|node| {
            let base = (node.label.chars().count() as f64) * 7.8 + 36.0;
            if node.shape == MermaidShape::Diamond {
                base.clamp(124.0, 220.0)
            } else {
                base.clamp(112.0, 240.0)
            }
        })
        .collect();

    // 1. Classify back-edges via DFS so cycles (e.g. K -> D, L -> E) never corrupt layer ranks.
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (e_idx, e) in g.edges.iter().enumerate() {
        adj[e.from].push((e.to, e_idx));
    }
    let mut state_dfs = vec![0u8; n]; // 0=unvisited, 1=on_stack, 2=done
    let mut is_back_edge = vec![false; g.edges.len()];
    fn dfs_cycle(
        u: usize,
        adj: &[Vec<(usize, usize)>],
        state: &mut [u8],
        is_back: &mut [bool],
    ) {
        state[u] = 1;
        for &(v, e_idx) in &adj[u] {
            if u == v || state[v] == 1 {
                is_back[e_idx] = true;
            } else if state[v] == 0 {
                dfs_cycle(v, adj, state, is_back);
            }
        }
        state[u] = 2;
    }
    for i in 0..n {
        if state_dfs[i] == 0 {
            dfs_cycle(i, &adj, &mut state_dfs, &mut is_back_edge);
        }
    }

    // 2. Assign topological layers (longest path in DAG of non-back edges).
    let mut layer = vec![0usize; n];
    let mut dag_in_deg = vec![0usize; n];
    for (e_idx, e) in g.edges.iter().enumerate() {
        if !is_back_edge[e_idx] {
            dag_in_deg[e.to] += 1;
        }
    }
    let mut queue: std::collections::VecDeque<usize> =
        (0..n).filter(|&i| dag_in_deg[i] == 0).collect();
    let mut topo_order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        topo_order.push(u);
        for &(v, e_idx) in &adj[u] {
            if is_back_edge[e_idx] {
                continue;
            }
            if layer[v] < layer[u] + 1 {
                layer[v] = layer[u] + 1;
            }
            dag_in_deg[v] = dag_in_deg[v].saturating_sub(1);
            if dag_in_deg[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    let max_layer = layer.iter().copied().max().unwrap_or(0);
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); max_layer + 1];
    for (idx, &l) in layer.iter().enumerate() {
        layers[l].push(idx);
    }

    let mut positions: Vec<(f64, f64)> = vec![(0.0, 0.0); n];
    let (mut vw, mut vh) = if g.horizontal {
        let mut layer_x = vec![pad; max_layer + 1];
        for l in 1..=max_layer {
            let prev_max_w = layers[l - 1]
                .iter()
                .map(|&i| widths[i])
                .fold(112.0_f64, f64::max);
            layer_x[l] = layer_x[l - 1] + prev_max_w + layer_gap;
        }
        let max_col_h = layers
            .iter()
            .map(|col| (col.len() as f64) * box_h + (col.len().saturating_sub(1) as f64) * sibling_gap)
            .fold(box_h, f64::max);
        for (l, col) in layers.iter().enumerate() {
            let col_h = (col.len() as f64) * box_h + (col.len().saturating_sub(1) as f64) * sibling_gap;
            let start_y = pad + (max_col_h - col_h) * 0.5;
            for (row_idx, &node_idx) in col.iter().enumerate() {
                positions[node_idx] = (layer_x[l], start_y + (row_idx as f64) * (box_h + sibling_gap));
            }
        }
        let last_w = layers
            .last()
            .map(|col| col.iter().map(|&i| widths[i]).fold(112.0_f64, f64::max))
            .unwrap_or(120.0);
        (layer_x[max_layer] + last_w + pad, max_col_h + pad * 2.0)
    } else {
        let max_row_w = layers
            .iter()
            .map(|row| {
                let sum_w: f64 = row.iter().map(|&i| widths[i]).sum();
                sum_w + (row.len().saturating_sub(1) as f64) * sibling_gap
            })
            .fold(120.0_f64, f64::max);
        for (l, row) in layers.iter().enumerate() {
            let row_w: f64 = row.iter().map(|&i| widths[i]).sum::<f64>()
                + (row.len().saturating_sub(1) as f64) * sibling_gap;
            let mut cur_x = pad + (max_row_w - row_w) * 0.5;
            let cur_y = pad + (l as f64) * (box_h + layer_gap);
            for &node_idx in row {
                positions[node_idx] = (cur_x, cur_y);
                cur_x += widths[node_idx] + sibling_gap;
            }
        }
        (
            max_row_w + pad * 2.0,
            (max_layer as f64 + 1.0) * box_h + (max_layer as f64) * layer_gap + pad * 2.0,
        )
    };

    let back_count = is_back_edge.iter().filter(|&&b| b).count();
    if back_count > 0 {
        if g.horizontal {
            vh += (back_count as f64) * 24.0;
        } else {
            vw += (back_count as f64) * 26.0;
        }
    }

    let view_box = format!("0 0 {:.0} {:.0}", vw.max(220.0), vh.max(140.0));
    let node_fill = if dark { "#1e293b" } else { "#e8f2ff" };
    let node_stroke = if dark { "#818cf8" } else { "#93c5fd" };
    let node_text = if dark { "#f8fafc" } else { "#0f4c81" };
    let edge_col = if dark { "#94a3b8" } else { "#64748b" };
    let label_bg = if dark { "#0f172a" } else { "#ffffff" };

    let mut back_lane = 0usize;

    rsx! {
        div { class: "w-full overflow-x-auto bg-background/60 p-3",
            svg {
                class: "mx-auto max-h-[560px] select-none",
                style: "min-width: 280px;",
                view_box: "{view_box}",
                for (e_idx, e) in g.edges.iter().enumerate() {
                    {
                        let (x1, y1) = positions[e.from];
                        let (x2, y2) = positions[e.to];
                        let w1 = widths[e.from];
                        let w2 = widths[e.to];
                        let is_back = is_back_edge[e_idx];
                        let (d, mx, my, arrow_pts) = if is_back {
                            back_lane += 1;
                            let lane_offset = 24.0 + (back_lane as f64) * 22.0;
                            if g.horizontal {
                                let sx = x1 + w1 * 0.5;
                                let sy = y1 + box_h;
                                let ex = x2 + w2 * 0.5;
                                let ey = y2 + box_h;
                                let rail_y = vh - pad * 0.5 - (back_lane as f64) * 18.0;
                                let d = format!("M {sx:.1} {sy:.1} L {sx:.1} {rail_y:.1} L {ex:.1} {rail_y:.1} L {ex:.1} {ey:.1}");
                                let pts = format!("{ex},{ey} {},{} {},{}", ex - 4.0, ey + 7.0, ex + 4.0, ey + 7.0);
                                (d, (sx + ex) * 0.5, rail_y, pts)
                            } else {
                                let sx = x1 + w1;
                                let sy = y1 + box_h * 0.5;
                                let ex = x2 + w2;
                                let ey = y2 + box_h * 0.5;
                                let rail_x = (vw - pad * 0.4) - ((back_count - back_lane) as f64) * 22.0;
                                let d = format!("M {sx:.1} {sy:.1} L {rail_x:.1} {sy:.1} L {rail_x:.1} {ey:.1} L {ex:.1} {ey:.1}");
                                let pts = format!("{ex},{ey} {},{} {},{}", ex + 7.0, ey - 4.0, ex + 7.0, ey + 4.0);
                                let _ = lane_offset;
                                (d, rail_x, (sy + ey) * 0.5, pts)
                            }
                        } else if g.horizontal {
                            let sx = x1 + w1;
                            let sy = y1 + box_h * 0.5;
                            let ex = x2;
                            let ey = y2 + box_h * 0.5;
                            let dx = ((ex - sx).abs() * 0.5).max(24.0);
                            let d = format!("M {sx:.1} {sy:.1} C {:.1} {sy:.1}, {:.1} {ey:.1}, {ex:.1} {ey:.1}", sx + dx, ex - dx);
                            let pts = format!("{ex},{ey} {},{} {},{}", ex - 7.0, ey - 4.0, ex - 7.0, ey + 4.0);
                            (d, (sx + ex) * 0.5, (sy + ey) * 0.5, pts)
                        } else {
                            let sx = x1 + w1 * 0.5;
                            let sy = y1 + box_h;
                            let ex = x2 + w2 * 0.5;
                            let ey = y2;
                            let mid_y = (sy + ey) * 0.5;
                            let d = if (sx - ex).abs() < 2.0 {
                                format!("M {sx:.1} {sy:.1} L {ex:.1} {ey:.1}")
                            } else {
                                format!("M {sx:.1} {sy:.1} L {sx:.1} {mid_y:.1} L {ex:.1} {mid_y:.1} L {ex:.1} {ey:.1}")
                            };
                            let pts = format!("{ex},{ey} {},{} {},{}", ex - 4.0, ey - 7.0, ex + 4.0, ey - 7.0);
                            (d, (sx + ex) * 0.5, mid_y, pts)
                        };
                        let sw = if e.thick { "2.4" } else { "1.4" };
                        let dash = if e.dashed { "5 4" } else { "" };
                        rsx! {
                            g {
                                path {
                                    d: "{d}",
                                    fill: "none",
                                    stroke: "{edge_col}",
                                    stroke_width: "{sw}",
                                    stroke_dasharray: "{dash}",
                                    stroke_linejoin: "round",
                                }
                                if e.has_arrow {
                                    polygon {
                                        points: "{arrow_pts}",
                                        fill: "{edge_col}",
                                    }
                                }
                                if !e.label.is_empty() {
                                    rect {
                                        x: "{mx - (e.label.len() as f64 * 3.8 + 8.0)}",
                                        y: "{my - 10.0}",
                                        width: "{e.label.len() as f64 * 7.6 + 16.0}",
                                        height: "20",
                                        rx: "10",
                                        fill: "{label_bg}",
                                        stroke: "{node_stroke}",
                                        stroke_width: "1",
                                    }
                                    text {
                                        x: "{mx}",
                                        y: "{my + 3.5}",
                                        text_anchor: "middle",
                                        font_size: "11",
                                        fill: "{node_text}",
                                        "{e.label}"
                                    }
                                }
                            }
                        }
                    }
                }
                for (i, node) in g.nodes.iter().enumerate() {
                    {
                        let (x, y) = positions[i];
                        let bw = widths[i];
                        let cx = x + bw * 0.5;
                        let cy = y + box_h * 0.5;
                        rsx! {
                            g {
                                match node.shape {
                                    MermaidShape::Diamond => {
                                        let pts = format!("{cx},{y} {},{cy} {cx},{} {x},{cy}", x + bw, y + box_h);
                                        rsx! {
                                            polygon {
                                                points: "{pts}",
                                                fill: "{node_fill}",
                                                stroke: "{node_stroke}",
                                                stroke_width: "1.5",
                                            }
                                        }
                                    }
                                    MermaidShape::Circle => rsx! {
                                        ellipse {
                                            cx: "{cx}",
                                            cy: "{cy}",
                                            rx: "{bw * 0.5}",
                                            ry: "{box_h * 0.5}",
                                            fill: "{node_fill}",
                                            stroke: "{node_stroke}",
                                            stroke_width: "1.5",
                                        }
                                    },
                                    MermaidShape::Cylinder => rsx! {
                                        g {
                                            rect {
                                                x: "{x}",
                                                y: "{y + 6.0}",
                                                width: "{bw}",
                                                height: "{box_h - 12.0}",
                                                fill: "{node_fill}",
                                                stroke: "{node_stroke}",
                                                stroke_width: "1.5",
                                            }
                                            ellipse {
                                                cx: "{cx}",
                                                cy: "{y + box_h - 6.0}",
                                                rx: "{bw * 0.5}",
                                                ry: "6",
                                                fill: "{node_fill}",
                                                stroke: "{node_stroke}",
                                                stroke_width: "1.5",
                                            }
                                            ellipse {
                                                cx: "{cx}",
                                                cy: "{y + 6.0}",
                                                rx: "{bw * 0.5}",
                                                ry: "6",
                                                fill: "{node_fill}",
                                                stroke: "{node_stroke}",
                                                stroke_width: "1.5",
                                            }
                                        }
                                    },
                                    MermaidShape::Rounded | MermaidShape::Rect => {
                                        let rx = if node.shape == MermaidShape::Rounded { "20" } else { "8" };
                                        rsx! {
                                            rect {
                                                x: "{x}",
                                                y: "{y}",
                                                width: "{bw}",
                                                height: "{box_h}",
                                                rx: "{rx}",
                                                ry: "{rx}",
                                                fill: "{node_fill}",
                                                stroke: "{node_stroke}",
                                                stroke_width: "1.5",
                                            }
                                        }
                                    }
                                }
                                text {
                                    x: "{cx}",
                                    y: "{cy + 4.0}",
                                    text_anchor: "middle",
                                    font_size: "12",
                                    font_weight: "500",
                                    fill: "{node_text}",
                                    "{node.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
