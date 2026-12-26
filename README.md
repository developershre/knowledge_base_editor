<div align="center">

# Orynthia

**Local-First Knowledge Base, Markdown Workspace & Infinite Vector Canvas**

Write interconnected Markdown notes, sketch ideas on an infinite vector canvas, embed live canvas frames directly inside your notes, annotate and sign PDFs, and explore your knowledge graph — all stored locally in plain files you own.

[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](#tech-stack)
[![Dioxus](https://img.shields.io/badge/UI-Dioxus%200.7-blue.svg)](#tech-stack)
[![Local-First](https://img.shields.io/badge/Storage-Local--First%20Markdown-success.svg)](#local-first-philosophy)
[![License: MIT](https://img.shields.io/badge/License-MIT-lightgrey.svg)](#license)

</div>

---

## Why Orynthia?

Most note apps lock your thinking inside proprietary databases or separate your writing from your visual thinking. **Orynthia** brings them together in one fast, offline-capable desktop workspace:

- **Your files, your vault.** Every note is a standard `.md` file and every canvas is a `.canvas` JSON document in a local folder — no cloud account or lock-in required.
- **Visual thinking meets structured writing.** Design flows on an infinite vector canvas and embed any frame or section directly inside a Markdown note as a live, resizable preview.
- **All-in-one personal knowledge studio.** Edit Markdown, annotate and sign PDFs, navigate a live Knowledge Graph, and chat with your vault using your own AI API keys.

---

## Core Capabilities

### Markdown Notes & Hybrid Editing
- **Three Seamless Modes**: Switch anytime between **Live Preview** (`Hybrid`), **Split View** (Source + Preview), and **Source Mode**.
- **Rich Note Authoring**: YAML frontmatter properties, `#tags`, callouts (`> [!NOTE]`), tables, task checklists (`- [ ]`), collapsible headings, and syntax-fenced code blocks.
- **Familiar Editor Ergonomics**: Multi-step Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), In-Note Find & Replace (`Ctrl+F` / `Ctrl+H`) with Match Case, Cut/Copy/Paste/Select All (`Ctrl+A`), `Tab`/`Shift+Tab` indentation, and `Ctrl+B` / `Ctrl+I` formatting.

### Infinite Vector Canvas & Live Note Embeds
- **Vector Toolkit**: Create **Frames**, **Sections**, **Shapes** (Rectangle, Rounded Rect, Ellipse, Diamond, Hexagon, Pill), **Code** blocks, **Text** cards, **Freehand Paths**, **Images**, and **Connectors** (Curved, Straight, Orthogonal).
- **Embed Canvas Frames Inside Notes**: Link a full canvas or crop directly to a named `#Frame` or `#Section`:
  ```markdown
  ![[Architecture#Backend]]
  [[Architecture#Backend|500]]
  ```
  - Renders a live, interactive SVG frame card inside your note with an **Open in Canvas** button.
  - Resize previews directly with the bottom drag handle, `−` / `+` controls, or inline height syntax (`|500`, `|500px`, `|800x500`).

### Connected Knowledge Graph
- **WikiLinks & Backlinks**: Link notes with `[[Note]]`, `[[Note#Heading]]`, or `[[Note|Alias]]` and inspect linked mentions and outgoing links in the right panel.
- **Interactive Graph View**: Visualize vault-wide connections or a focused local graph split alongside your active note.

### Built-In PDF Viewer & Editor
- Open PDF documents directly inside workspace tabs.
- Add text annotations, highlights, and **drawn or typed signatures** without leaving your vault.

### Multi-Provider AI Assistant
- Connect your own API keys for **Gemini**, **OpenAI**, or **OpenRouter**.
- Use the assistant in the right sidebar or open it as a dedicated workspace tab, with request interruption and chat reset controls.

### Thoughtful Desktop Experience
- Custom frameless titlebar with native-feeling menus and window controls.
- Multi-tab workspace with navigation history (`Alt+Left` / `Alt+Right`), bookmarks, quick switcher (`Ctrl+O`), command palette (`Ctrl+P`), global vault search (`Ctrl+Shift+F`), dark/light themes, and multi-language UI support.

---

## Local-First Philosophy

1. **Plain Files First**: Your `.md` notes and `.canvas` files are the single source of truth.
2. **Offline by Default**: Everything works locally without an internet connection (except optional AI Assistant calls).
3. **Portable Vaults**: Move, back up, or version-control your vault folder with Git, Syncthing, or any file sync tool.

---

## Quick Start

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- Optional: [Dioxus CLI (`dx`)](https://dioxuslabs.com/learn/0.7/getting_started)

### Build & Run

```bash
# Clone the repository
git clone https://github.com/orynthia-app/orynthia.git
cd knowledge_base_editor

# Run the desktop application
cargo run -p desktop
```

Or run with Dioxus CLI:

```bash
cd packages/desktop
dx serve
```

### Verify Workspace Compilation

```bash
cargo check --workspace
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + N` | New note |
| `Ctrl + Shift + N` | New folder |
| `Ctrl + S` | Save active note |
| `Ctrl + F` | Find in note |
| `Ctrl + H` | Find & replace in note |
| `Ctrl + Shift + F` | Global vault search |
| `Ctrl + O` | Quick switcher |
| `Ctrl + P` | Command palette |
| `Ctrl + G` | Toggle Knowledge Graph |
| `Ctrl + Shift + D` | Open Database Builder (ERD Studio) |
| `Ctrl + Shift + A` | Toggle AI Assistant tab |
| `Ctrl + W` | Close current tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Next / Previous tab |
| `Ctrl + \` / `Ctrl + Shift + \` | Toggle Left / Right panel |
| `Alt + Left` / `Alt + Right` | Navigate back / forward |
| `Ctrl + A` | Select all |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
| `Ctrl + X` / `Ctrl + C` / `Ctrl + V` | Cut / Copy / Paste |
| `Ctrl + ,` | Open Settings |

---

## Architecture & Tech Stack

Orynthia is organized as a modular Rust workspace:

```text
knowledge_base_editor/
├── crates/
│   ├── mindvault-core/      # Vault scanning, Markdown/YAML/Canvas/PDF/Graph/AI core logic
│   └── mindvault-storage/   # Local vault index (.oryntia/), search, settings & workspace state
└── packages/
    ├── desktop/             # Dioxus Desktop application (orynthia)
    ├── ui/                  # Shared Tailwind & shadcn-style UI components and SVG icons
    ├── web/                 # Web platform target
    └── mobile/              # Mobile platform target
```

- **Language & UI**: Rust + Dioxus 0.7 + Tailwind CSS
- **Markdown & Graph**: `pulldown-cmark`, `petgraph`
- **PDF Editing**: `lopdf`
- **Async & Filesystem**: `tokio`, `walkdir`, `serde`

---

## Documentation

See the full **[User Guide](docs/user-guide.md)** for step-by-step instructions on writing Markdown, mathematical functions (`$...$` / `$$...$$`), Mermaid diagrams, WikiLinks, Canvas embeds, Database Builder (SQL / PostgreSQL / Mongoose), PDF annotations, and the AI Assistant.

---

## License

Licensed under the **MIT License**.
