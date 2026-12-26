use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

/// Supported document formats for vault scanning and previewing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DocumentKind {
    Markdown,
    Yaml,
    Json,
    Csv,
    Code,
    Text,
    Pdf,
    Canvas,
    Database,
    Image,
    Audio,
    Video,
}

impl DocumentKind {
    /// Detect document kind from a file path extension.
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "md" | "markdown" | "mdx" => Some(Self::Markdown),
            "yaml" | "yml" => Some(Self::Yaml),
            "json" | "jsonc" => Some(Self::Json),
            "csv" | "tsv" => Some(Self::Csv),
            "rs" | "py" | "js" | "jsx" | "ts" | "tsx" | "html" | "htm" | "css" | "scss"
            | "sql" | "sh" | "bash" | "ps1" | "toml" | "ini" | "env" | "xml" | "c" | "cpp"
            | "h" | "hpp" | "go" | "java" | "kt" | "swift" | "rb" | "php" | "lua" => {
                Some(Self::Code)
            }
            "txt" | "log" | "conf" | "cfg" => Some(Self::Text),
            "pdf" => Some(Self::Pdf),
            "canvas" => Some(Self::Canvas),
            "dbschema" | "erd" => Some(Self::Database),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => Some(Self::Image),
            "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" | "opus" => Some(Self::Audio),
            "mp4" | "webm" | "mov" | "mkv" | "avi" => Some(Self::Video),
            _ => None,
        }
    }

    /// Short uppercase badge label for UI display.
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::Markdown => "MD",
            Self::Yaml => "YAML",
            Self::Json => "JSON",
            Self::Csv => "CSV",
            Self::Code => "CODE",
            Self::Text => "TXT",
            Self::Pdf => "PDF",
            Self::Canvas => "CANVAS",
            Self::Database => "DB",
            Self::Image => "IMG",
            Self::Audio => "AUDIO",
            Self::Video => "VIDEO",
        }
    }

    /// Whether this document format can be edited inline and saved back to disk.
    pub const fn is_editable(self) -> bool {
        !matches!(self, Self::Pdf | Self::Image | Self::Audio | Self::Video)
    }

    /// Whether this format stores binary/media data rather than UTF-8 text.
    pub const fn is_binary(self) -> bool {
        matches!(self, Self::Pdf | Self::Image | Self::Audio | Self::Video)
    }

    /// Whether this format is a visual/playable media asset.
    pub const fn is_media(self) -> bool {
        matches!(self, Self::Image | Self::Audio | Self::Video)
    }

    /// MIME type for embedding local media assets in the viewer.
    pub fn mime_type_for_path(path: &Path) -> &'static str {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            "bmp" => "image/bmp",
            "ico" => "image/x-icon",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "ogg" | "opus" => "audio/ogg",
            "flac" => "audio/flac",
            "m4a" | "aac" => "audio/mp4",
            "mp4" => "video/mp4",
            "webm" => "video/webm",
            "mov" => "video/quicktime",
            "mkv" => "video/x-matroska",
            "avi" => "video/x-msvideo",
            "pdf" => "application/pdf",
            _ => "application/octet-stream",
        }
    }
}

/// A key-value entry parsed from YAML frontmatter or a YAML document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YamlEntry {
    pub key: String,
    pub value: String,
    pub items: Vec<String>,
}

/// Inline formatting span inside a Markdown paragraph or list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Strikethrough(String),
    Highlight(String),
    Code(String),
    Math(String),
    Superscript(String),
    Subscript(String),
    Kbd(String),
    FootnoteRef(String),
    Html(String),
    WikiLink(String),
    Embed(String),
    Tag(String),
    Link { label: String, url: String },
}

/// A single item inside a Markdown list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub checked: Option<bool>,
    pub spans: Vec<InlineSpan>,
}

/// Semantic kind of a parsed document block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Frontmatter {
        entries: Vec<YamlEntry>,
    },
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        spans: Vec<InlineSpan>,
    },
    List {
        ordered: bool,
        items: Vec<ListItem>,
    },
    Blockquote {
        text: String,
    },
    Callout {
        kind: String,
        title: String,
        body: String,
    },
    Table {
        headers: Vec<Vec<InlineSpan>>,
        rows: Vec<Vec<Vec<InlineSpan>>>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    HorizontalRule,
    YamlSection {
        entries: Vec<YamlEntry>,
    },
    PlainText {
        text: String,
    },
}

/// A sliceable block of a document, mapping its preview representation back to its exact raw byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentBlock {
    pub id: usize,
    pub raw_start: usize,
    pub raw_end: usize,
    pub raw: String,
    pub kind: BlockKind,
}

/// Splice an edited block's raw text back into the full document string.
pub fn replace_block_raw(content: &str, raw_start: usize, raw_end: usize, new_raw: &str) -> String {
    let start = raw_start.min(content.len());
    let end = raw_end.min(content.len()).max(start);
    let mut out = String::with_capacity(content.len() - (end - start) + new_raw.len());
    out.push_str(&content[..start]);
    out.push_str(new_raw);
    out.push_str(&content[end..]);
    out
}

/// Name shown for a document in the UI.
///
/// Markdown notes keep their folder path but drop the `.md` suffix: the
/// extension is a storage detail the user never needs to see. Other document
/// types keep their extension so a PDF or YAML file stays recognisable.
///
/// ```
/// use std::path::Path;
/// use mindvault_core::display_rel_path;
/// assert_eq!(display_rel_path(Path::new("Notes/Rust.md")), "Notes/Rust");
/// assert_eq!(display_rel_path(Path::new("Notes/spec.yaml")), "Notes/spec.yaml");
/// ```
pub fn display_rel_path(path: &std::path::Path) -> String {
    let is_markdown = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"));

    let shown = if is_markdown {
        match (path.parent(), path.file_stem()) {
            (Some(parent), Some(stem)) => parent.join(stem),
            (None, Some(stem)) => std::path::PathBuf::from(stem),
            _ => path.to_path_buf(),
        }
    } else {
        path.to_path_buf()
    };

    shown.to_string_lossy().replace('\\', "/")
}

/// Parse one Markdown line into inline spans, for live-preview rendering of
/// the lines around the caret.
///
/// Returns `None` when the line is not plain paragraph text (a list marker,
/// heading, quote, fence, …) so callers fall back to showing its raw source —
/// those constructs belong to block-level editing, not inline rendering.
pub fn parse_inline_line(line: &str) -> Option<Vec<InlineSpan>> {
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut strikethrough = false;
    let mut link_url: Option<String> = None;
    let mut link_label = String::new();
    let mut html_capture: Option<(String, String, String)> = None; // (tag_name, raw_html, inner_text)

    for event in Parser::new_ext(line, options) {
        if let Some((ref tag_name, ref mut raw_html, ref mut inner_text)) = html_capture {
            match event {
                Event::Text(t) | Event::Code(t) => {
                    raw_html.push_str(&t);
                    inner_text.push_str(&t);
                    continue;
                }
                Event::InlineHtml(h) | Event::Html(h) => {
                    raw_html.push_str(&h);
                    let close_pat = format!("</{tag_name}>");
                    if h.trim().to_ascii_lowercase() == close_pat {
                        let (tname, full_html, inner) = html_capture.take().expect("just matched");
                        if tname == "kbd" {
                            spans.push(InlineSpan::Kbd(inner.trim().to_string()));
                        } else {
                            spans.push(InlineSpan::Html(full_html));
                        }
                    }
                    continue;
                }
                _ => {
                    if let Some((_, full_html, _)) = html_capture.take() {
                        spans.push(InlineSpan::Html(full_html));
                    }
                }
            }
        }

        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {}
                Tag::Strong => {
                    flush_plain(&mut plain, &mut spans);
                    bold = true;
                }
                Tag::Emphasis => {
                    flush_plain(&mut plain, &mut spans);
                    italic = true;
                }
                Tag::Strikethrough => {
                    flush_plain(&mut plain, &mut spans);
                    strikethrough = true;
                }
                Tag::Link { dest_url, .. } => {
                    flush_plain(&mut plain, &mut spans);
                    link_url = Some(dest_url.to_string());
                    link_label.clear();
                }
                Tag::Superscript | Tag::Subscript => {}
                _ => return None,
            },
            Event::End(TagEnd::Strong) => bold = false,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::End(TagEnd::Strikethrough) => strikethrough = false,
            Event::End(TagEnd::Link) => {
                if let Some(url) = link_url.take() {
                    spans.push(InlineSpan::Link {
                        label: std::mem::take(&mut link_label),
                        url,
                    });
                }
            }
            Event::End(_) => {}
            Event::Text(t) => {
                if link_url.is_some() {
                    link_label.push_str(&t);
                } else if strikethrough {
                    spans.push(InlineSpan::Strikethrough(t.to_string()));
                } else if bold {
                    spans.push(InlineSpan::Bold(t.to_string()));
                } else if italic {
                    spans.push(InlineSpan::Italic(t.to_string()));
                } else {
                    plain.push_str(&t);
                }
            }
            Event::Code(c) => {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Code(c.to_string()));
            }
            Event::SoftBreak | Event::HardBreak => {
                flush_plain(&mut plain, &mut spans);
                plain.push('\n');
            }
            Event::Html(h) | Event::InlineHtml(h) => {
                flush_plain(&mut plain, &mut spans);
                let trimmed = h.trim();
                if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
                    continue;
                }
                if trimmed.starts_with('<') && !trimmed.starts_with("</") && !trimmed.ends_with("/>") {
                    let tag_name: String = trimmed[1..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric())
                        .collect::<String>()
                        .to_ascii_lowercase();
                    if !tag_name.is_empty() && !matches!(tag_name.as_str(), "br" | "hr" | "img") {
                        let close_pat = format!("</{tag_name}>");
                        if trimmed.to_ascii_lowercase().contains(&close_pat) {
                            spans.push(InlineSpan::Html(h.to_string()));
                        } else {
                            html_capture = Some((tag_name, h.to_string(), String::new()));
                        }
                        continue;
                    }
                }
                spans.push(InlineSpan::Html(h.to_string()));
            }
            _ => {}
        }
    }
    flush_plain(&mut plain, &mut spans);
    Some(spans)
}

fn flush_plain(plain: &mut String, spans: &mut Vec<InlineSpan>) {
    if plain.is_empty() {
        return;
    }
    let text = std::mem::take(plain);
    split_obsidian_inline(&text, spans);
}

/// Split plain text into Obsidian inline tokens (`![[embed]]`, `[[wikilink]]`, `==highlight==`, `#tag`).
fn split_obsidian_inline(text: &str, out: &mut Vec<InlineSpan>) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    while i < len {
        // ![[embed]]
        if text[i..].starts_with("![[") {
            if let Some(end_rel) = text[i + 3..].find("]]") {
                if i > plain_start {
                    out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                }
                let target = text[i + 3..i + 3 + end_rel].trim().to_string();
                out.push(InlineSpan::Embed(target));
                i = i + 3 + end_rel + 2;
                plain_start = i;
                continue;
            }
        }
        // [[wikilink]]
        if text[i..].starts_with("[[") {
            if let Some(end_rel) = text[i + 2..].find("]]") {
                if i > plain_start {
                    out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                }
                let target = text[i + 2..i + 2 + end_rel].trim().to_string();
                out.push(InlineSpan::WikiLink(target));
                i = i + 2 + end_rel + 2;
                plain_start = i;
                continue;
            }
        }
        // ==highlight==
        if text[i..].starts_with("==") {
            if let Some(end_rel) = text[i + 2..].find("==") {
                if end_rel > 0 {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    let inner = text[i + 2..i + 2 + end_rel].to_string();
                    out.push(InlineSpan::Highlight(inner));
                    i = i + 2 + end_rel + 2;
                    plain_start = i;
                    continue;
                }
            }
        }
        // $inline math$ (must not start with $$ and must have non-whitespace inner boundaries)
        if bytes[i] == b'$' && !text[i..].starts_with("$$") {
            if let Some(end_rel) = text[i + 1..].find('$') {
                let inner = &text[i + 1..i + 1 + end_rel];
                if !inner.is_empty()
                    && !inner.contains('\n')
                    && !inner.starts_with(char::is_whitespace)
                    && !inner.ends_with(char::is_whitespace)
                {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    out.push(InlineSpan::Math(inner.to_string()));
                    i = i + 1 + end_rel + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // [^footnote]
        if text[i..].starts_with("[^") {
            if let Some(end_rel) = text[i + 2..].find(']') {
                let id = text[i + 2..i + 2 + end_rel].trim();
                if !id.is_empty() && !id.contains('\n') {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    out.push(InlineSpan::FootnoteRef(id.to_string()));
                    i = i + 2 + end_rel + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // <kbd>key</kbd> or paired inline HTML (<tag...>inner</tag>) or self-closing (<br>, <hr>, <img...>)
        if bytes[i] == b'<' {
            if text[i..].starts_with("<kbd>") {
                if let Some(end_rel) = text[i + 5..].find("</kbd>") {
                    let inner = text[i + 5..i + 5 + end_rel].trim();
                    if !inner.is_empty() {
                        if i > plain_start {
                            out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                        }
                        out.push(InlineSpan::Kbd(inner.to_string()));
                        i = i + 5 + end_rel + 6;
                        plain_start = i;
                        continue;
                    }
                }
            } else if let Some(gt_rel) = text[i + 1..].find('>') {
                let tag_inside = &text[i + 1..i + 1 + gt_rel];
                let tag_name = tag_inside
                    .trim()
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '/')
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if !tag_name.is_empty() && tag_name.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    let close_pat = format!("</{tag_name}>");
                    let after_open = i + 1 + gt_rel + 1;
                    if tag_inside.trim_end().ends_with('/')
                        || matches!(tag_name.as_str(), "br" | "hr" | "img")
                    {
                        if i > plain_start {
                            out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                        }
                        out.push(InlineSpan::Html(text[i..after_open].to_string()));
                        i = after_open;
                        plain_start = i;
                        continue;
                    } else if let Some(close_rel) = text[after_open..].to_ascii_lowercase().find(&close_pat) {
                        let end_pos = after_open + close_rel + close_pat.len();
                        if i > plain_start {
                            out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                        }
                        out.push(InlineSpan::Html(text[i..end_pos].to_string()));
                        i = end_pos;
                        plain_start = i;
                        continue;
                    }
                }
            }
        }
        // ^superscript^
        if bytes[i] == b'^' {
            if let Some(end_rel) = text[i + 1..].find('^') {
                let inner = &text[i + 1..i + 1 + end_rel];
                if !inner.is_empty() && !inner.contains('\n') && !inner.contains(' ') {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    out.push(InlineSpan::Superscript(inner.to_string()));
                    i = i + 1 + end_rel + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // ~subscript~ (not ~~strikethrough~~)
        if bytes[i] == b'~' && !text[i..].starts_with("~~") {
            if let Some(end_rel) = text[i + 1..].find('~') {
                let inner = &text[i + 1..i + 1 + end_rel];
                if !inner.is_empty() && !inner.contains('\n') && !inner.contains(' ') {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    out.push(InlineSpan::Subscript(inner.to_string()));
                    i = i + 1 + end_rel + 1;
                    plain_start = i;
                    continue;
                }
            }
        }
        // #tag (only at start of text or after whitespace)
        if bytes[i] == b'#' {
            let at_boundary = i == 0 || bytes[i - 1].is_ascii_whitespace();
            if at_boundary && i + 1 < len {
                let rest = &text[i + 1..];
                let tag_len = rest
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-' || *b == b'/')
                    .count();
                if tag_len > 0 && !rest.as_bytes()[0].is_ascii_digit() {
                    if i > plain_start {
                        out.push(InlineSpan::Text(text[plain_start..i].to_string()));
                    }
                    out.push(InlineSpan::Tag(rest[..tag_len].to_string()));
                    i = i + 1 + tag_len;
                    plain_start = i;
                    continue;
                }
            }
        }
        i += text[i..].chars().next().map_or(1, char::len_utf8);
    }

    if plain_start < len {
        out.push(InlineSpan::Text(text[plain_start..].to_string()));
    }
}

/// Parse any supported document into previewable, individually editable blocks.
pub fn parse_document_blocks(kind: DocumentKind, content: &str) -> Vec<DocumentBlock> {
    match kind {
        DocumentKind::Markdown => parse_markdown_blocks(content),
        DocumentKind::Yaml => parse_yaml_blocks(content),
        DocumentKind::Json => parse_json_blocks(content),
        DocumentKind::Csv => parse_csv_blocks(content),
        DocumentKind::Code => parse_code_blocks(content),
        DocumentKind::Text | DocumentKind::Pdf | DocumentKind::Canvas | DocumentKind::Database => {
            parse_plaintext_blocks(content)
        }
        DocumentKind::Image | DocumentKind::Audio | DocumentKind::Video => Vec::new(),
    }
}

fn parse_markdown_blocks(content: &str) -> Vec<DocumentBlock> {
    let mut blocks = Vec::new();
    let mut body_offset = 0usize;

    if let Some((fm_end, entries)) = extract_frontmatter(content) {
        blocks.push(DocumentBlock {
            id: blocks.len(),
            raw_start: 0,
            raw_end: fm_end,
            raw: content[..fm_end].to_string(),
            kind: BlockKind::Frontmatter { entries },
        });
        body_offset = fm_end;
    }

    let body = &content[body_offset..];
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let parser = Parser::new_ext(body, options).into_offset_iter();

    let mut depth = 0usize;
    let mut top_start = 0usize;
    let mut current_tag: Option<Tag<'_>> = None;
    let mut text_buf = String::new();
    let mut inline_spans: Vec<InlineSpan> = Vec::new();
    let mut bold = false;
    let mut italic = false;
    let mut strikethrough = false;
    let mut link_url: Option<String> = None;
    let mut link_label = String::new();

    let mut list_ordered = false;
    let mut list_items: Vec<ListItem> = Vec::new();
    let mut item_checked: Option<bool> = None;
    let mut item_spans: Vec<InlineSpan> = Vec::new();
    let mut plain_buf = String::new();

    let mut table_headers: Vec<Vec<InlineSpan>> = Vec::new();
    let mut table_rows: Vec<Vec<Vec<InlineSpan>>> = Vec::new();
    let mut current_row: Vec<Vec<InlineSpan>> = Vec::new();
    let mut cell_spans: Vec<InlineSpan> = Vec::new();
    let mut in_table_head = false;
    let mut in_table_cell = false;

    for (event, range) in parser {
        match event {
            Event::Start(tag) => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                    );
                    plain_buf.clear();
                }
                if depth == 0 {
                    top_start = range.start;
                    current_tag = Some(tag.clone());
                    text_buf.clear();
                    inline_spans.clear();
                    list_items.clear();
                    table_headers.clear();
                    table_rows.clear();
                    if let Tag::List(start_num) = tag {
                        list_ordered = start_num.is_some();
                    }
                } else {
                    match &tag {
                        Tag::Strong => bold = true,
                        Tag::Emphasis => italic = true,
                        Tag::Strikethrough => strikethrough = true,
                        Tag::Link { dest_url, .. } => {
                            link_url = Some(dest_url.to_string());
                            link_label.clear();
                        }
                        Tag::Item => {
                            item_checked = None;
                            item_spans.clear();
                        }
                        Tag::TableHead => {
                            in_table_head = true;
                            current_row.clear();
                        }
                        Tag::TableRow => {
                            current_row.clear();
                        }
                        Tag::TableCell => {
                            in_table_cell = true;
                            cell_spans.clear();
                        }
                        _ => {}
                    }
                }
                depth += 1;
            }
            Event::End(tag_end) => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                    );
                    plain_buf.clear();
                }
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let abs_start = body_offset + top_start;
                    let abs_end = body_offset + range.end;
                    let raw = content[abs_start..abs_end].to_string();

                    let kind = match (&current_tag, tag_end) {
                        (Some(Tag::Heading { level, .. }), TagEnd::Heading(_)) => {
                            BlockKind::Heading {
                                level: heading_level_to_u8(*level),
                                text: text_buf.trim().to_string(),
                            }
                        }
                        (Some(Tag::CodeBlock(cb_kind)), TagEnd::CodeBlock) => {
                            let lang = match cb_kind {
                                pulldown_cmark::CodeBlockKind::Fenced(info) => {
                                    let l = info.trim();
                                    if l.is_empty() {
                                        None
                                    } else {
                                        Some(l.to_string())
                                    }
                                }
                                pulldown_cmark::CodeBlockKind::Indented => None,
                            };
                            BlockKind::CodeBlock {
                                language: lang,
                                code: text_buf.trim_end_matches('\n').to_string(),
                            }
                        }
                        (Some(Tag::BlockQuote(_)), TagEnd::BlockQuote(_)) => {
                            parse_callout_or_blockquote(text_buf.trim())
                        }
                        (Some(Tag::List(_)), TagEnd::List(_)) => BlockKind::List {
                            ordered: list_ordered,
                            items: std::mem::take(&mut list_items),
                        },
                        (Some(Tag::Table(_)), TagEnd::Table) => BlockKind::Table {
                            headers: std::mem::take(&mut table_headers),
                            rows: std::mem::take(&mut table_rows),
                        },
                        _ => BlockKind::Paragraph {
                            spans: std::mem::take(&mut inline_spans),
                        },
                    };

                    blocks.push(DocumentBlock {
                        id: blocks.len(),
                        raw_start: abs_start,
                        raw_end: abs_end,
                        raw,
                        kind,
                    });
                    current_tag = None;
                } else {
                    match tag_end {
                        TagEnd::Strong => bold = false,
                        TagEnd::Emphasis => italic = false,
                        TagEnd::Strikethrough => strikethrough = false,
                        TagEnd::Link => {
                            if let Some(url) = link_url.take() {
                                let span = InlineSpan::Link {
                                    label: std::mem::take(&mut link_label),
                                    url,
                                };
                                push_span(
                                    &current_tag,
                                    in_table_cell,
                                    &mut inline_spans,
                                    &mut item_spans,
                                    &mut cell_spans,
                                    span,
                                );
                            }
                        }
                        TagEnd::Item => {
                            list_items.push(ListItem {
                                checked: item_checked.take(),
                                spans: std::mem::take(&mut item_spans),
                            });
                        }
                        TagEnd::TableCell => {
                            in_table_cell = false;
                            current_row.push(std::mem::take(&mut cell_spans));
                        }
                        TagEnd::TableHead => {
                            in_table_head = false;
                            table_headers = std::mem::take(&mut current_row);
                        }
                        TagEnd::TableRow => {
                            if !in_table_head {
                                table_rows.push(std::mem::take(&mut current_row));
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::Text(t) => {
                text_buf.push_str(&t);
                if link_url.is_some() {
                    link_label.push_str(&t);
                } else if strikethrough {
                    push_span(
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                        InlineSpan::Strikethrough(t.to_string()),
                    );
                } else if bold {
                    push_span(
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                        InlineSpan::Bold(t.to_string()),
                    );
                } else if italic {
                    push_span(
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                        InlineSpan::Italic(t.to_string()),
                    );
                } else {
                    plain_buf.push_str(&t);
                }
            }
            Event::Code(c) => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                    );
                    plain_buf.clear();
                }
                text_buf.push_str(&c);
                push_span(
                    &current_tag,
                    in_table_cell,
                    &mut inline_spans,
                    &mut item_spans,
                    &mut cell_spans,
                    InlineSpan::Code(c.to_string()),
                );
            }
            Event::SoftBreak | Event::HardBreak => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        in_table_cell,
                        &mut inline_spans,
                        &mut item_spans,
                        &mut cell_spans,
                    );
                    plain_buf.clear();
                }
                text_buf.push('\n');
                push_span(
                    &current_tag,
                    in_table_cell,
                    &mut inline_spans,
                    &mut item_spans,
                    &mut cell_spans,
                    InlineSpan::Text(" ".to_string()),
                );
            }
            Event::TaskListMarker(checked) => {
                item_checked = Some(checked);
            }
            Event::Rule => {
                let abs_start = body_offset + range.start;
                let abs_end = body_offset + range.end;
                blocks.push(DocumentBlock {
                    id: blocks.len(),
                    raw_start: abs_start,
                    raw_end: abs_end,
                    raw: content[abs_start..abs_end].to_string(),
                    kind: BlockKind::HorizontalRule,
                });
            }
            _ => {}
        }
    }

    blocks
}

fn parse_callout_or_blockquote(text: &str) -> BlockKind {
    let mut lines = text.lines();
    if let Some(first_line) = lines.next() {
        let trimmed = first_line.trim();
        if let Some(after_open) = trimmed.strip_prefix("[!") {
            if let Some(close_idx) = after_open.find(']') {
                let kind = after_open[..close_idx].trim().to_ascii_uppercase();
                if !kind.is_empty() {
                    let custom_title = after_open[close_idx + 1..].trim();
                    let title = if custom_title.is_empty() {
                        let mut chars = kind.to_ascii_lowercase().chars().collect::<Vec<_>>();
                        if let Some(first) = chars.first_mut() {
                            *first = first.to_ascii_uppercase();
                        }
                        chars.into_iter().collect()
                    } else {
                        custom_title.to_string()
                    };
                    let body = lines.collect::<Vec<_>>().join("\n").trim().to_string();
                    return BlockKind::Callout { kind, title, body };
                }
            }
        }
    }
    BlockKind::Blockquote {
        text: text.to_string(),
    }
}

fn push_span(
    current_tag: &Option<Tag<'_>>,
    in_table_cell: bool,
    inline_spans: &mut Vec<InlineSpan>,
    item_spans: &mut Vec<InlineSpan>,
    cell_spans: &mut Vec<InlineSpan>,
    span: InlineSpan,
) {
    if in_table_cell {
        cell_spans.push(span);
    } else if matches!(current_tag, Some(Tag::List(_))) {
        item_spans.push(span);
    } else {
        inline_spans.push(span);
    }
}

fn push_text_with_wikilinks(
    text: &str,
    current_tag: &Option<Tag<'_>>,
    in_table_cell: bool,
    inline_spans: &mut Vec<InlineSpan>,
    item_spans: &mut Vec<InlineSpan>,
    cell_spans: &mut Vec<InlineSpan>,
) {
    let mut parsed = Vec::new();
    split_obsidian_inline(text, &mut parsed);
    for span in parsed {
        push_span(
            current_tag,
            in_table_cell,
            inline_spans,
            item_spans,
            cell_spans,
            span,
        );
    }
}

fn heading_level_to_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Extract YAML frontmatter (`---\n...\n---`) at the start of a Markdown document.
fn extract_frontmatter(content: &str) -> Option<(usize, Vec<YamlEntry>)> {
    let after_open = if let Some(s) = content.strip_prefix("---\r\n") {
        (5usize, s)
    } else {
        let s = content.strip_prefix("---\n")?;
        (4usize, s)
    };

    let (open_len, rest) = after_open;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed == "---" {
            let yaml_body = &rest[..offset];
            let entries = parse_yaml_entries(yaml_body);
            let total_end = open_len + offset + line.len();
            return Some((total_end, entries));
        }
        offset += line.len();
    }
    None
}

/// Parse simple YAML key-value pairs and list items into `YamlEntry` records.
pub fn parse_yaml_entries(yaml: &str) -> Vec<YamlEntry> {
    let mut entries: Vec<YamlEntry> = Vec::new();
    for raw_line in yaml.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            if let Some(last) = entries.last_mut() {
                last.items.push(item.trim().to_string());
            }
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_string();
            let value = v.trim().to_string();
            entries.push(YamlEntry {
                key,
                value,
                items: Vec::new(),
            });
        }
    }
    entries
}

fn parse_yaml_blocks(content: &str) -> Vec<DocumentBlock> {
    let mut blocks = Vec::new();
    let mut chunk_start = None;
    let mut offset = 0usize;

    for line in content.split_inclusive('\n') {
        let is_blank = line.trim().is_empty();
        if is_blank {
            if let Some(start) = chunk_start.take() {
                let raw = content[start..offset].trim_end_matches(&['\r', '\n'][..]);
                if !raw.is_empty() {
                    let end = start + raw.len();
                    blocks.push(DocumentBlock {
                        id: blocks.len(),
                        raw_start: start,
                        raw_end: end,
                        raw: raw.to_string(),
                        kind: BlockKind::YamlSection {
                            entries: parse_yaml_entries(raw),
                        },
                    });
                }
            }
        } else if chunk_start.is_none() {
            chunk_start = Some(offset);
        }
        offset += line.len();
    }

    if let Some(start) = chunk_start {
        let raw = content[start..].trim_end_matches(&['\r', '\n'][..]);
        if !raw.is_empty() {
            let end = start + raw.len();
            blocks.push(DocumentBlock {
                id: blocks.len(),
                raw_start: start,
                raw_end: end,
                raw: raw.to_string(),
                kind: BlockKind::YamlSection {
                    entries: parse_yaml_entries(raw),
                },
            });
        }
    }

    blocks
}

fn parse_json_blocks(content: &str) -> Vec<DocumentBlock> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let formatted = serde_json::from_str::<serde_json::Value>(trimmed)
        .and_then(|v| serde_json::to_string_pretty(&v))
        .unwrap_or_else(|_| content.to_string());
    vec![DocumentBlock {
        id: 0,
        raw_start: 0,
        raw_end: content.len(),
        raw: content.to_string(),
        kind: BlockKind::CodeBlock {
            language: Some("json".to_string()),
            code: formatted,
        },
    }]
}

fn parse_csv_blocks(content: &str) -> Vec<DocumentBlock> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let sep = if trimmed.lines().next().is_some_and(|l| l.contains('\t')) {
        '\t'
    } else {
        ','
    };
    let mut all_rows: Vec<Vec<Vec<InlineSpan>>> = trimmed
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            line.split(sep)
                .map(|cell| vec![InlineSpan::Text(cell.trim().to_string())])
                .collect()
        })
        .collect();
    if all_rows.is_empty() {
        return Vec::new();
    }
    let headers = all_rows.remove(0);
    vec![DocumentBlock {
        id: 0,
        raw_start: 0,
        raw_end: content.len(),
        raw: content.to_string(),
        kind: BlockKind::Table {
            headers,
            rows: all_rows,
        },
    }]
}

fn parse_code_blocks(content: &str) -> Vec<DocumentBlock> {
    if content.trim().is_empty() {
        return Vec::new();
    }
    vec![DocumentBlock {
        id: 0,
        raw_start: 0,
        raw_end: content.len(),
        raw: content.to_string(),
        kind: BlockKind::CodeBlock {
            language: Some("code".to_string()),
            code: content.to_string(),
        },
    }]
}

fn parse_plaintext_blocks(content: &str) -> Vec<DocumentBlock> {
    let mut blocks = Vec::new();
    let mut chunk_start = None;
    let mut offset = 0usize;

    for line in content.split_inclusive('\n') {
        let is_blank = line.trim().is_empty();
        if is_blank {
            if let Some(start) = chunk_start.take() {
                let raw = content[start..offset].trim_end_matches(&['\r', '\n'][..]);
                if !raw.is_empty() {
                    let end = start + raw.len();
                    blocks.push(DocumentBlock {
                        id: blocks.len(),
                        raw_start: start,
                        raw_end: end,
                        raw: raw.to_string(),
                        kind: BlockKind::PlainText {
                            text: raw.to_string(),
                        },
                    });
                }
            }
        } else if chunk_start.is_none() {
            chunk_start = Some(offset);
        }
        offset += line.len();
    }

    if let Some(start) = chunk_start {
        let raw = content[start..].trim_end_matches(&['\r', '\n'][..]);
        if !raw.is_empty() {
            let end = start + raw.len();
            blocks.push(DocumentBlock {
                id: blocks.len(),
                raw_start: start,
                raw_end: end,
                raw: raw.to_string(),
                kind: BlockKind::PlainText {
                    text: raw.to_string(),
                },
            });
        }
    }

    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_markdown_with_frontmatter_and_splices_single_block() {
        let md = "---\ntitle: Rust\ntags:\n  - systems\n---\n\n# Heading\n\nHello **world** and [[Memory]].\n";
        let blocks = parse_document_blocks(DocumentKind::Markdown, md);

        assert_eq!(blocks.len(), 3);
        assert!(
            matches!(&blocks[0].kind, BlockKind::Frontmatter { entries } if entries.len() == 2)
        );
        assert!(
            matches!(&blocks[1].kind, BlockKind::Heading { level: 1, text } if text == "Heading")
        );
        assert!(matches!(&blocks[2].kind, BlockKind::Paragraph { .. }));

        // Edit only the heading block
        let updated = replace_block_raw(
            md,
            blocks[1].raw_start,
            blocks[1].raw_end,
            "## Updated Heading",
        );
        assert!(updated.contains("---\ntitle: Rust"));
        assert!(updated.contains("## Updated Heading"));
        assert!(updated.contains("Hello **world** and [[Memory]]."));
    }

    #[test]
    fn parses_yaml_sections() {
        let yaml = "name: MindVault\nversion: 1\n\ntags:\n  - rust\n  - dioxus\n";
        let blocks = parse_document_blocks(DocumentKind::Yaml, yaml);
        assert_eq!(blocks.len(), 2);
        assert!(
            matches!(&blocks[0].kind, BlockKind::YamlSection { entries } if entries.len() == 2)
        );
        assert!(
            matches!(&blocks[1].kind, BlockKind::YamlSection { entries } if entries[0].items == vec!["rust", "dioxus"])
        );
    }

    #[test]
    fn displays_markdown_paths_without_extension() {
        use std::path::Path;
        assert_eq!(display_rel_path(Path::new("Rust.md")), "Rust");
        assert_eq!(display_rel_path(Path::new("Notes/Rust.md")), "Notes/Rust");
        assert_eq!(display_rel_path(Path::new("Notes/RUST.MD")), "Notes/RUST");
        assert_eq!(display_rel_path(Path::new("spec.yaml")), "spec.yaml");
        assert_eq!(display_rel_path(Path::new("manual.pdf")), "manual.pdf");
        assert_eq!(display_rel_path(Path::new("Rust")), "Rust");
    }

    #[test]
    fn parses_inline_lines_for_live_preview() {
        let spans = parse_inline_line("Hello **world** and [[Memory]]").unwrap();
        assert_eq!(
            spans,
            vec![
                InlineSpan::Text("Hello ".into()),
                InlineSpan::Bold("world".into()),
                InlineSpan::Text(" and ".into()),
                InlineSpan::WikiLink("Memory".into()),
            ]
        );

        assert_eq!(parse_inline_line("").unwrap(), Vec::<InlineSpan>::new());
        assert_eq!(
            parse_inline_line("`code` *em*").unwrap(),
            vec![
                InlineSpan::Code("code".into()),
                InlineSpan::Text(" ".into()),
                InlineSpan::Italic("em".into()),
            ]
        );

        // Block-level constructs are not inline-renderable: the caller shows
        // their raw source instead.
        assert!(parse_inline_line("- item").is_none());
        assert!(parse_inline_line("# Heading").is_none());
        assert!(parse_inline_line("> quote").is_none());
        assert!(parse_inline_line("```rust").is_none());
    }
}
