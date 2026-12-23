pub mod document;
pub mod error;
pub mod vault;

pub use document::{
    BlockKind, DocumentBlock, InlineSpan, ListItem, YamlEntry, parse_document_blocks,
    replace_block_raw,
};
pub use error::CoreError;
pub use vault::{DocumentContent, DocumentKind, VaultInfo, VaultManager, VaultNode};
