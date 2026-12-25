pub mod canvas;
pub mod document;
pub mod error;
#[cfg(not(target_arch = "wasm32"))]
pub mod vault;

pub use canvas::{
    ArrowKind, CanvasColor, CanvasDocument, CanvasEdge, CanvasNode, CanvasNodeKind, EdgeSide,
    EdgeStyle, Rect, Vec2, VectorShape, cubic_bezier_edge_path, edge_svg_path,
};
pub use document::{
    BlockKind, DocumentBlock, DocumentKind, InlineSpan, ListItem, YamlEntry, display_rel_path,
    parse_document_blocks, parse_inline_line, replace_block_raw,
};
pub use error::CoreError;
#[cfg(not(target_arch = "wasm32"))]
pub use vault::{DocumentContent, VaultInfo, VaultManager, VaultNode};
