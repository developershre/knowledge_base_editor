pub mod database;
pub mod error;
pub mod migrations;
pub mod models;

pub use database::VaultDatabase;
pub use error::StorageError;
pub use models::{BacklinkRecord, OutgoingLinkRecord, RecentNoteRecord, SearchHit, TagCount};
