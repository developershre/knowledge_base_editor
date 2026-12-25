pub mod database;
pub mod error;
pub mod models;

pub use database::{
    VaultAppConfig, VaultAppearanceConfig, VaultDatabase, VaultEntry, VaultWorkspaceData,
};
pub use error::StorageError;
pub use models::{
    BacklinkRecord, GraphEdge, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit,
    TagCount, VaultStats,
};
