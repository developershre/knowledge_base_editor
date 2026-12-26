# Orynthia (MindVault) — Feature Status

This document tracks what is currently implemented across Core, Storage, and UI, and what remains to be implemented.

---

## 1. Implemented Features (Core, Storage & UI)

### Workspace, Window & Navigation UI
- **Custom Frameless Desktop Window** (`packages/desktop/src/components/titlebar.rs`): Custom titlebar with `File` / `Edit` / `View` / `Help` menubar, custom SVG minimize/maximize/close window controls, and right-panel quick icons in the titlebar.
- **Multi-Tab Workspace & History** (`packages/desktop/src/views/home.rs`, `packages/desktop/src/state.rs`): Open multiple document/AI tabs, close/switch tabs (`Ctrl+W`, `Ctrl+Tab`), back/forward navigation (`Alt+Left` / `Alt+Right`), and session restoration via `.oryntia/workspace.json`.
- **Collapsible Sidebars** (`packages/desktop/src/components/left_sidebar.rs`, `packages/desktop/src/components/right_sidebar.rs`):
  - **Left Sidebar** (closed by default): File Explorer, Search, Bookmarks, and Tags.
  - **Right Sidebar**: Backlinks, Outgoing Links, Properties, Outline, and AI Assistant.
- **Welcome, Settings & About Views** (`packages/desktop/src/views/welcome.rs`, `packages/desktop/src/views/settings.rs`): Create/open/switch vaults, recent vaults list, dark/light theme, editor font size & line width, default editing mode, core plugin toggles, and multi-language UI (`packages/desktop/src/i18n.rs`).
- **Command Palette & Quick Switcher** (`packages/desktop/src/main.rs`): `Ctrl+P` command palette and `Ctrl+O` quick search.
- **Status Bar** (`packages/desktop/src/components/status_bar.rs`): Word/character counts, dirty/saved indicator, active editing mode, and vault stats.

### Vault & Storage Layer
- **Local-First Vault Management** (`crates/mindvault-core/src/vault.rs`): Create/open vaults, recursive directory scanning, create/rename/move/delete notes, folders, and `.canvas` files, Copy Path, and Reveal in System Explorer.
- **JSON Index & Persistence** (`crates/mindvault-storage/src/database.rs`): `.oryntia/index.json` and `.oryntia/workspace.json` storing indexed notes, links, tags, aliases, recent notes, bookmarks, settings, and graph edges.

### Markdown Editor & Document Viewing
- **Multi-Format Support** (`crates/mindvault-core/src/document.rs`, `packages/desktop/src/components/document_view.rs`): Markdown (`.md`), YAML, JSON, CSV, Code, Plain Text, Media (`media_viewer.rs`), and PDF.
- **Three Editing Modes**: **Live Preview (`Hybrid`)**, **Split View (`Split`)**, and **Source Mode (`Source`)** with explicit header mode buttons.
- **Live Preview Features**: YAML frontmatter Properties panel, collapsible headings, interactive task checkboxes (`[ ]` ↔ `[x]`), tables, fenced code blocks, callouts (`> [!NOTE]`), WikiLinks (`[[Note]]`, `[[Note#Heading]]`, `[[Note|Alias]]`), and unresolved link creation.
- **Notepad & Text Editor Features**: Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), Cut/Copy/Paste (`Ctrl+X` / `Ctrl+C` / `Ctrl+V`), Select All (`Ctrl+A`), In-Note Find & Replace (`Ctrl+F` / `Ctrl+H`) with Match Case (`Aa`), `Tab`/`Shift+Tab` indent/unindent, `Ctrl+D` duplicate line, and `Ctrl+B`/`Ctrl+I` formatting.

### Infinite Vector Canvas & Note Embedding
- **Vector Canvas Editor** (`crates/mindvault-core/src/canvas.rs`, `packages/desktop/src/views/canvas.rs`): Frames, Sections, Shapes (Rectangle, Rounded Rect, Ellipse, Diamond, Hexagon, Pill), Code blocks, Text cards, Freehand paths, Images/Files, Curved/Straight/Orthogonal connectors, snap/grid, pan/zoom, undo/redo, JSON/SVG export, and shadcn toolbar/popovers.
- **Canvas Fragment Linking & Inline Note Frame** (`packages/desktop/src/components/document_view.rs`, `packages/desktop/src/state.rs`): `[[Canvas#Sample]]` and `![[Canvas#Sample]]` navigate to & focus the node/frame in Canvas and render a live, proportional, resizable SVG frame card inside the note (with bottom drag handle, `−`/`+` controls, and `|500` / `|800x500` height syntax).

### Knowledge Graph, PDF Editor & AI Assistant
- **Knowledge Graph** (`packages/desktop/src/views/graph.rs`): Global graph view and local split graph with pan/zoom and node click navigation.
- **PDF Viewer & Editor** (`crates/mindvault-core/src/pdf_editor.rs`, `packages/desktop/src/components/pdf_viewer.rs`): Page rendering, text annotations, highlights, drawn/typed signatures, and saving edits via `lopdf`.
- **AI Assistant** (`crates/mindvault-core/src/assistant/`, `packages/desktop/src/components/assistant_panel.rs`, `packages/desktop/src/views/assistant.rs`): Multi-provider client (Gemini, OpenAI, OpenRouter), available in both the right panel and as a dedicated workspace tab, with request interruption and chat reset controls.

---

## 2. Remaining / Intentionally Deferred

| Area | Status | Notes |
|---|---|---|
| **SQLite + FTS5 Storage** | Skipped (by choice) | Using local JSON index (`.oryntia/index.json` and `.oryntia/workspace.json`) instead of SQLite. |
| **Live Filesystem Watcher** | Implemented | `crates/mindvault-core/src/watcher.rs` (`notify`) watches open vaults with 350ms debounced tree/index/active-note refresh. |
| **Syntax-Highlighted Source Editor** | Implemented | CodeMirror 6 CSS & JS bundles are preloaded in `packages/desktop/src/main.rs` so `MarkdownEditor` initializes immediately in Source Mode. |
| **Advanced Search Filters** | Implemented | `mindvault-storage` supports `tag:#name`, `path:folder`, `"exact phrase"`, `after:YYYY-MM-DD`, and `before:YYYY-MM-DD`. |
| **Markdown Extensions** | Implemented | Inline `$...$` & display `$$...$$` math, offline Mermaid flowchart SVG rendering (`MermaidDiagramCard`), and transcluded `.md` note embeds (`![[Note]]` / `![[Note#Heading]]`). |
| **Multi-Pane Split Views & Templates** | Implemented | `Templates/` insertion (`{{title}}`, `{{date}}`) and secondary split pane (`SecondarySplitPane`) in the note menu. |
| **Automated Integration Tests** | Implemented | Added `crates/mindvault-core/tests/integration_tests.rs` and `crates/mindvault-storage/tests/search_tests.rs` (checked with `cargo check --workspace --all-targets`). |
| **Cross-Platform Parity (`web` / `mobile`)** | Remaining | `packages/web` and `packages/mobile` have minimal shells compared to `packages/desktop`. |
| **Third-Party Plugin System** | Deferred (by choice) | Core plugin toggles exist; external third-party plugin API is intentionally deferred. |
