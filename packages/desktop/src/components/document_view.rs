use dioxus::prelude::*;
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

/// Format a WikiLink (`[[target|alias]]` or `[[target#heading]]`) the way Obsidian renders it.
fn format_wikilink_display(raw: &str) -> String {
    if let Some((_, alias)) = raw.split_once('|') {
        let alias = alias.trim();
        if !alias.is_empty() {
            return alias.to_string();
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
    if tracked_note() != active_note {
        tracked_note.set(active_note);
        collapsed_headings.write().clear();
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

            // Main Content: Obsidian notepad with grouped tables/codeblocks/callouts
            div { class: "mt-3 space-y-0.5",
                for segment in segments {
                    match segment {
                        NotepadSegment::Table { start, headers, rows } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                                rsx! {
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
                                }
                            }
                        },
                        NotepadSegment::CodeBlock { start, language, code } => {
                            if hidden_by_heading.get(start).copied().unwrap_or(false) {
                                rsx! {}
                            } else {
                                rsx! {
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
                                    class: "group relative py-0.5 cursor-text min-h-[1.65em]",
                                    onclick: move |_| {
                                        editing_line.set(Some(idx));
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
