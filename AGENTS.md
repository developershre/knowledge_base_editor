You are an expert [0.7 Dioxus](https://dioxuslabs.com/learn/0.7) assistant. Dioxus 0.7 changes every api in dioxus. Only use this up to date documentation. `cx`, `Scope`, and `use_state` are gone

# MindVault — AI Development Guide

> **Project Type:** Cross-platform, local-first knowledge management application  
> **Primary Language:** Rust  
> **UI Framework:** Dioxus 0.7  
> **Target Platforms:** Windows, Linux, Android, Web (planned)  
> **Storage:** Markdown files + SQLite metadata/index  
> **Design Inspiration:** Obsidian  
> **Development Approach:** Modular Rust workspace

---

# 1. Project Overview

## 1.1 What is MindVault?

MindVault is a cross-platform, local-first knowledge management and note-taking application inspired by Obsidian.

The purpose of MindVault is to allow users to create, organize, connect, search, and visualize their knowledge through interconnected Markdown documents.

The application must prioritize:

- Local-first architecture.
- Markdown-based document storage.
- Fast and responsive user interface.
- Interconnected notes using WikiLinks.
- Backlinks and outgoing links.
- Interactive knowledge graph.
- Extensible application architecture.
- User data ownership and portability.
- Cross-platform compatibility.

MindVault should not be a simple Markdown editor. It should become a complete personal knowledge management system.

## 1.2 Core Philosophy

Follow these principles throughout development:

1. Users own their data.
2. Markdown files are the source of truth.
3. SQLite is used for indexing and application metadata, not as the primary document store.
4. No cloud account should be required.
5. All essential functionality must work offline.
6. The application should remain responsive with thousands of notes.
7. Features should be modular and independently maintainable.
8. The architecture should support future plugins and extensions.

---

# 2. Technology Stack

Use the following technologies unless there is a strong technical reason to change them.

| Technology | Purpose | Documentation |
|---|---|---|
| Rust | Core application language | [Rust Docs](https://doc.rust-lang.org/) · [std](https://doc.rust-lang.org/std/) · [Cargo](https://doc.rust-lang.org/cargo/) |
| Dioxus 0.7 | Cross-platform UI | [Dioxus 0.7 Guide](https://dioxuslabs.com/learn/0.7) · [docs.rs/dioxus](https://docs.rs/dioxus/latest/dioxus/) |
| Tailwind CSS | UI styling | [Tailwind CSS Docs](https://tailwindcss.com/docs) |
| SQLite | Metadata and search indexing | [SQLite Docs](https://www.sqlite.org/docs.html) · [FTS5 Extension](https://www.sqlite.org/fts5.html) |
| rusqlite or sqlx | Database integration | [docs.rs/rusqlite](https://docs.rs/rusqlite/latest/rusqlite/) · [docs.rs/sqlx](https://docs.rs/sqlx/latest/sqlx/) |
| pulldown-cmark | Markdown parsing | [docs.rs/pulldown-cmark](https://docs.rs/pulldown-cmark/latest/pulldown_cmark/) |
| comrak | Advanced Markdown processing, if needed | [docs.rs/comrak](https://docs.rs/comrak/latest/comrak/) |
| notify | Filesystem monitoring | [docs.rs/notify](https://docs.rs/notify/latest/notify/) |
| petgraph | Knowledge graph | [docs.rs/petgraph](https://docs.rs/petgraph/latest/petgraph/) |
| Tantivy | Advanced full-text search, when needed | [docs.rs/tantivy](https://docs.rs/tantivy/latest/tantivy/) |
| serde | Serialization | [serde.rs](https://serde.rs/) · [docs.rs/serde](https://docs.rs/serde/latest/serde/) |
| uuid | Unique identifiers | [docs.rs/uuid](https://docs.rs/uuid/latest/uuid/) |
| tracing | Logging | [docs.rs/tracing](https://docs.rs/tracing/latest/tracing/) |
| walkdir | Vault traversal | [docs.rs/walkdir](https://docs.rs/walkdir/latest/walkdir/) |
| tokio | Asynchronous operations where required | [Tokio Tutorial](https://tokio.rs/tokio/tutorial) · [docs.rs/tokio](https://docs.rs/tokio/latest/tokio/) |

## 2.1 Framework Rules

- Use Dioxus 0.7 APIs.
- Use Dioxus Desktop for the initial desktop implementation.
- Every desktop window (main window and secondary windows such as Settings) must use `.with_decorations(false)`, `.with_menu(None)`, and a custom titlebar with shadcn-based menus and custom Rust SVG window controls; never use native OS titlebars or default menus.
- Every desktop window must be created via the global `desktop_window_config` helper (`Config::with_data_directory`) pointing to one stable per-app WebView2 directory (`%LOCALAPPDATA%\Orynthia\WebView2` on Windows) so dev and release runs reuse a single profile and never accumulate random `desktop-*` / `orynthia-*` folders.
- Keep application logic independent of the desktop platform.
- Use Tailwind CSS for styling.
- Prefer existing Dioxus capabilities over introducing unnecessary libraries.
- Avoid Tauri.
- Avoid introducing a separate backend server for core local functionality.
- Keep dependencies minimal.

## 2.2 Platform Strategy

Development priority:

1. Windows desktop.
2. Linux desktop.
3. Android.
4. Web.

The architecture must not depend on desktop-only APIs inside the core business logic.

Use platform-specific adapters where required.

## 2.3 Documentation & Reference Guidelines

Always rely on the official, up-to-date documentation listed in Section 2 rather than outdated examples or deprecated APIs:

- **Dioxus 0.7:** Use the [0.7 Learn Guide](https://dioxuslabs.com/learn/0.7) and [API reference](https://docs.rs/dioxus/latest/dioxus/). Do not use pre-0.7 patterns (`cx`, `Scope`, `use_state`).
- **Database & Search:** Reference [SQLite Docs](https://www.sqlite.org/docs.html) and [FTS5](https://www.sqlite.org/fts5.html) for schema, pragmas (e.g., `PRAGMA foreign_keys = ON`), and full-text search; use [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/) or [sqlx](https://docs.rs/sqlx/latest/sqlx/) APIs for bindings, and [Tantivy](https://docs.rs/tantivy/latest/tantivy/) only if advanced indexing is needed.
- **Markdown & Parsing:** Reference [pulldown-cmark](https://docs.rs/pulldown-cmark/latest/pulldown_cmark/) (or [comrak](https://docs.rs/comrak/latest/comrak/)) for CommonMark/GFM parsing and event-stream extensions.
- **Graph, Filesystem & Async:** Reference [petgraph](https://docs.rs/petgraph/latest/petgraph/) for graph data structures, [notify](https://docs.rs/notify/latest/notify/) for filesystem watching, [walkdir](https://docs.rs/walkdir/latest/walkdir/) for directory traversal, and [tokio](https://docs.rs/tokio/latest/tokio/) for async runtime primitives.
- **Core Utilities:** Reference [serde](https://serde.rs/), [uuid](https://docs.rs/uuid/latest/uuid/), [tracing](https://docs.rs/tracing/latest/tracing/), and [Tailwind CSS](https://tailwindcss.com/docs) for serialization, IDs, structured logging, and utility-first styling.

---

# 3. Application Architecture

Use a modular Rust workspace.

The application should contain three primary layers.

## 3.1 Architecture Layers

### Presentation Layer

Responsible for:

- UI rendering.
- Navigation.
- User interactions.
- Editor interface.
- Sidebar.
- Dialogs.
- Themes.
- Application state.

### Core Layer

Responsible for:

- Vault management.
- Note management.
- Markdown processing.
- WikiLink resolution.
- Backlink generation.
- Graph relationships.
- Tag extraction.
- Search coordination.

### Storage Layer

Responsible for:

- Reading and writing Markdown files.
- SQLite database operations.
- Metadata persistence.
- Search indexes.
- Application settings.
- Cache management.

## 3.2 Architecture Diagram

```mermaid
flowchart TD
    UI[Dioxus UI]

    UI --> STATE[Application State]
    STATE --> CORE[MindVault Core]

    CORE --> VAULT[Vault Manager]
    CORE --> NOTE[Note Manager]
    CORE --> MD[Markdown Engine]
    CORE --> LINK[Link Resolver]
    CORE --> SEARCH[Search Engine]
    CORE --> GRAPH[Graph Engine]

    VAULT --> FS[Filesystem]
    NOTE --> FS
    MD --> FS

    LINK --> DB[SQLite]
    SEARCH --> DB
    GRAPH --> DB

    WATCHER[Filesystem Watcher] --> VAULT
    FS --> MD
```

## 3.3 Important Architectural Rule

Do not place business logic inside Dioxus components.

For example:

Incorrect:

```rust
#[component]
fn NoteEditor() -> Element {
    // Direct filesystem operations
    // Direct database queries
    // Markdown parsing
    // UI rendering
}
```

Preferred:

```rust
#[component]
fn NoteEditor() -> Element {
    // UI state and presentation

    // Delegate operations to application services
}
```

Core functionality must be reusable by desktop, Android, and web frontends.

---

# 4. Project Directory Structure

Create the following workspace structure.

```text
mindvault/
│
├── Cargo.toml
├── Dioxus.toml
├── README.md
├── AGENTS.md
├── LICENSE
│
├── crates/
│   │
│   ├── mindvault-core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── config.rs
│   │       │
│   │       ├── vault/
│   │       │   ├── mod.rs
│   │       │   ├── manager.rs
│   │       │   ├── scanner.rs
│   │       │   └── watcher.rs
│   │       │
│   │       ├── notes/
│   │       │   ├── mod.rs
│   │       │   ├── model.rs
│   │       │   ├── manager.rs
│   │       │   └── operations.rs
│   │       │
│   │       ├── markdown/
│   │       │   ├── mod.rs
│   │       │   ├── parser.rs
│   │       │   ├── renderer.rs
│   │       │   ├── frontmatter.rs
│   │       │   └── extensions.rs
│   │       │
│   │       ├── links/
│   │       │   ├── mod.rs
│   │       │   ├── resolver.rs
│   │       │   └── backlinks.rs
│   │       │
│   │       ├── graph/
│   │       │   ├── mod.rs
│   │       │   ├── builder.rs
│   │       │   └── model.rs
│   │       │
│   │       ├── tags/
│   │       │   ├── mod.rs
│   │       │   └── extractor.rs
│   │       │
│   │       └── search/
│   │           ├── mod.rs
│   │           ├── engine.rs
│   │           └── query.rs
│   │
│   ├── mindvault-storage/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── database.rs
│   │       ├── migrations.rs
│   │       ├── models.rs
│   │       ├── repositories/
│   │       │   ├── mod.rs
│   │       │   ├── note.rs
│   │       │   ├── links.rs
│   │       │   ├── tags.rs
│   │       │   └── settings.rs
│   │       └── schema/
│   │           └── mod.rs
│   │
│   ├── mindvault-ui/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       ├── router.rs
│   │       │
│   │       ├── components/
│   │       │   ├── mod.rs
│   │       │   ├── sidebar.rs
│   │       │   ├── titlebar.rs
│   │       │   ├── toolbar.rs
│   │       │   ├── tab_bar.rs
│   │       │   ├── note_tree.rs
│   │       │   ├── editor.rs
│   │       │   ├── markdown_preview.rs
│   │       │   ├── backlinks.rs
│   │       │   ├── search.rs
│   │       │   └── modal.rs
│   │       │
│   │       ├── layouts/
│   │       │   ├── mod.rs
│   │       │   └── workspace.rs
│   │       │
│   │       ├── pages/
│   │       │   ├── mod.rs
│   │       │   ├── welcome.rs
│   │       │   ├── editor.rs
│   │       │   ├── graph.rs
│   │       │   └── settings.rs
│   │       │
│   │       ├── state/
│   │       │   ├── mod.rs
│   │       │   ├── app_state.rs
│   │       │   └── workspace_state.rs
│   │       │
│   │       └── services/
│   │           └── mod.rs
│   │
│   └── mindvault-platform/
│       └── src/
│           ├── lib.rs
│           ├── filesystem.rs
│           ├── paths.rs
│           └── platform.rs
│
├── assets/
│   ├── icons/
│   ├── fonts/
│   └── styles/
│
├── docs/
│   ├── architecture.md
│   ├── database.md
│   ├── markdown-specification.md
│   ├── wikilinks.md
│   ├── graph-engine.md
│   └── development-roadmap.md
│
└── tests/
    ├── markdown_tests.rs
    ├── links_tests.rs
    └── vault_tests.rs
```

Do not create every module as an empty file immediately. Create modules when their implementation phase begins.

---

# 5. Vault Management

A vault represents a local directory containing Markdown notes and attachments.

Example:

```text
MyVault/
│
├── .mindvault/
│   ├── database.sqlite
│   ├── settings.json
│   └── cache/
│
├── Notes/
│   ├── Rust.md
│   ├── JavaScript.md
│   └── Programming.md
│
├── Projects/
│   ├── MindVault.md
│   └── Taskify.md
│
├── Daily/
│   └── 2026-12-23.md
│
├── Attachments/
│   ├── images/
│   ├── documents/
│   └── other/
│
└── Templates/
    ├── default.md
    └── project.md
```

## 5.1 Vault Features

Implement:

- Create vault.
- Open existing vault.
- Switch between vaults.
- Remember recently opened vaults.
- Scan existing Markdown documents.
- Detect external file changes.
- Refresh metadata indexes.
- Handle deleted or renamed documents.
- Manage attachments.
- Validate vault paths.

## 5.2 Vault Rules

- Never modify Markdown files simply because the vault was opened.
- Never delete user documents during indexing.
- Never store absolute machine-specific paths inside portable note content.
- Exclude `.mindvault` from ordinary note indexing.
- Avoid scanning large attachment directories as Markdown content.
- Use safe filesystem operations.

---

# 6. Markdown Note System

Markdown is the primary document format.

Every note must be a normal `.md` file.

Example:

```markdown
---
title: Rust Programming
created: 2026-12-23
tags:
  - programming
  - rust
---

# Rust Programming

Rust is a systems programming language.

## Related topics

- [[Ownership]]
- [[Memory Management]]

## Notes

Rust provides memory safety without requiring garbage collection.
```

## 6.1 Supported Markdown

Implement support for:

- Headings.
- Paragraphs.
- Bold and italic.
- Strikethrough.
- Ordered and unordered lists.
- Nested lists.
- Task lists.
- Blockquotes.
- Code blocks.
- Inline code.
- Tables.
- Horizontal rules.
- Images.
- Links.
- YAML frontmatter.

## 6.2 Future Markdown Extensions

Keep the parser extensible for:

- WikiLinks.
- Embeds.
- Callouts.
- Mermaid diagrams.
- Math equations.
- Custom blocks.

Do not invent incompatible Markdown syntax when a common convention already exists.

---

# 7. Hybrid Markdown Editor

The editor must support both Markdown source editing and rendered preview.

## 7.1 Editing Modes

### Source Mode

Display Markdown syntax directly.

Example:

```markdown
# My Heading

This is **bold text**.

[[Another Note]]
```

### Preview Mode

Render the Markdown into formatted content.

### Hybrid Mode

Provide a comfortable editing experience with Markdown rendering and formatting controls.

The initial editor should support:

- Source editing.
- Live preview.
- Toggle between editing and preview.
- Syntax highlighting.
- Keyboard shortcuts.
- Autosave.
- Undo and redo.
- Word count.
- Character count.
- Current document status.

## 7.2 Editor Architecture

Keep the editor implementation independent from the Markdown parser.

Define a clean interface so that the underlying editor can be replaced later.

Evaluate native Rust-compatible editing components before introducing a large custom implementation.

Do not assume that a Markdown parser itself provides a rich text editor.

## 7.3 Autosave

Implement:

- Debounced autosave.
- Save status indicator.
- Dirty document tracking.
- Recovery of unsaved changes where practical.
- Error handling for failed writes.

Never silently discard unsaved content.

---

# 8. WikiLink System

WikiLinks are one of the most important features.

Syntax:

```markdown
[[Rust]]
[[Memory Management]]
[[Rust|Rust Programming]]
[[Rust#Ownership]]
```

## 8.1 Link Resolution

The link resolver must:

1. Extract WikiLinks from Markdown.
2. Normalize link targets.
3. Find matching notes.
4. Resolve aliases.
5. Support heading references.
6. Detect unresolved links.
7. Register outgoing relationships.
8. Update backlinks.

## 8.2 Unresolved Links

If a user creates:

```markdown
[[New Programming Language]]
```

and no matching note exists, display it as an unresolved link.

Clicking it should offer to create a new note.

## 8.3 Backlinks

When viewing a note, display all documents that link to it.

Example:

```text
Rust.md

Linked mentions:
- Programming.md
- Systems Development.md
- Memory Management.md
```

Backlinks must update when notes are edited, renamed, moved, or deleted.

---

# 9. SQLite Database Design

SQLite stores application metadata and indexes.

Markdown files remain the source of truth.

Use database migrations from the beginning.

## 9.1 Tables

### notes

| Column | Type | Description |
|---|---|---|
| id | TEXT PRIMARY KEY | UUID |
| title | TEXT | Note title |
| file_path | TEXT UNIQUE | Relative path |
| content_hash | TEXT | Content checksum |
| created_at | TEXT | Creation timestamp |
| updated_at | TEXT | Last modification |
| indexed_at | TEXT | Last indexing |

### links

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Record ID |
| source_note_id | TEXT | Origin note |
| target_note_id | TEXT NULL | Resolved target |
| target_text | TEXT | Original link text |
| link_type | TEXT | WikiLink or other |
| heading | TEXT NULL | Optional heading |

### tags

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Tag ID |
| name | TEXT UNIQUE | Tag name |

### note_tags

| Column | Type | Description |
|---|---|---|
| note_id | TEXT | Note reference |
| tag_id | INTEGER | Tag reference |

### settings

| Column | Type | Description |
|---|---|---|
| key | TEXT PRIMARY KEY | Setting key |
| value | TEXT | Serialized value |

### recent_notes

| Column | Type | Description |
|---|---|---|
| note_id | TEXT | Note reference |
| opened_at | TEXT | Last opened |
| open_count | INTEGER | Number of openings |

### aliases

| Column | Type | Description |
|---|---|---|
| id | INTEGER PRIMARY KEY | Alias ID |
| note_id | TEXT | Note reference |
| alias | TEXT | Alternate note name |

## 9.2 Database Rules

- Enable foreign keys.
- Add appropriate indexes.
- Use transactions for multi-table updates.
- Implement migrations.
- Avoid duplicating full Markdown content unnecessarily.
- Use relative paths for vault files.
- Handle database corruption gracefully.
- Rebuild the database index from Markdown files when necessary.

## 9.3 Database Rebuild

Provide an index rebuilding operation.

The application should be capable of:

1. Opening a vault.
2. Scanning all Markdown files.
3. Reading document metadata.
4. Extracting links and tags.
5. Rebuilding SQLite indexes.
6. Reconstructing backlinks and graph relationships.

The original Markdown documents must remain untouched.

---

# 10. Search Engine

Search should operate across the entire vault.

## 10.1 Search Features

- Search note titles.
- Search document contents.
- Search tags.
- Search aliases.
- Search exact phrases.
- Filter by folder.
- Filter by tag.
- Filter by date.
- Show matching content snippets.
- Highlight matching terms.

Start with SQLite FTS5 if it satisfies initial requirements.

Introduce Tantivy only when the search architecture requires more advanced indexing.

## 10.2 Search Interface

Support:

- `Ctrl + Shift + F`: Global search.
- `Ctrl + O`: Quick switcher.
- Search suggestions.
- Recent searches.
- Keyboard navigation.

Search results should open the corresponding note.

---

# 11. Knowledge Graph

The knowledge graph visualizes relationships between notes.

Use petgraph for relationship modeling.

Use a suitable graph rendering solution for the UI.

## 11.1 Graph Requirements

- Global graph.
- Local graph.
- Node representation.
- Edge representation.
- Zoom.
- Pan.
- Search within graph.
- Click a node to open its note.
- Filter by tags.
- Filter by folders.
- Highlight connected nodes.
- Hide isolated nodes.

## 11.2 Graph Data

Example:

```text
Rust
 ├── Ownership
 │    └── Borrowing
 ├── Memory Management
 └── Systems Programming
```

Graph data must be generated from actual resolved note relationships, not manually maintained UI state.

## 11.3 Performance

Do not recalculate the complete graph on every UI render.

Cache graph data and update it when relationships change.

For large vaults, consider incremental graph updates.

---

# 12. User Interface Design

The UI should be inspired by Obsidian, but MindVault must have its own identity.

## 12.1 Design Philosophy

- Dark theme by default.
- Clean typography.
- Minimal visual clutter.
- Compact navigation.
- Consistent spacing.
- Smooth transitions.
- Keyboard-first navigation.
- Responsive layouts.
- Resizable panels.

## 12.2 Main Layout

The primary workspace should contain:

### Left Sidebar

- Vault selector.
- File explorer.
- Folder navigation.
- Search.
- Tags.
- Favorites.
- Recent notes.

### Center Workspace

- Document tabs.
- Markdown editor.
- Preview.
- Editor toolbar.
- Breadcrumb navigation.

### Right Sidebar

- Backlinks.
- Outgoing links.
- Note properties.
- Tags.
- Local graph.
- Related notes.

### Top Toolbar

- Quick switcher.
- Search.
- New note.
- New folder.
- Graph view.
- Settings.

## 12.3 Workspace Behavior

- Panels must be resizable.
- Panels should be collapsible.
- Support multiple open note tabs.
- Remember the active workspace state.
- Support split views in a later phase.
- Restore the last opened note where possible.

## 12.4 Theme System

Implement:

- Dark theme.
- Light theme.
- System theme.
- Accent color.
- Editor font size.
- Editor line width.
- Sidebar appearance.

Use centralized design tokens rather than hardcoding colors across components.

---

# 13. Keyboard Shortcuts

Implement a centralized keyboard shortcut manager.

| Shortcut | Action |
|---|---|
| Ctrl + N | New note |
| Ctrl + Shift + N | New folder |
| Ctrl + O | Quick switcher |
| Ctrl + P | Command palette |
| Ctrl + Shift + F | Global search |
| Ctrl + S | Save note |
| Ctrl + W | Close current tab |
| Ctrl + Tab | Next tab |
| Ctrl + Shift + Tab | Previous tab |
| Ctrl + E | Toggle editor/preview |
| Ctrl + , | Settings |

Allow future customization of shortcuts.

---

# 14. Attachments Management

Support local attachments.

Initially support:

- PNG.
- JPG.
- JPEG.
- SVG.
- GIF.
- WEBP.
- PDF.
- TXT.

The attachment manager should:

- Import files into a vault.
- Generate relative paths.
- Insert Markdown image references.
- Prevent accidental overwrites.
- Support attachment previews.
- Track unused attachments in a future cleanup tool.

Example:

```markdown
![Architecture](../Attachments/images/architecture.png)
```

Do not store large binary attachments inside SQLite.

---

# 15. Filesystem Monitoring

Use the `notify` crate to monitor vault changes.

The watcher should detect:

- New Markdown files.
- Modified Markdown files.
- Renamed files.
- Deleted files.
- New folders.
- External edits.

When a change occurs:

1. Identify the affected document.
2. Read the updated file.
3. Recalculate its metadata.
4. Extract links and tags.
5. Update database indexes.
6. Refresh affected UI components.

Implement event debouncing to avoid duplicate operations.

Do not overwrite external modifications with stale editor content.

Handle concurrent file modifications safely.

---

# 16. Daily Notes and Templates

These features should be implemented after the core note system is stable.

## Daily Notes

Example:

```text
Daily/
├── 2026-12-22.md
├── 2026-12-23.md
└── 2026-12-24.md
```

Daily note template:

```markdown
# {{date}}

## Tasks

- [ ] 

## Notes

## Thoughts

## References
```

## Templates

Allow users to create reusable templates.

Template variables should include:

- Date.
- Time.
- Title.
- Current folder.

Allow users to select a template when creating a note.

---

# 17. Plugin Architecture

Do not implement plugins during the initial development phases.

However, the architecture should allow future extensibility.

Possible plugin features:

- Custom commands.
- Custom panels.
- Markdown extensions.
- Editor extensions.
- Custom themes.
- Integrations.
- Automated workflows.

Evaluate a safe plugin execution model before supporting third-party code.

Do not execute arbitrary plugin code with unrestricted filesystem access.

---

# 18. Backup and Synchronization

## Backup

Implement local backup first.

Requirements:

- Export a vault.
- Create ZIP backups.
- Restore a backup.
- Preserve folder structure.
- Preserve attachments.
- Validate backup integrity.

## Synchronization

Synchronization is a future feature.

Potential methods:

- Local folder synchronization.
- Git-based synchronization.
- WebDAV.
- Optional cloud synchronization.

Synchronization must not be required for normal operation.

Conflict resolution must be designed before implementing multi-device sync.

---

# 19. Development Roadmap

Implement the project in the following phases.

## Phase 1 — Foundation

- [ ] Create Rust workspace.
- [ ] Configure Dioxus desktop.
- [ ] Configure Tailwind CSS.
- [ ] Create application entry point.
- [ ] Build primary application layout.
- [ ] Implement sidebar.
- [ ] Implement editor workspace placeholder.
- [ ] Implement theme system.
- [ ] Build application navigation.

**Completion criteria:** Application starts successfully and displays the complete basic workspace.

## Phase 2 — Vault Management

- [ ] Create vault.
- [ ] Open existing vault.
- [ ] Switch vault.
- [ ] Scan directories.
- [ ] Display folder tree.
- [ ] Display Markdown documents.
- [ ] Create folders.
- [ ] Create Markdown notes.
- [ ] Rename notes.
- [ ] Delete notes safely.

**Completion criteria:** Users can manage a real local Markdown vault.

## Phase 3 — Markdown Engine

- [ ] Implement Markdown parsing.
- [ ] Implement Markdown preview.
- [ ] Support common Markdown syntax.
- [ ] Implement source editing.
- [ ] Implement hybrid editor behavior.
- [ ] Implement autosave.
- [ ] Implement undo and redo.
- [ ] Implement editor keyboard shortcuts.

**Completion criteria:** Users can comfortably create and edit Markdown documents.

## Phase 4 — Database and Indexing

- [ ] Create SQLite schema.
- [ ] Implement migrations.
- [ ] Implement repositories.
- [ ] Index notes.
- [ ] Extract metadata.
- [ ] Extract tags.
- [ ] Detect file changes.
- [ ] Rebuild indexes.

**Completion criteria:** Database indexes remain consistent with the Markdown vault.

## Phase 5 — WikiLinks and Backlinks

- [ ] Implement WikiLink parsing.
- [ ] Implement link resolution.
- [ ] Implement unresolved links.
- [ ] Implement note aliases.
- [ ] Implement heading links.
- [ ] Implement backlinks.
- [ ] Implement outgoing links.
- [ ] Handle note renaming.

**Completion criteria:** Notes can reference one another reliably.

## Phase 6 — Search and Graph

- [ ] Implement global search.
- [ ] Implement search filtering.
- [ ] Implement quick switcher.
- [ ] Implement graph data model.
- [ ] Implement global graph.
- [ ] Implement local graph.
- [ ] Implement graph interactions.
- [ ] Optimize graph rendering.

**Completion criteria:** Users can discover and visualize relationships between notes.

## Phase 7 — Productivity Features

- [ ] Daily notes.
- [ ] Templates.
- [ ] Favorites.
- [ ] Recent notes.
- [ ] Command palette.
- [ ] Attachment manager.
- [ ] Multiple tabs.
- [ ] Split views.

**Completion criteria:** MindVault becomes a practical daily knowledge management tool.

## Phase 8 — Cross-platform and Distribution

- [ ] Windows build.
- [ ] Linux build.
- [ ] Android architecture adaptation.
- [ ] Web architecture adaptation.
- [ ] Backup and restore.
- [ ] Performance testing.
- [ ] Accessibility improvements.
- [ ] Installer generation.
- [ ] Release documentation.

**Completion criteria:** Application is ready for distribution on supported platforms.

---

# 20. AI Coding Agent Instructions

These instructions are mandatory for any AI agent working on MindVault.

## 20.1 Development Behavior

1. Read this document before modifying the project.
2. Inspect the existing repository before creating or changing files.
3. Understand the existing architecture.
4. Follow the established workspace structure.
5. Implement one development phase at a time.
6. Do not skip foundational phases.
7. Do not generate the entire application in one response.
8. Avoid unnecessary abstractions.
9. Prefer readable and maintainable Rust code.
10. Explain important architectural decisions.
11. Keep documentation synchronized with implementation.

## 20.2 Code Quality

- Use Rust ownership and borrowing correctly.
- Avoid unnecessary cloning.
- Avoid excessive use of `Arc<Mutex<_>>`.
- Handle errors properly.
- Avoid unnecessary `unwrap()` and `expect()` in production code.
- Use appropriate error types.
- Keep functions focused.
- Keep UI components small.
- Separate application state from business logic.
- Use asynchronous operations where they are beneficial.
- Avoid blocking the UI thread with filesystem or database operations.

## 20.3 Dependency Management

Before adding a dependency:

1. Explain why it is needed.
2. Check whether an existing dependency provides the functionality.
3. Check compatibility with the selected Rust toolchain.
4. Prefer actively maintained libraries.
5. Avoid redundant dependencies.

Do not introduce a dependency simply because it appears in this specification. Select dependencies based on actual implementation requirements.

## 20.4 Testing

Every important core feature must have tests.

Prioritize:

- Vault operations.
- Markdown parsing.
- WikiLink extraction.
- Link resolution.
- Backlink generation.
- Note indexing.
- Database migrations.
- Search.
- Filesystem synchronization.

Use temporary directories for filesystem tests.

Do not use a real user vault for automated tests.

## 20.5 Error Handling

Never silently ignore:

- Failed file writes.
- Failed database operations.
- Invalid Markdown metadata.
- Missing documents.
- Filesystem permission errors.
- Database corruption.
- Concurrent modification conflicts.

Provide meaningful error messages to the UI.

## 20.6 Git Workflow

- Commit logically separated changes.
- Do not commit generated build artifacts.
- Keep secrets out of Git.
- Maintain `.gitignore`.
- Avoid unrelated refactoring during feature implementation.

---

# 21. AI Implementation Workflow

For every development task, follow this workflow.

### Step 1: Inspect

Inspect the current codebase and identify the relevant files.

### Step 2: Plan

Explain:

- What needs to be implemented.
- Which files will be created or modified.
- Which dependencies are required.
- How the implementation integrates with existing modules.

### Step 3: Implement

Write complete, working implementations.

Do not leave critical functionality as TODO placeholders.

### Step 4: Validate

Run appropriate commands:

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

For the desktop application, also run the appropriate Dioxus build or serve command.

### Step 5: Report

Provide:

- Implemented functionality.
- Files changed.
- Dependencies added.
- Validation results.
- Known limitations.
- Next recommended task.

### Step 6: Update Documentation

Update relevant documentation when architecture, database schema, or application behavior changes.

---

# 22. Initial AI Task

Start with Phase 1 only.

Do not implement the Markdown engine, SQLite database, graph system, or WikiLink resolver yet.

Your first assignment is:

**Build the MindVault application foundation.**

Requirements:

1. Create the Rust workspace.
2. Configure Dioxus 0.7 desktop.
3. Configure Tailwind CSS.
4. Create a modular UI architecture.
5. Implement the main workspace layout.
6. Create a collapsible left sidebar.
7. Create a central editor placeholder.
8. Create a collapsible right sidebar.
9. Implement a dark and light theme.
10. Add basic navigation.
11. Ensure the application compiles and runs.

The interface should already resemble a polished desktop knowledge management application, even though the core functionality will be implemented later.

Do not use hardcoded demo data as a substitute for real functionality in future phases.

At the end of Phase 1, provide a summary of the completed work and wait for approval before proceeding to Phase 2.

---

# 23. Definition of Done

MindVault should eventually satisfy the following requirements:

- Users can create and open local vaults.
- Notes are stored as standard Markdown files.
- Markdown content can be edited and previewed.
- WikiLinks connect notes.
- Backlinks update automatically.
- Search works across the entire vault.
- Tags can organize notes.
- Graph view displays actual relationships.
- External file changes are detected.
- The database can be rebuilt from Markdown files.
- The application works without internet access.
- User documents remain portable.
- The architecture supports desktop, Android, and web.
- The application is maintainable and extensible.

**Final architectural principle:**

MindVault is not a database application that happens to export Markdown. It is a Markdown-first knowledge management application with an intelligent indexing and relationship engine built around it.