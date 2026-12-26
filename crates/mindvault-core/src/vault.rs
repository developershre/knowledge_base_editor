use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{CoreError, DocumentKind};

const ORYNTIA_DIR: &str = ".oryntia";

/// Loaded document payload ready for preview and editing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentContent {
    pub kind: DocumentKind,
    pub text: String,
    pub editable: bool,
}

/// Metadata for an opened local vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultInfo {
    pub name: String,
    pub root_path: PathBuf,
}

/// Tree node representing a folder or supported document inside a vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VaultNode {
    Folder {
        name: String,
        relative_path: PathBuf,
        children: Vec<VaultNode>,
    },
    Note {
        name: String,
        relative_path: PathBuf,
        kind: DocumentKind,
    },
}

/// Stateless vault and document filesystem manager.
pub struct VaultManager;

impl VaultManager {
    /// Open an existing directory as a MindVault vault.
    ///
    /// Creates `.oryntia/` metadata directory if missing, without modifying any user documents.
    pub fn open_vault(root: &Path) -> Result<VaultInfo, CoreError> {
        if !root.exists() || !root.is_dir() {
            return Err(CoreError::VaultNotFound(root.to_path_buf()));
        }

        let meta_dir = root.join(ORYNTIA_DIR);
        if !meta_dir.exists() {
            fs::create_dir_all(&meta_dir)?;
        }

        let name = root
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("MindVault")
            .to_string();

        Ok(VaultInfo {
            name,
            root_path: root.to_path_buf(),
        })
    }

    /// Scan all folders and supported documents (`.md`, `.yaml`, `.yml`, `.txt`, `.pdf`) inside the vault,
    /// excluding `.mindvault` and hidden dot-entries.
    pub fn scan_tree(root: &Path) -> Result<Vec<VaultNode>, CoreError> {
        if !root.exists() || !root.is_dir() {
            return Err(CoreError::VaultNotFound(root.to_path_buf()));
        }
        scan_dir_recursive(root, root)
    }

    /// Create a new Markdown note inside `root` (or `relative_dir` if provided) and return its relative path.
    pub fn create_note(
        root: &Path,
        relative_dir: Option<&Path>,
        title: &str,
    ) -> Result<PathBuf, CoreError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidPath("Note title cannot be empty".into()));
        }

        let sanitized = sanitize_name(trimmed);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidPath(
                "Note title has no valid characters".into(),
            ));
        }

        let file_name = if sanitized.to_lowercase().ends_with(".md") {
            sanitized
        } else {
            format!("{sanitized}.md")
        };

        let rel_path = match relative_dir {
            Some(dir) if !dir.as_os_str().is_empty() => {
                validate_relative_path(dir)?;
                dir.join(&file_name)
            }
            _ => PathBuf::from(&file_name),
        };

        let full_path = root.join(&rel_path);
        if full_path.exists() {
            return Err(CoreError::NoteAlreadyExists(rel_path));
        }

        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let heading = trimmed.strip_suffix(".md").unwrap_or(trimmed);
        let initial_content = format!("# {heading}\n\n");
        fs::write(&full_path, initial_content)?;

        Ok(rel_path)
    }

    /// Create a new `.canvas` vector document inside `root` and return its relative path.
    pub fn create_canvas(
        root: &Path,
        relative_dir: Option<&Path>,
        title: &str,
    ) -> Result<PathBuf, CoreError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidPath("Canvas name cannot be empty".into()));
        }

        let sanitized = sanitize_name(trimmed);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidPath(
                "Canvas name has no valid characters".into(),
            ));
        }

        let file_name = if sanitized.to_lowercase().ends_with(".canvas") {
            sanitized
        } else {
            format!("{sanitized}.canvas")
        };

        let rel_path = match relative_dir {
            Some(dir) if !dir.as_os_str().is_empty() => {
                validate_relative_path(dir)?;
                dir.join(&file_name)
            }
            _ => PathBuf::from(&file_name),
        };

        let full_path = root.join(&rel_path);
        if full_path.exists() {
            return Err(CoreError::NoteAlreadyExists(rel_path));
        }

        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let doc = crate::CanvasDocument::default();
        fs::write(&full_path, doc.to_json())?;
        Ok(rel_path)
    }

    /// Rename an existing document while keeping its parent directory and extension.
    pub fn rename_document(
        root: &Path,
        old_rel_path: &Path,
        new_title: &str,
    ) -> Result<PathBuf, CoreError> {
        validate_relative_path(old_rel_path)?;
        let old_full = root.join(old_rel_path);
        if !old_full.exists() || !old_full.is_file() {
            return Err(CoreError::NoteNotFound(old_rel_path.to_path_buf()));
        }

        let trimmed = new_title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidPath("Title cannot be empty".into()));
        }

        let ext = old_rel_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("md");
        let ext_suffix = format!(".{ext}");
        let stem_input = trimmed
            .strip_suffix(&ext_suffix)
            .or_else(|| {
                if trimmed
                    .to_ascii_lowercase()
                    .ends_with(&ext_suffix.to_ascii_lowercase())
                {
                    Some(&trimmed[..trimmed.len() - ext_suffix.len()])
                } else {
                    None
                }
            })
            .unwrap_or(trimmed);

        let sanitized = sanitize_name(stem_input);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidPath(
                "Title has no valid characters".into(),
            ));
        }

        let file_name = format!("{sanitized}.{ext}");
        let new_rel_path = match old_rel_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.join(&file_name),
            _ => PathBuf::from(&file_name),
        };

        if new_rel_path == old_rel_path {
            return Ok(new_rel_path);
        }

        let new_full = root.join(&new_rel_path);
        if new_full.exists() {
            return Err(CoreError::NoteAlreadyExists(new_rel_path));
        }

        fs::rename(&old_full, &new_full)?;
        Ok(new_rel_path)
    }

    /// Delete a document from the vault.
    pub fn delete_document(root: &Path, relative_path: &Path) -> Result<(), CoreError> {
        validate_relative_path(relative_path)?;
        let full_path = root.join(relative_path);
        if !full_path.exists() || !full_path.is_file() {
            return Err(CoreError::NoteNotFound(relative_path.to_path_buf()));
        }
        fs::remove_file(full_path)?;
        Ok(())
    }

    /// Delete a folder (and its contents) from the vault.
    pub fn delete_folder(root: &Path, relative_path: &Path) -> Result<(), CoreError> {
        validate_relative_path(relative_path)?;
        let full_path = root.join(relative_path);
        if !full_path.exists() || !full_path.is_dir() {
            return Err(CoreError::InvalidPath("Folder not found".into()));
        }
        fs::remove_dir_all(full_path)?;
        Ok(())
    }

    /// Create a new folder inside `root` (or `relative_dir` if provided) and return its relative path.
    pub fn create_folder(
        root: &Path,
        relative_dir: Option<&Path>,
        name: &str,
    ) -> Result<PathBuf, CoreError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidPath("Folder name cannot be empty".into()));
        }

        let sanitized = sanitize_name(trimmed);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidPath(
                "Folder name has no valid characters".into(),
            ));
        }

        let rel_path = match relative_dir {
            Some(dir) if !dir.as_os_str().is_empty() => {
                validate_relative_path(dir)?;
                dir.join(&sanitized)
            }
            _ => PathBuf::from(&sanitized),
        };

        let full_path = root.join(&rel_path);
        if full_path.exists() {
            return Err(CoreError::FolderAlreadyExists(rel_path));
        }

        fs::create_dir_all(&full_path)?;
        Ok(rel_path)
    }

    /// Read a note's Markdown/text content from disk.
    pub fn read_note(root: &Path, relative_path: &Path) -> Result<String, CoreError> {
        validate_relative_path(relative_path)?;
        let full_path = root.join(relative_path);
        if !full_path.exists() || !full_path.is_file() {
            return Err(CoreError::NoteNotFound(relative_path.to_path_buf()));
        }
        Ok(fs::read_to_string(full_path)?)
    }

    /// Read any supported document (`.md`, `.yaml`, `.yml`, `.txt`, `.pdf`) and convert it to previewable text.
    pub fn read_document(root: &Path, relative_path: &Path) -> Result<DocumentContent, CoreError> {
        validate_relative_path(relative_path)?;
        let full_path = root.join(relative_path);
        if !full_path.exists() || !full_path.is_file() {
            return Err(CoreError::NoteNotFound(relative_path.to_path_buf()));
        }

        let kind = DocumentKind::from_path(&full_path).unwrap_or(DocumentKind::Text);
        match kind {
            DocumentKind::Pdf => {
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    pdf_extract::extract_text(&full_path)
                }));
                let extracted = match res {
                    Ok(Ok(text)) if !text.trim().is_empty() => text,
                    Ok(Ok(_)) => {
                        "No extractable text found in this PDF (it may contain scanned images)."
                            .to_string()
                    }
                    Ok(Err(err)) => format!("Could not extract text from PDF: {err}"),
                    Err(_) => "Could not extract text from this PDF (unsupported or encrypted PDF structure).".to_string(),
                };
                Ok(DocumentContent {
                    kind,
                    text: extracted,
                    editable: false,
                })
            }
            DocumentKind::Image | DocumentKind::Audio | DocumentKind::Video => {
                Ok(DocumentContent {
                    kind,
                    text: String::new(),
                    editable: false,
                })
            }
            DocumentKind::Markdown
            | DocumentKind::Yaml
            | DocumentKind::Json
            | DocumentKind::Csv
            | DocumentKind::Code
            | DocumentKind::Text
            | DocumentKind::Canvas
            | DocumentKind::Database => {
                let bytes = fs::read(&full_path)?;
                let text = match String::from_utf8(bytes) {
                    Ok(s) => s,
                    Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
                };
                Ok(DocumentContent {
                    kind,
                    text,
                    editable: true,
                })
            }
        }
    }

    /// Save a document's text content to disk.
    pub fn save_note(root: &Path, relative_path: &Path, content: &str) -> Result<(), CoreError> {
        validate_relative_path(relative_path)?;
        let full_path = root.join(relative_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(full_path, content)?;
        Ok(())
    }
}

fn scan_dir_recursive(root: &Path, current: &Path) -> Result<Vec<VaultNode>, CoreError> {
    let mut folders = Vec::new();
    let mut notes = Vec::new();

    let Ok(entries) = fs::read_dir(current) else {
        return Ok(Vec::new());
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();

        // Exclude .mindvault, hidden dot-entries, Windows system junctions, and heavy build/cache dirs
        if name.starts_with('.')
            || name.starts_with('$')
            || matches!(
                name.as_ref(),
                "node_modules" | "target" | "__pycache__" | "AppData"
            )
        {
            continue;
        }
        if entry.file_type().map(|ft| ft.is_symlink()).unwrap_or(false) {
            continue;
        }

        let Ok(rel_path) = path.strip_prefix(root) else {
            continue;
        };
        let rel_path = rel_path.to_path_buf();

        if path.is_dir() {
            // Skip unreadable system/junction folders instead of aborting the whole vault scan
            let Ok(children) = scan_dir_recursive(root, &path) else {
                continue;
            };
            folders.push(VaultNode::Folder {
                name: name.to_string(),
                relative_path: rel_path,
                children,
            });
        } else if let Some(kind) = DocumentKind::from_path(&path) {
            let display_name = if kind == DocumentKind::Markdown {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&name)
                    .to_string()
            } else {
                name.to_string()
            };
            notes.push(VaultNode::Note {
                name: display_name,
                relative_path: rel_path,
                kind,
            });
        }
    }

    folders.sort_unstable_by(|a, b| cmp_ignore_ascii_case(node_name(a), node_name(b)));
    notes.sort_unstable_by(|a, b| cmp_ignore_ascii_case(node_name(a), node_name(b)));

    folders.extend(notes);
    Ok(folders)
}

#[inline]
fn cmp_ignore_ascii_case(a: &str, b: &str) -> std::cmp::Ordering {
    for (ca, cb) in a.bytes().zip(b.bytes()) {
        let ord = ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase());
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

fn node_name(node: &VaultNode) -> &str {
    match node {
        VaultNode::Folder { name, .. } | VaultNode::Note { name, .. } => name,
    }
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn validate_relative_path(rel: &Path) -> Result<(), CoreError> {
    if rel.is_absolute() {
        return Err(CoreError::InvalidPath("Path must be relative".into()));
    }
    for component in rel.components() {
        if matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        ) {
            return Err(CoreError::InvalidPath(
                "Path cannot escape the vault root".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn open_vault_creates_metadata_dir_and_preserves_notes() {
        let dir = tempdir().unwrap();
        let existing = dir.path().join("Existing.md");
        fs::write(&existing, "# Hello").unwrap();

        let info = VaultManager::open_vault(dir.path()).unwrap();
        assert_eq!(info.root_path, dir.path());
        assert!(dir.path().join(".oryntia").is_dir());
        assert_eq!(fs::read_to_string(existing).unwrap(), "# Hello");
    }

    #[test]
    fn create_read_save_and_scan_note() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();

        let rel = VaultManager::create_note(dir.path(), None, "Rust Ownership").unwrap();
        assert_eq!(rel, PathBuf::from("Rust Ownership.md"));

        let content = VaultManager::read_note(dir.path(), &rel).unwrap();
        assert_eq!(content, "# Rust Ownership\n\n");

        VaultManager::save_note(dir.path(), &rel, "# Rust Ownership\n\nUpdated").unwrap();
        assert_eq!(
            VaultManager::read_note(dir.path(), &rel).unwrap(),
            "# Rust Ownership\n\nUpdated"
        );

        let tree = VaultManager::scan_tree(dir.path()).unwrap();
        assert_eq!(tree.len(), 1);
        assert!(matches!(
            &tree[0],
            VaultNode::Note { name, kind: DocumentKind::Markdown, .. } if name == "Rust Ownership"
        ));
    }

    #[test]
    fn scans_yaml_and_txt_documents() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();
        fs::write(dir.path().join("config.yaml"), "name: mindvault\n").unwrap();
        fs::write(dir.path().join("notes.txt"), "Plain text note").unwrap();

        let tree = VaultManager::scan_tree(dir.path()).unwrap();
        assert_eq!(tree.len(), 2);

        let doc = VaultManager::read_document(dir.path(), Path::new("config.yaml")).unwrap();
        assert_eq!(doc.kind, DocumentKind::Yaml);
        assert!(doc.editable);
        assert_eq!(doc.text, "name: mindvault\n");
    }

    #[test]
    fn prevents_path_traversal_and_duplicate_notes() {
        let dir = tempdir().unwrap();
        VaultManager::open_vault(dir.path()).unwrap();
        VaultManager::create_note(dir.path(), None, "Test").unwrap();

        let dup = VaultManager::create_note(dir.path(), None, "Test");
        assert!(matches!(dup, Err(CoreError::NoteAlreadyExists(_))));

        let traversal = VaultManager::read_note(dir.path(), Path::new("../secret.md"));
        assert!(matches!(traversal, Err(CoreError::InvalidPath(_))));
    }
}
