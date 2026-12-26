# Markdown Editor Engine
## AI Development & Implementation Specification

**Module:** Markdown Editor  
**Framework:** Rust + Dioxus 0.7.x  
**Editor Engine:** CodeMirror 6  
**Markdown Parser:** pulldown-cmark  
**Integration:** Dioxus Desktop WebView

---

# 1. Objective

Develop a powerful, modern Markdown editor inspired by the editing experience of Obsidian.

The editor must provide a seamless writing experience with real-time Markdown formatting, syntax highlighting, document rendering, and editing controls.

The editor should not behave like a basic textarea.

It must support multiple editing modes, intelligent Markdown formatting, keyboard shortcuts, cursor-aware editing, and a polished writing experience.

The editor should be developed as an independent, reusable module.

Do not implement the following as part of this module:

- Vault management.
- File explorer.
- Folder management.
- Note graph.
- Global search.
- Backlink database.
- Application settings.
- Application-level navigation.

The editor receives Markdown content and returns updated Markdown content. File persistence is handled by the parent application.

# 2. Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Editor integration and commands |
| Dioxus 0.7.x | Editor component and UI |
| CodeMirror 6 | Main text editing engine |
| JavaScript | CodeMirror initialization and interaction |
| pulldown-cmark | Markdown parsing |
| HTML/CSS | Rendered Markdown presentation |
| serde | Editor configuration and communication |

## 2.1 CodeMirror 6

CodeMirror 6 is the primary editing engine.

Do not implement cursor management, text selection, undo/redo, or text editing manually.

Use its existing extensions wherever possible.

Required extensions:

- `@codemirror/state`
- `@codemirror/view`
- `@codemirror/commands`
- `@codemirror/language`
- `@codemirror/lang-markdown`
- `@codemirror/autocomplete`
- `@codemirror/search`

Use a proper JavaScript bundling process to package the editor assets locally.

Do not load editor dependencies from a CDN.

# 3. Editing Modes

The editor must support three modes.

## 3.1 Source Mode

Display the original Markdown syntax.

Example:

```markdown
# Hello World

This is **important**.

- First item
- Second item

> Important information
```

Requirements:

- Display Markdown syntax.
- Highlight Markdown tokens.
- Preserve indentation.
- Support normal text editing.
- Support keyboard shortcuts.
- Support line wrapping.
- Support undo and redo.

The editor must never automatically remove Markdown syntax in this mode.

## 3.2 Live Preview Mode

This is the primary editing mode.

Render Markdown formatting directly inside the editing surface while preserving the ability to edit the underlying Markdown.

Example source:

```markdown
# My Notes

This is **important** text.

I am learning `Rust`.
```

Expected visual appearance:

- `# My Notes` appears as a formatted heading.
- `**important**` appears as bold text.
- `` `Rust` `` appears as inline code.

Requirements:

- Formatting should update while typing.
- Markdown syntax should be visually hidden or de-emphasized when appropriate.
- Clicking formatted content must allow editing.
- Cursor positioning must remain accurate.
- Text selection must work naturally.
- Formatting must not destroy the original Markdown.
- The editor must not replace the document with generated HTML.

Use CodeMirror decorations, syntax trees, and appropriate editor extensions to implement inline formatting.

Do not implement Live Preview by continuously replacing the editing surface with HTML.

The original Markdown document must remain the authoritative editor state.

## 3.3 Reading Mode

Display fully rendered Markdown without editing controls.

Requirements:

- Render headings.
- Render paragraphs.
- Render lists.
- Render tables.
- Render blockquotes.
- Render images.
- Render links.
- Render code blocks.
- Render horizontal rules.
- Render task lists.

Reading Mode must be read-only.

Use pulldown-cmark to generate the rendered document.

Sanitize or safely constrain generated HTML before displaying it.

# 4. Markdown Support

Implement standard Markdown functionality.

## 4.1 Text Formatting

Support:

```markdown
**Bold**

*Italic*

~~Strikethrough~~

`Inline Code`

# Heading 1

## Heading 2

### Heading 3

> Blockquote
```

Also support:

- Heading levels 1–6.
- Nested formatting.
- Horizontal rules.
- Paragraphs.
- Line breaks.
- Escaped Markdown characters.

## 4.2 Lists

Support unordered lists:

```markdown
- Item one
- Item two
  - Nested item
```

Support ordered lists:

```markdown
1. First
2. Second
3. Third
```

Support task lists:

```markdown
- [ ] Pending task
- [x] Completed task
```

Requirements:

- Automatic list continuation.
- Automatic indentation.
- Nested lists.
- Task checkbox rendering.
- Keyboard-based list creation.

## 4.3 Links

Support standard Markdown links:

```markdown
[OpenAI](https://openai.com)
```

Support internal wiki-style links as a custom Markdown extension:

```markdown
[[Rust]]
[[JavaScript]]
[[Programming Languages|Programming]]
```

For this editor module, wiki links must be represented and styled correctly.

Actual note resolution will be provided by the parent application.

## 4.4 Images

Support:

```markdown
![Image description](Attachments/image.png)
```

Requirements:

- Render local images in Reading Mode.
- Display image previews where supported in Live Preview.
- Preserve the original Markdown image syntax.
- Support image alt text.
- Support image resizing metadata only if a documented syntax is established.

## 4.5 Tables

Support Markdown tables:

```markdown
| Name | Language |
|---|---|
| Rust | Systems |
| JavaScript | Web |
```

Requirements:

- Syntax highlighting in Source Mode.
- Proper rendering in Reading Mode.
- Natural editing of table cells.
- Preserve Markdown table syntax.

A dedicated table editing interface can be added later.

## 4.6 Code Blocks

Support fenced code blocks:

````markdown
```rust
fn main() {
    println!("Hello World");
}
```
````

Requirements:

- Syntax highlighting.
- Language identification.
- Multiple programming languages.
- Code block rendering.
- Preserve original code.
- Horizontal scrolling or appropriate wrapping.
- Copy code functionality in Reading Mode.

Prioritize:

- Rust.
- JavaScript.
- TypeScript.
- Python.
- HTML.
- CSS.
- JSON.
- SQL.
- Bash.
- Markdown.

Use CodeMirror language extensions where available.

# 5. Editor Toolbar

Create a formatting toolbar.

Required actions:

| Action | Function |
|---|---|
| Heading | Insert or change heading |
| Bold | Toggle bold formatting |
| Italic | Toggle italic formatting |
| Strikethrough | Toggle strikethrough |
| Inline Code | Toggle inline code |
| Link | Insert Markdown link |
| Image | Insert image Markdown |
| Quote | Insert blockquote |
| Unordered List | Create bullet list |
| Ordered List | Create numbered list |
| Task List | Create checkbox |
| Code Block | Insert fenced code block |
| Table | Insert Markdown table |
| Horizontal Rule | Insert divider |

Toolbar actions must operate on the current editor selection.

Do not simply append Markdown syntax to the end of the document.

For example, when the user selects:

```text
Hello World
```

and presses Bold, the result should become:

```markdown
**Hello World**
```

When no text is selected, the editor should insert formatting markers and position the cursor appropriately.

# 6. Keyboard Shortcuts

Implement standard editing shortcuts.

| Shortcut | Action |
|---|---|
| Ctrl + B | Bold |
| Ctrl + I | Italic |
| Ctrl + K | Insert link |
| Ctrl + Shift + X | Strikethrough |
| Ctrl + Z | Undo |
| Ctrl + Y | Redo |
| Ctrl + A | Select all |
| Ctrl + F | Find |
| Ctrl + H | Replace |
| Tab | Indent or list continuation |
| Shift + Tab | Outdent |
| Ctrl + Enter | Contextual line/document action |

Use platform-aware shortcuts where necessary.

Do not override common operating system shortcuts unnecessarily.

# 7. Editor Interface

Create a clean, minimal writing interface.

The editor should have the following structure:

```text
+----------------------------------------------------+
| Editor Toolbar                                     |
|----------------------------------------------------|
|                                                    |
|                                                    |
|                  EDITOR AREA                       |
|                                                    |
|                                                    |
|                                                    |
|                                                    |
|----------------------------------------------------|
| Word Count | Character Count | Line | Column | Mode|
+----------------------------------------------------+
```

## 7.1 Editor Area

Requirements:

- Comfortable writing width.
- Configurable font size.
- Configurable line height.
- Appropriate paragraph spacing.
- Smooth scrolling.
- Line wrapping.
- Consistent cursor appearance.
- Text selection.
- Focus management.

## 7.2 Status Bar

Display:

- Word count.
- Character count.
- Line count.
- Current cursor line.
- Current cursor column.
- Current editing mode.
- Markdown language indicator.

Counts must update efficiently without unnecessary full-document processing on every UI render.

## 7.3 Themes

Support at least:

- Light theme.
- Dark theme.

Theme requirements:

- Editor background.
- Text color.
- Cursor color.
- Selection color.
- Heading styles.
- Bold and italic styles.
- Inline code styles.
- Code block styles.
- Link colors.
- Blockquote styling.
- Syntax highlighting colors.

Keep editor theme definitions separate from the parent application's theme system.

# 8. Editor Architecture

Use a modular structure.

```text
src/
└── editor/
    ├── mod.rs
    ├── component.rs
    ├── state.rs
    ├── config.rs
    ├── events.rs
    ├── commands.rs
    ├── markdown.rs
    ├── renderer.rs
    ├── bridge.rs
    └── extensions.rs

assets/
└── editor/
    ├── editor.js
    ├── editor.css
    ├── themes/
    │   ├── light.css
    │   └── dark.css
    └── vendor/
        └── bundled editor dependencies
```

JavaScript source may be maintained separately and bundled into local application assets.

## 8.1 Component Responsibilities

### component.rs

Provides the reusable Dioxus editor component.

Responsibilities:

- Render the editor container.
- Initialize the editor.
- Receive initial Markdown content.
- Receive configuration.
- Display editor state.
- Handle component lifecycle.

### state.rs

Maintain Rust-side editor state.

Suggested structure:

```rust
pub struct EditorState {
    pub content: String,
    pub mode: EditorMode,
    pub word_count: usize,
    pub character_count: usize,
    pub cursor_line: usize,
    pub cursor_column: usize,
    pub is_dirty: bool,
}
```

### config.rs

Maintain editor configuration.

```rust
pub struct EditorConfig {
    pub font_size: u16,
    pub line_height: f32,
    pub line_wrapping: bool,
    pub show_line_numbers: bool,
    pub spellcheck: bool,
}
```

### events.rs

Define communication events between JavaScript and Rust.

Examples:

- ContentChanged.
- CursorMoved.
- SelectionChanged.
- ModeChanged.
- EditorFocused.
- EditorBlurred.
- EditorReady.

### commands.rs

Provide editing commands.

Examples:

- ToggleBold.
- ToggleItalic.
- InsertLink.
- InsertImage.
- InsertCodeBlock.
- InsertHeading.
- ToggleList.
- Undo.
- Redo.

### markdown.rs

Handle Markdown-related processing.

Responsibilities:

- Markdown parsing.
- Markdown validation where applicable.
- Markdown-to-HTML conversion.
- Custom Markdown syntax support.
- HTML sanitization integration.

### bridge.rs

Handle communication between CodeMirror JavaScript and Rust.

Define clear message structures.

Avoid uncontrolled two-way synchronization that can cause editor content to reset or lose cursor position.

# 9. JavaScript and Rust Integration

CodeMirror runs inside the Dioxus desktop WebView.

The JavaScript editor instance must be initialized once per editor instance.

The integration must provide these operations:

```text
initializeEditor()
setContent()
getContent()
setMode()
setTheme()
executeCommand()
setReadOnly()
destroyEditor()
```

These are conceptual API operations; implement them using the actual supported Dioxus desktop communication mechanisms.

Important rules:

1. Never recreate the editor on every Dioxus render.
2. Never reset the document on every Rust state update.
3. Preserve cursor position during configuration changes.
4. Avoid sending the entire document to Rust after every individual keystroke.
5. Debounce content synchronization where appropriate.
6. Ensure pending changes are delivered before editor destruction.
7. Prevent infinite synchronization loops.
8. Handle editor initialization and teardown correctly.

Use incremental transactions for editor-side changes wherever possible.

The Rust application must receive content changes in a predictable manner.

# 10. Markdown Rendering Pipeline

Use separate editing and reading pipelines.

```text
              MARKDOWN SOURCE
                     |
          +----------+----------+
          |                     |
      EDITING MODE          READING MODE
          |                     |
       CodeMirror           Rust Parser
          |                     |
    Syntax Tree             pulldown-cmark
          |                     |
     Decorations            HTML Output
          |                     |
     Live Preview           HTML Sanitizer
          |                     |
     Editor View             Rendered View
```

Important:

- Do not use generated HTML as the editing document.
- Do not lose Markdown formatting during mode switching.
- Switching modes must preserve the source content.
- Markdown rendering must handle malformed or incomplete input safely.
- Raw HTML must be sanitized or explicitly controlled.
- Avoid expensive full-document rendering during every keystroke.

# 11. Editor Performance

Performance is important, especially for large Markdown documents.

Requirements:

- Avoid unnecessary Dioxus rerenders.
- Keep CodeMirror state inside its own editor instance.
- Use incremental document updates.
- Debounce Rust synchronization.
- Avoid reparsing the entire document on every keystroke.
- Use background processing for expensive operations.
- Avoid blocking the UI thread.
- Clean up JavaScript editor instances when components are destroyed.

Test documents of different sizes:

| Document Size | Expected Behavior |
|---|---|
| 1 KB | Instant editing |
| 100 KB | Smooth editing |
| 500 KB | Responsive editing |
| 1 MB | Usable editing without major freezes |
| 5 MB | Performance-tested; optimize if necessary |

These are performance targets, not assumed guarantees.

# 12. Error Handling

Handle:

- Failed editor initialization.
- Missing JavaScript dependencies.
- Invalid editor configuration.
- Unsupported Markdown syntax.
- Rendering errors.
- Malformed content.
- Communication failures.
- Component destruction during pending updates.

Never silently discard document content.

Provide meaningful error messages and maintain recoverable editor state.

# 13. Testing Requirements

Implement tests for:

## Markdown

- Heading parsing.
- Text formatting.
- Nested lists.
- Task lists.
- Links.
- Images.
- Tables.
- Code blocks.
- Blockquotes.
- Special characters.
- Unicode text.

## Editor Commands

- Bold selection.
- Italic selection.
- Link insertion.
- Code block insertion.
- List creation.
- Undo and redo.
- Cursor preservation.

## Mode Switching

Test:

```text
Source → Live Preview
Live Preview → Reading
Reading → Source
```

The Markdown content must remain unchanged unless the user edits it.

## Integration

Test:

- Editor initialization.
- Content synchronization.
- Configuration updates.
- Theme changes.
- Component destruction.
- Reinitialization.
- Large document handling.

---

# 14. Development Phases

Build incrementally. Do not implement every feature simultaneously.

## Phase 1: Basic Editor Engine

Implement:

- CodeMirror 6 integration.
- Dioxus editor component.
- Markdown source editing.
- Basic syntax highlighting.
- Text selection.
- Cursor management.
- Undo and redo.
- Content retrieval and updates.

**Completion criteria:** A user can edit Markdown content and retrieve the updated source from Rust.

## Phase 2: Markdown Reading Renderer

Implement:

- pulldown-cmark integration.
- HTML rendering.
- Sanitization.
- Headings.
- Lists.
- Tables.
- Images.
- Links.
- Code blocks.
- Blockquotes.

**Completion criteria:** Markdown documents render correctly in a read-only view.

## Phase 3: Live Preview

Implement:

- Markdown syntax tree support.
- Inline formatting decorations.
- Cursor-aware formatting.
- Hidden or de-emphasized Markdown delimiters.
- Editable formatted content.
- Seamless mode switching.

**Completion criteria:** Users can edit formatted Markdown without losing the original source.

## Phase 4: Formatting Tools

Implement:

- Formatting toolbar.
- Markdown commands.
- Keyboard shortcuts.
- List automation.
- Link insertion.
- Table insertion.
- Code block insertion.

**Completion criteria:** Toolbar actions correctly modify selected content and preserve cursor position.

## Phase 5: Advanced Editing

Implement:

- Find and replace.
- Multiple selections.
- Custom themes.
- Editor configuration.
- Spellcheck support.
- Improved large-document performance.

**Completion criteria:** The editor provides a polished daily writing experience.

---

# 15. Development Rules for AI

Follow these rules throughout development.

1. Develop the editor independently of the rest of the application.
2. Do not implement unrelated application features.
3. Use Rust for application-side logic.
4. Use CodeMirror 6 for text editing.
5. Use Dioxus for the editor interface.
6. Keep JavaScript limited to CodeMirror integration and necessary WebView interactions.
7. Avoid unnecessary dependencies.
8. Prefer existing CodeMirror extensions over custom implementations.
9. Never use a textarea as the final editor.
10. Never use generated HTML as the primary editable document.
11. Preserve Markdown source exactly when no editing operation occurs.
12. Keep the editor responsive.
13. Write tests for every major feature.
14. Document non-obvious architecture decisions.
15. Do not move to the next phase until the current phase works.
16. Do not leave placeholder functionality in a phase marked complete.
17. Verify that all dependencies and APIs are compatible with the selected versions.
18. Do not introduce Tauri or Electron.
19. Do not load external JavaScript dependencies at runtime.
20. Report completed functionality, known limitations, and tests after each phase.

# 16. Definition of Done

The editor module is considered complete when:

- [ ] Markdown Source Mode works.
- [ ] Live Preview works.
- [ ] Reading Mode works.
- [ ] Markdown formatting works.
- [ ] Lists and task lists work.
- [ ] Tables render correctly.
- [ ] Images render correctly.
- [ ] Code blocks support syntax highlighting.
- [ ] Formatting toolbar works.
- [ ] Keyboard shortcuts work.
- [ ] Undo and redo work.
- [ ] Cursor position is preserved.
- [ ] Theme switching works.
- [ ] Content synchronizes between JavaScript and Rust.
- [ ] Large documents have been tested.
- [ ] No external CDN dependency is required.
- [ ] Tests pass.
- [ ] The editor can be embedded into the parent Dioxus application.

---

# 17. Initial Instruction to the AI Agent

Start by inspecting the existing Rust and Dioxus project structure.

Do not modify unrelated modules.

First, investigate the compatibility of CodeMirror 6 with the existing Dioxus Desktop WebView integration.

Then implement Phase 1 only.

Before writing code:

1. Explain the proposed editor integration architecture.
2. Identify the required dependencies.
3. Explain the JavaScript-to-Rust communication mechanism.
4. Identify any Dioxus Desktop limitations.
5. Present the proposed editor component API.

After the architecture is approved, implement the first phase.

Do not skip phases, generate the entire application at once, or claim functionality that has not been tested.

**Final objective:** Build a high-quality, reusable Markdown editor engine that provides an Obsidian-like writing experience while maintaining a clean Rust + Dioxus architecture.