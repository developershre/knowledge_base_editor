pub mod canvas;
pub mod document;
pub mod error;
pub mod vault;

pub use canvas::{
    ArrowKind, CanvasColor, CanvasDocument, CanvasEdge, CanvasNode, CanvasNodeKind, EdgeSide,
    EdgeStyle, Rect, Vec2, VectorShape, cubic_bezier_edge_path, edge_svg_path,
};
pub use document::{
    BlockKind, DocumentBlock, InlineSpan, ListItem, YamlEntry, parse_document_blocks,
    replace_block_raw,
};
pub use error::CoreError;
pub use vault::{DocumentContent, DocumentKind, VaultInfo, VaultManager, VaultNode};
