use dioxus::prelude::*;
use mindvault_core::{
    parse_document_blocks, parse_inline_line, BlockKind, DocumentBlock, DocumentKind, InlineSpan,
    YamlEntry,
};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::components::ui::separator::Separator;
use ui::icons::{CloseIcon, InfoIcon, PlusIcon, SquareCheckIcon, SquareIcon, TagIcon};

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
        if k == DocumentKind::Markdown && m == EditorMode::Hybrid && ed {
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
                                    state.active_note_content.set(updated);
                                    state.is_dirty.set(true);
                                },
                            }
                        } else {
                            textarea {
                                value: "{content}",
                                placeholder: "Start writing...",
                                style: "font-size: {font_size}px;",
                                class: "flex-1 w-full min-h-[60vh] resize-none bg-transparent text-foreground font-mono leading-relaxed focus:outline-none placeholder:text-muted-foreground/35",
                                oninput: move |e| {
                                    state.active_note_content.set(e.value());
                                    state.is_dirty.set(true);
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
                    ScrollAreaViewport { class: "gpu-layer h-full w-full overflow-y-auto overflow-x-hidden",
                        div {
                            style: "{width_style} font-size: {font_size}px;",
                            class: "px-10 py-8 mx-auto min-h-full flex flex-col",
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
                rsx! { h1 { class: "text-2xl font-bold tracking-tight pb-1 border-b border-border", "{text}" } }
            }
            2 => rsx! { h2 { class: "text-xl font-semibold tracking-tight pt-1", "{text}" } },
            3 => rsx! { h3 { class: "text-lg font-semibold", "{text}" } },
            _ => rsx! { h4 { class: "text-base font-semibold text-foreground/90", "{text}" } },
        },
        BlockKind::Paragraph { spans } => rsx! {
            p { class: "text-sm leading-relaxed text-foreground/90",
                {render_inline_spans(spans, state)}
            }
        },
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

fn render_inline_spans(spans: &[InlineSpan], mut state: WorkspaceState) -> Element {
    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => rsx! { "{t}" },
                InlineSpan::Bold(t) => rsx! { strong { class: "font-semibold text-foreground", "{t}" } },
                InlineSpan::Italic(t) => rsx! { em { class: "italic", "{t}" } },
                InlineSpan::Strikethrough(t) => rsx! { del { class: "line-through text-muted-foreground", "{t}" } },
                InlineSpan::Highlight(t) => rsx! {
                    mark { class: "rounded bg-yellow-400/25 px-1 text-foreground", "{t}" }
                },
                InlineSpan::Code(c) => rsx! {
                    code { class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-primary", "{c}" }
                },
                InlineSpan::Tag(tag) => rsx! {
                    span { class: "inline-flex items-center rounded-full bg-primary/15 px-2 py-0.5 text-xs font-medium text-primary",
                        "#{tag}"
                    }
                },
                InlineSpan::WikiLink(target) => {
                    let target_owned = target.clone();
                    rsx! {
                        button {
                            r#type: "button",
                            class: "text-primary underline decoration-primary/40 underline-offset-2 font-medium hover:decoration-primary cursor-pointer",
                            onclick: move |e| {
                                e.stop_propagation();
                                state.open_wikilink(&target_owned);
                            },
                            "[[{target}]]"
                        }
                    }
                }
                InlineSpan::Embed(target) => {
                    let target_owned = target.clone();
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

/// Rebuild note content with updated `tags` in YAML frontmatter while keeping body intact.
fn rebuild_with_tags(fm_raw: &str, new_tags: &[String], body: &str) -> String {
    if fm_raw.is_empty() {
        if new_tags.is_empty() {
            return body.to_string();
        }
        let mut out = String::from("---\ntags:\n");
        for tag in new_tags {
            out.push_str(&format!("  - {tag}\n"));
        }
        out.push_str("---\n");
        out.push_str(body);
        return out;
    }

    let inner = fm_raw
        .trim_start_matches("---\r\n")
        .trim_start_matches("---\n")
        .trim_end_matches(&['\r', '\n'][..]);
    let inner = inner.strip_suffix("---").unwrap_or(inner).trim_end();

    let mut kept_lines = Vec::new();
    let mut in_tags = false;
    for line in inner.lines() {
        let t = line.trim();
        if t.starts_with("tags:") {
            in_tags = true;
            continue;
        }
        if in_tags {
            if t.starts_with("- ") {
                continue;
            }
            if t.contains(':') {
                in_tags = false;
            }
        }
        kept_lines.push(line.to_string());
    }

    if kept_lines.is_empty() && new_tags.is_empty() {
        return body.to_string();
    }

    let mut out = String::from("---\n");
    for l in kept_lines {
        out.push_str(&l);
        out.push('\n');
    }
    if !new_tags.is_empty() {
        out.push_str("tags:\n");
        for tag in new_tags {
            out.push_str(&format!("  - {tag}\n"));
        }
    }
    out.push_str("---\n");
    out.push_str(body);
    out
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

        out.push(NotepadSegment::Line(i));
        i += 1;
    }

    out
}

/// Real-time line-by-line Obsidian Markdown notepad editor:
/// Title (above) -> Optional Tags (styled links) -> Line-by-line editable body.
#[component]
fn MarkdownNotepadEditor(font_size: u32, mut editing_line: Signal<Option<usize>>) -> Element {
    let state = use_context::<WorkspaceState>();
    let content = (state.active_note_content)();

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

    let segments = group_markdown_lines(&lines, editing_line());

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0",
            // Optional Tags row (styled clickable pills + inline add)
            NoteTagsBar {
                fm_raw: fm_raw.clone(),
                tags,
                body,
            }

            // Main Content: Obsidian notepad with grouped tables/codeblocks/callouts
            div { class: "mt-3 space-y-0.5",
                for segment in segments {
                    match segment {
                        NotepadSegment::Table { start, headers, rows } => rsx! {
                            div {
                                key: "table-{start}",
                                class: "my-2 overflow-x-auto",
                                table { class: "w-full text-left border-collapse",
                                    style: "font-size: {font_size}px;",
                                    thead {
                                        tr { class: "border-b border-border",
                                            for cell in headers {
                                                th {
                                                    class: "py-2 pr-6 font-semibold text-foreground cursor-text",
                                                    onclick: move |_| editing_line.set(Some(start)),
                                                    {render_inline_spans(&cell, state)}
                                                }
                                            }
                                        }
                                    }
                                    tbody { class: "divide-y divide-border/60",
                                        for (row_idx, row) in rows {
                                            tr {
                                                class: "cursor-text",
                                                onclick: move |_| editing_line.set(Some(row_idx)),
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
                        },
                        NotepadSegment::CodeBlock { start, language, code } => rsx! {
                            div {
                                key: "code-{start}",
                                class: "my-2 rounded-md border border-border bg-muted/50 overflow-hidden cursor-text",
                                onclick: move |_| editing_line.set(Some(start)),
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
                        NotepadSegment::Callout { start, kind, title, body } => {
                            let (box_cls, title_cls) = callout_style(&kind);
                            rsx! {
                                div {
                                    key: "callout-{start}",
                                    class: "my-2 rounded-lg border-l-4 px-4 py-3 space-y-1.5 cursor-text {box_cls}",
                                    onclick: move |_| editing_line.set(Some(start)),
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
                        NotepadSegment::Line(idx) => {
                            let is_editing = editing_line() == Some(idx);
                            let line_val = lines[idx].clone();
                            let in_code_fence = fence_flags[idx];

                        if is_editing {
                            let approx_rows = ((line_val.chars().count() / 76) + 1).clamp(1, 8);
                            let line_cls = active_line_editor_class(&line_val, in_code_fence);
                            let show_live_preview = !in_code_fence && line_has_inline_markdown(&line_val);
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
                                                Key::Tab => {
                                                    e.prevent_default();
                                                    mutate_body_lines(state, |ls| {
                                                        if idx < ls.len() {
                                                            ls[idx] = format!("  {}", ls[idx]);
                                                        }
                                                    });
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
                                    class: "py-0.5 cursor-text min-h-[1.65em]",
                                    onclick: move |_| {
                                        editing_line.set(Some(idx));
                                    },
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

#[component]
fn NoteTagsBar(fm_raw: String, tags: Vec<String>, body: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mut adding = use_signal(|| false);
    let mut tag_draft = use_signal(String::new);

    rsx! {
        div { class: "flex flex-wrap items-center gap-1.5 pb-3 mb-2 border-b border-border/50 min-h-7",
            TagIcon { size: 13, class: "text-muted-foreground/70 shrink-0 mr-0.5" }
            for tag in tags.iter() {
                {
                    let tag_search = tag.clone();
                    let tag_remove = tag.clone();
                    let fm_rem = fm_raw.clone();
                    let tags_rem = tags.clone();
                    let body_rem = body.clone();
                    rsx! {
                        span { class: "group inline-flex items-center gap-1 rounded-full bg-primary/15 px-2 py-0.5 text-xs font-medium text-primary",
                            button {
                                r#type: "button",
                                class: "hover:underline cursor-pointer",
                                title: "Search #{tag_search}",
                                onclick: move |_| {
                                    state.search_query.set(format!("#{tag_search}"));
                                    state.left_sidebar_open.set(true);
                                    state.left_panel.set(LeftPanel::Search);
                                },
                                "#{tag}"
                            }
                            button {
                                r#type: "button",
                                title: "Remove tag",
                                class: "opacity-60 hover:opacity-100 hover:text-destructive cursor-pointer",
                                onclick: move |_| {
                                    let next: Vec<String> = tags_rem
                                        .iter()
                                        .filter(|t| *t != &tag_remove)
                                        .cloned()
                                        .collect();
                                    let updated = rebuild_with_tags(&fm_rem, &next, &body_rem);
                                    state.active_note_content.set(updated);
                                    state.is_dirty.set(true);
                                },
                                CloseIcon { size: 11 }
                            }
                        }
                    }
                }
            }

            if adding() {
                input {
                    r#type: "text",
                    placeholder: "tag-name",
                    autofocus: true,
                    onmounted: move |evt| async move {
                        let _ = evt.set_focus(true).await;
                    },
                    class: "h-6 w-28 rounded-full border border-border bg-muted/40 px-2.5 text-xs text-foreground outline-none focus:ring-1 focus:ring-primary",
                    value: "{tag_draft}",
                    oninput: move |e| tag_draft.set(e.value()),
                    onblur: move |_| {
                        adding.set(false);
                        tag_draft.set(String::new());
                    },
                    onkeydown: move |e: KeyboardEvent| {
                        if e.key() == Key::Enter {
                            let clean = tag_draft().trim().trim_start_matches('#').to_string();
                            if !clean.is_empty() && !tags.contains(&clean) {
                                let mut next = tags.clone();
                                next.push(clean);
                                let updated = rebuild_with_tags(&fm_raw, &next, &body);
                                state.active_note_content.set(updated);
                                state.is_dirty.set(true);
                            }
                            adding.set(false);
                            tag_draft.set(String::new());
                        } else if e.key() == Key::Escape {
                            adding.set(false);
                            tag_draft.set(String::new());
                        }
                    },
                }
            } else {
                button {
                    r#type: "button",
                    class: "inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] text-muted-foreground hover:text-foreground hover:bg-muted/50 transition-colors cursor-pointer",
                    onclick: move |_| adding.set(true),
                    PlusIcon { size: 11 }
                    "Add tag"
                }
            }
        }
    }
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

    if let Some(h) = trimmed
        .strip_prefix("###### ")
        .or_else(|| trimmed.strip_prefix("##### "))
        .or_else(|| trimmed.strip_prefix("#### "))
    {
        return rsx! { h4 { class: "text-base font-semibold text-foreground/90", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("### ") {
        return rsx! { h3 { class: "text-lg font-semibold text-foreground", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("## ") {
        return rsx! { h2 { class: "text-xl font-semibold tracking-tight text-foreground", "{h}" } };
    }
    if let Some(h) = trimmed.strip_prefix("# ") {
        return rsx! { h1 { class: "text-2xl font-bold tracking-tight text-foreground border-b border-border/60 pb-1", "{h}" } };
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
    rsx! {
        div {
            style: "font-size: {font_size}px;",
            class: "leading-relaxed text-foreground/90",
            {render_inline_spans(&spans, state)}
        }
    }
}
