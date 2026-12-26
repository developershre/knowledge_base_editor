use mindvault_core::{DocumentKind, VaultManager};
use mindvault_storage::VaultDatabase;
use tempfile::tempdir;

#[test]
fn search_supports_tag_path_phrase_and_date_filters() {
    let dir = tempdir().expect("tempdir");
    let notes_dir = dir.path().join("Projects");
    std::fs::create_dir_all(&notes_dir).expect("mkdir");
    std::fs::write(
        notes_dir.join("Alpha.md"),
        "---\ntags:\n  - rust\n---\n# Alpha\nExact phrase here.\n",
    )
    .expect("write Alpha");
    std::fs::write(
        dir.path().join("Beta.md"),
        "---\ntags:\n  - python\n---\n# Beta\nOther content.\n",
    )
    .expect("write Beta");

    let db = VaultDatabase::open(dir.path()).expect("open db");
    let count = db.rebuild_index(dir.path()).expect("rebuild");
    assert_eq!(count, 2);

    let tag_hits = db.search("tag:#rust", 10).expect("tag search");
    assert_eq!(tag_hits.len(), 1);
    assert_eq!(tag_hits[0].title, "Alpha");

    let path_hits = db.search("path:projects \"exact phrase\"", 10).expect("path+phrase");
    assert_eq!(path_hits.len(), 1);
    assert_eq!(path_hits[0].title, "Alpha");

    let future_hits = db.search("after:2099-01-01", 10).expect("date filter");
    assert!(future_hits.is_empty());

    let _ = (DocumentKind::Markdown, VaultManager::scan_tree(dir.path()));
}
