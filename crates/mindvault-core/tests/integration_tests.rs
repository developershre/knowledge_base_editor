use mindvault_core::{
    parse_document_blocks, parse_inline_line, BlockKind, CanvasDocument, CanvasNode,
    CanvasNodeKind, DocumentKind, InlineSpan, VaultManager,
};
use tempfile::tempdir;

#[test]
fn parses_wikilinks_embeds_and_inline_math() {
    let spans = parse_inline_line("See [[Rust#Ownership]] and ![[Canvas#Sample|500]] and $E = mc^2$.")
        .expect("inline spans");
    assert!(spans.contains(&InlineSpan::WikiLink("Rust#Ownership".into())));
    assert!(spans.contains(&InlineSpan::Embed("Canvas#Sample|500".into())));
    assert!(spans.contains(&InlineSpan::Math("E = mc^2".into())));
}

#[test]
fn parses_markdown_frontmatter_and_code_blocks() {
    let md = "---\ntitle: Test\ntags:\n  - rust\n---\n\n# Heading\n\n```mermaid\ngraph LR\nA --> B\n```\n";
    let blocks = parse_document_blocks(DocumentKind::Markdown, md);
    assert!(blocks.iter().any(|b| matches!(&b.kind, BlockKind::Heading { level: 1, .. })));
    assert!(blocks.iter().any(|b| matches!(&b.kind, BlockKind::CodeBlock { language: Some(l), .. } if l == "mermaid")));
}

#[test]
fn vault_manager_creates_notes_and_canvases() {
    let dir = tempdir().expect("tempdir");
    let note_rel = VaultManager::create_note(dir.path(), None, "Hello").expect("create_note");
    assert_eq!(note_rel.to_string_lossy(), "Hello.md");

    let canvas_rel = VaultManager::create_canvas(dir.path(), None, "Board").expect("create_canvas");
    assert_eq!(canvas_rel.to_string_lossy(), "Board.canvas");

    let mut doc = CanvasDocument::default();
    doc.nodes.push(CanvasNode::new(
        "f1".into(),
        CanvasNodeKind::Frame {
            title: "Sample".into(),
        },
        0.0,
        0.0,
        400.0,
        300.0,
    ));
    let json = doc.to_json();
    let parsed = CanvasDocument::from_json(&json);
    assert_eq!(parsed.nodes.len(), 1);
    assert_eq!(parsed.nodes[0].title_or_text(), "Sample");
}
