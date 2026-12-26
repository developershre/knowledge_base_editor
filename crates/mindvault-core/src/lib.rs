pub mod assistant;
pub mod canvas;
pub mod db_builder;
pub mod document;
pub mod error;
#[cfg(not(target_arch = "wasm32"))]
pub mod pdf_editor;
#[cfg(not(target_arch = "wasm32"))]
pub mod vault;
#[cfg(not(target_arch = "wasm32"))]
pub mod watcher;

pub use assistant::{
    AiConfig, AiProviderConfig, ApiProtocol, AssistantError, AssistantScope, ChatMessage,
    ChatRole, Citation, ContextChunk, VaultCorpusDoc, build_rag_prompt, chunk_document,
    extract_citations, retrieve_context,
};
#[cfg(not(target_arch = "wasm32"))]
pub use assistant::{collect_vault_docs, send_chat_request};

pub use canvas::{
    cubic_bezier_edge_path, edge_svg_path, simplify_polyline, smooth_svg_path, ArrowKind,
    CanvasColor, CanvasDocument, CanvasEdge, CanvasNode, CanvasNodeKind, EdgeSide, EdgeStyle, Rect,
    Vec2, VectorShape,
};
#[cfg(not(target_arch = "wasm32"))]
pub use pdf_editor::{
    apply_pdf_annotations, get_pdf_page_sizes, PdfAnnotation, PdfAnnotationKind,
};
pub use document::{
    BlockKind, DocumentBlock, DocumentKind, InlineSpan, ListItem, YamlEntry, display_rel_path,
    parse_document_blocks, parse_inline_line, replace_block_raw,
};

/// Compress UTF-8 text into compact deflate bytes for low-memory storage/history.
pub fn compress_text(text: &str) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    if encoder.write_all(text.as_bytes()).is_ok() {
        if let Ok(bytes) = encoder.finish() {
            return bytes;
        }
    }
    text.as_bytes().to_vec()
}

/// Decompress deflate bytes produced by [`compress_text`] back into a `String`.
pub fn decompress_text(bytes: &[u8]) -> Option<String> {
    use std::io::Read;
    let mut decoder = flate2::read::DeflateDecoder::new(bytes);
    let mut out = String::new();
    if decoder.read_to_string(&mut out).is_ok() {
        Some(out)
    } else {
        String::from_utf8(bytes.to_vec()).ok()
    }
}
pub use error::CoreError;
#[cfg(not(target_arch = "wasm32"))]
pub use vault::{DocumentContent, VaultInfo, VaultManager, VaultNode};
