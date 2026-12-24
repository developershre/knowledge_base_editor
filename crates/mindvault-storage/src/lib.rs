pub mod database;
pub mod error;
pub mod migrations;
pub mod models;
pub mod repositories;
pub mod schema;

pub use database::{VaultDatabase, VaultEntry};
pub use error::StorageError;
pub use models::{
    BacklinkRecord, GraphEdge, NoteSummary, OutgoingLinkRecord, RecentNoteRecord, SearchHit,
    TagCount, VaultStats,
};
