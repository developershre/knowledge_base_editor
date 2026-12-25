use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

/// Supported document formats for vault scanning and previewing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DocumentKind {
    Markdown,
    Yaml,
    Text,
    Pdf,
    Canvas,
}

impl DocumentKind {
    /// Detect document kind from a file path extension.
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "md" | "markdown" => Some(Self::Markdown),
            "yaml" | "yml" => Some(Self::Yaml),
            "txt" | "log" | "csv" | "toml" | "json" => Some(Self::Text),
            "pdf" => Some(Self::Pdf),
            "canvas" => Some(Self::Canvas),
            _ => None,
        }
    }

    /// Short uppercase badge label for UI display.
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::Markdown => "MD",
            Self::Yaml => "YAML",
            Self::Text => "TXT",
            Self::Pdf => "PDF",
            Self::Canvas => "CANVAS",
        }
    }

    /// Whether this document format can be edited inline and saved back to disk.
    pub const fn is_editable(self) -> bool {
        !matches!(self, Self::Pdf)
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
    Code(String),
    WikiLink(String),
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
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut link_url: Option<String> = None;
    let mut link_label = String::new();

    for event in Parser::new_ext(line, options) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {}
                Tag::Strong => bold = true,
                Tag::Emphasis => italic = true,
                Tag::Link { dest_url, .. } => {
                    link_url = Some(dest_url.to_string());
                    link_label.clear();
                }
                // Inline tags we render without special styling of their own.
                Tag::Strikethrough | Tag::Superscript | Tag::Subscript => {}
                // Everything else (heading, list, quote, fence, table, html)
                // only makes sense as a block: let the caller show raw source.
                _ => return None,
            },
            Event::End(TagEnd::Strong) => bold = false,
            Event::End(TagEnd::Emphasis) => italic = false,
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
            Event::Html(_) | Event::InlineHtml(_) => return None,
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
    let mut rest = text.as_str();
    while let Some(start) = rest.find("[[") {
        if start > 0 {
            spans.push(InlineSpan::Text(rest[..start].to_string()));
        }
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            spans.push(InlineSpan::WikiLink(after[..end].trim().to_string()));
            rest = &after[end + 2..];
        } else {
            spans.push(InlineSpan::Text(rest[start..].to_string()));
            return;
        }
    }
    if !rest.is_empty() {
        spans.push(InlineSpan::Text(rest.to_string()));
    }
}

/// Parse any supported document into previewable, individually editable blocks.
pub fn parse_document_blocks(kind: DocumentKind, content: &str) -> Vec<DocumentBlock> {
    match kind {
        DocumentKind::Markdown => parse_markdown_blocks(content),
        DocumentKind::Yaml => parse_yaml_blocks(content),
        DocumentKind::Text | DocumentKind::Pdf | DocumentKind::Canvas => {
            parse_plaintext_blocks(content)
        }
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
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(body, options).into_offset_iter();

    let mut depth = 0usize;
    let mut top_start = 0usize;
    let mut current_tag: Option<Tag<'_>> = None;
    let mut text_buf = String::new();
    let mut inline_spans: Vec<InlineSpan> = Vec::new();
    let mut bold = false;
    let mut italic = false;
    let mut link_url: Option<String> = None;
    let mut link_label = String::new();

    let mut list_ordered = false;
    let mut list_items: Vec<ListItem> = Vec::new();
    let mut item_checked: Option<bool> = None;
    let mut item_spans: Vec<InlineSpan> = Vec::new();
    let mut plain_buf = String::new();

    for (event, range) in parser {
        match event {
            Event::Start(tag) => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        &mut inline_spans,
                        &mut item_spans,
                    );
                    plain_buf.clear();
                }
                if depth == 0 {
                    top_start = range.start;
                    current_tag = Some(tag.clone());
                    text_buf.clear();
                    inline_spans.clear();
                    list_items.clear();
                    if let Tag::List(start_num) = tag {
                        list_ordered = start_num.is_some();
                    }
                } else {
                    match &tag {
                        Tag::Strong => bold = true,
                        Tag::Emphasis => italic = true,
                        Tag::Link { dest_url, .. } => {
                            link_url = Some(dest_url.to_string());
                            link_label.clear();
                        }
                        Tag::Item => {
                            item_checked = None;
                            item_spans.clear();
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
                        &mut inline_spans,
                        &mut item_spans,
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
                            BlockKind::Blockquote {
                                text: text_buf.trim().to_string(),
                            }
                        }
                        (Some(Tag::List(_)), TagEnd::List(_)) => BlockKind::List {
                            ordered: list_ordered,
                            items: std::mem::take(&mut list_items),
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
                        TagEnd::Link => {
                            if let Some(url) = link_url.take() {
                                let span = InlineSpan::Link {
                                    label: std::mem::take(&mut link_label),
                                    url,
                                };
                                push_span(&current_tag, &mut inline_spans, &mut item_spans, span);
                            }
                        }
                        TagEnd::Item => {
                            list_items.push(ListItem {
                                checked: item_checked.take(),
                                spans: std::mem::take(&mut item_spans),
                            });
                        }
                        _ => {}
                    }
                }
            }
            Event::Text(t) => {
                text_buf.push_str(&t);
                if link_url.is_some() {
                    link_label.push_str(&t);
                } else if bold {
                    push_span(
                        &current_tag,
                        &mut inline_spans,
                        &mut item_spans,
                        InlineSpan::Bold(t.to_string()),
                    );
                } else if italic {
                    push_span(
                        &current_tag,
                        &mut inline_spans,
                        &mut item_spans,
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
                        &mut inline_spans,
                        &mut item_spans,
                    );
                    plain_buf.clear();
                }
                text_buf.push_str(&c);
                push_span(
                    &current_tag,
                    &mut inline_spans,
                    &mut item_spans,
                    InlineSpan::Code(c.to_string()),
                );
            }
            Event::SoftBreak | Event::HardBreak => {
                if !plain_buf.is_empty() {
                    push_text_with_wikilinks(
                        &plain_buf,
                        &current_tag,
                        &mut inline_spans,
                        &mut item_spans,
                    );
                    plain_buf.clear();
                }
                text_buf.push(' ');
                push_span(
                    &current_tag,
                    &mut inline_spans,
                    &mut item_spans,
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

fn push_span(
    current_tag: &Option<Tag<'_>>,
    inline_spans: &mut Vec<InlineSpan>,
    item_spans: &mut Vec<InlineSpan>,
    span: InlineSpan,
) {
    if matches!(current_tag, Some(Tag::List(_))) {
        item_spans.push(span);
    } else {
        inline_spans.push(span);
    }
}

fn push_text_with_wikilinks(
    text: &str,
    current_tag: &Option<Tag<'_>>,
    inline_spans: &mut Vec<InlineSpan>,
    item_spans: &mut Vec<InlineSpan>,
) {
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        if start > 0 {
            push_span(
                current_tag,
                inline_spans,
                item_spans,
                InlineSpan::Text(rest[..start].to_string()),
            );
        }
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            let target = after[..end].trim().to_string();
            push_span(
                current_tag,
                inline_spans,
                item_spans,
                InlineSpan::WikiLink(target),
            );
            rest = &after[end + 2..];
        } else {
            push_span(
                current_tag,
                inline_spans,
                item_spans,
                InlineSpan::Text(rest[start..].to_string()),
            );
            return;
        }
    }
    if !rest.is_empty() {
        push_span(
            current_tag,
            inline_spans,
            item_spans,
            InlineSpan::Text(rest.to_string()),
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
