use mindvault_core::{DocumentKind, parse_document_blocks};

#[test]
fn probe_raw_ranges() {
    for content in ["a", "a\n", "a\n\n", "a\n\nb", "a\nb", "# H\n\npara\n", "- one\n- two\n"] {
        let blocks = parse_document_blocks(DocumentKind::Markdown, content);
        println!("--- {content:?}");
        for b in blocks {
            println!(
                "  id={} range={}..{} raw={:?}",
                b.id, b.raw_start, b.raw_end, b.raw
            );
        }
    }
}
