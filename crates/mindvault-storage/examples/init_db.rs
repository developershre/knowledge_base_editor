use std::path::Path;

use mindvault_storage::VaultDatabase;

fn main() {
    let db_path = Path::new("data").join("mindvault.sqlite");
    let db = VaultDatabase::open_at(&db_path).expect("failed to initialize data/mindvault.sqlite");
    let stats = db.stats().expect("failed to query stats");
    println!(
        "Initialized {} (notes={}, links={}, tags={})",
        db_path.display(),
        stats.notes_count,
        stats.links_count,
        stats.tags_count
    );
}
