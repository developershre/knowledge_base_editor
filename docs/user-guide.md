# Orynthia User Guide

Welcome to **Orynthia** — a local-first knowledge base, Markdown workspace, infinite vector canvas, visual database ERD studio, PDF annotator, and AI assistant.

All your notes (`.md`), canvases (`.canvas`), database schemas (`.dbschema` / `.erd`), and exported scripts (`.sql` / `.js`) live as plain files in your local vault folder.

---

## 1. Vaults & Workspace Navigation

### Opening or Creating a Vault
- **Open Vault / Switch Vault**: Click **Open Vault** on the **New Tab** launcher or in the top-left app menu.
- A vault is any local folder on your computer. Orynthia stores workspace metadata and search indexes inside `.mindvault/` while keeping your `.md` and `.canvas` files untouched and portable.

### Workspace Layout
- **Top Titlebar**:
  - **Tabs**: Open notes, canvases, **AI Assistant**, **Database Builder**, or **New Tab** (`Ctrl+T`).
  - **Quick Launchers (Right)**: Knowledge Graph, **Database Builder (`Ctrl+Shift+D`)**, **AI Assistant (`Ctrl+Shift+A`)**, and Right Sidebar toggle.
- **Left Sidebar** *(closed by default)*: File Explorer, Vault Search (`Ctrl+Shift+F`), Tags, and Bookmarks. Toggle from the top-left sidebar icon or `Ctrl+\`.
- **Right Sidebar** *(closed by default)*: Backlinks, Outgoing Links, Document Properties, and compact AI Assistant. Toggle from the top-right sidebar icon or `Ctrl+Shift+\`.
- **New Tab Launcher**: Press `Ctrl+T` to open a New Tab with quick cards for **New Note**, **New Canvas**, **New Database**, **AI Assistant**, and **Recent Notes**.

---

## 2. Writing Markdown Notes

### Editor Modes
Switch modes anytime from the top-right of the editor header (or press `Ctrl+E` to toggle):
1. **Live Preview (`Hybrid`)**: Renders headings, math, callouts, diagrams, and embeds inline while letting you click any block to edit.
2. **Split View**: Side-by-side raw Markdown source and live rendered preview.
3. **Source Mode**: Full-page Markdown code editor.

### Common Markdown Syntax
- **Headings**: `# H1` through `###### H6`
- **Emphasis**: `**bold**`, `*italic*`, `~~strikethrough~~`, `==highlight==`, `` `inline code` ``
- **Task Checklists**:
  ```markdown
  - [ ] Unchecked task
  - [x] Completed task
  ```
- **Callouts**:
  ```markdown
  > [!NOTE] Title
  > Helpful context or explanation.
  ```
  Supported types: `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`.
- **Inline HTML**: Supports `<kbd>Ctrl</kbd> + <kbd>S</kbd>`, `<abbr title="HyperText Markup Language">HTML</abbr>`, `<sub>`, `<sup>`, etc.
- **YAML Frontmatter** (at the very top of a note):
  ```yaml
  ---
  title: Systems Architecture
  tags:
    - architecture
    - database
  aliases:
    - SysArch
  ---
  ```

---

## 3. Writing Mathematical Functions & Equations

Orynthia supports LaTeX/KaTeX-style mathematical notation in both **Live Preview** and **Split View**.

### Inline Math
Wrap expressions in single dollar signs (`$...$`) with no spaces immediately inside the `$` delimiters:

```markdown
The Pythagorean theorem states that $a^2 + b^2 = c^2$, and Euler's identity is $e^{i\pi} + 1 = 0$.
```

### Display (Block) Math
Wrap multi-line or standalone equations in double dollar signs (`$$ ... $$`) on their own lines:

```markdown
$$
f(x) = \int_{-\infty}^{\infty} \hat{f}(\xi)\,e^{2\pi i \xi x}\,d\xi
$$
```

You can also use a fenced `math` or `latex` code block:

````markdown
```math
\nabla \times \mathbf{E} = -\frac{\partial \mathbf{B}}{\partial t}
```
````

### Common Math Patterns
| Concept | Syntax |
|---|---|
| Fraction | `\frac{a + b}{c}` |
| Square / Nth Root | `\sqrt{x}`, `\sqrt[n]{x}` |
| Power & Subscript | `x^2`, `x_{i,j}`, `e^{-x^2}` |
| Summation & Product | `\sum_{i=1}^{n} i^2`, `\prod_{k=1}^{n} k` |
| Integral & Limit | `\int_{0}^{\infty} e^{-x}\,dx`, `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| Greek Letters | `\alpha, \beta, \gamma, \theta, \lambda, \pi, \Sigma, \Omega` |
| Matrix | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| Piecewise Function | `f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}` |

---

## 4. Diagrams & Code Blocks

### Mermaid Diagrams
Create flowcharts, sequence diagrams, ERDs, state machines, pie charts, and git graphs using a `mermaid` code fence:

````markdown
```mermaid
flowchart TD
    A([Start]) --> B{Valid?}
    B -->|Yes| C[Save to Vault]
    B -->|No| D[Show Diagnostic]
```
````

### Syntax-Fenced Code Blocks
Use triple backticks with a language identifier (`rust`, `sql`, `js`, `ts`, `python`, `json`, `bash`, etc.):

````markdown
```sql
SELECT id, email FROM users WHERE is_active = true;
```
````

---

## 5. Interconnecting Notes, Canvas & Database Builder

Everything in Orynthia can link to and embed everything else:

### WikiLinks & Backlinks (Notes ↔ Notes)
- Link to another note: `[[Project Plan]]`
- Link to a specific heading: `[[Project Plan#Milestones]]`
- Link with custom display text: `[[Project Plan|Q4 Roadmap]]`
- Embed another note inline: `![[Project Plan]]`
- View incoming **Backlinks** and **Outgoing Links** in the Right Sidebar, or open the **Knowledge Graph**.

### Linking Canvas Frames in Notes
- Link or embed a `.canvas` file or a specific `#Frame` / `#Section` inside any note:
  ```markdown
  ![[Architecture#Backend]]
  [[Architecture#Backend|500]]
  ```
- Resizable live SVG previews appear right inside your note with an **Open in Canvas** button.

### Linking Database Schemas in Notes
- **Embed a live ERD schema in a note**:
  - `![[MyDb.dbschema]]` or `![[MyDb.dbschema#users]]` — embeds a saved `.dbschema` vault file (or a specific `#table`) inside your note.
  - `![[Schema]]` or `![[Schema#users]]` — embeds tables from the active standalone Database Builder session.
- **Link to ERD Studio**: `[[MyDb.dbschema]]` opens that database page in ERD Studio; `[[Schema]]` opens the Database Builder tab.
- **Quick Buttons**:
  - In the **Note Editor header**, click **Schema** to embed `![[Schema]]`, or **Canvas** to send the active note to a Canvas.
  - In the **Database Builder toolbar**, click **Link Note** to embed `![[Schema]]` (or the selected table), **Insert Code** to paste the raw SQL/Mongoose code block, or **To Canvas** to add the schema to a Canvas.

### Adding Notes & DB Schemas to Canvas
In any `.canvas` document:
- Click **`+ Note`** in the Canvas toolbar to pick any Markdown note from your vault and place it as a **Linked Note Card** on the canvas.
- Click **`+ DB Schema`** in the Canvas toolbar to place your active **Database Builder** schema as a **Linked ERD Card** on the canvas.
- **Double-click** any Linked Note Card or Linked ERD Card on the canvas to jump straight to that note or to ERD Studio.

---

## 6. Database Builder (ERD Studio)

Database Builder works both as a **vault document page (`.dbschema` / `.erd`)** and as a **standalone tab**.

### Creating & Opening Database Pages
- **Create a `.dbschema` page**: Click **New Database** in the **New Tab** launcher, **App Menu → New Database Schema**, **Right-click Context Menu → New Database Schema**, or click an unresolved `[[MyDb.dbschema]]` WikiLink.
- **Open as a tab**: Click any `.dbschema` or `.erd` file in the File Explorer, or press **`Ctrl+Shift+D`** / click the **Titlebar Code icon** / use **Command Palette (`Ctrl+P`)** to open the standalone tab.

### Bidirectional Code ↔ Diagram Workflow
1. **Write Code → Live ERD**:
   - The left code sheet is **closed by default** for a clean canvas view; click **Show Code** in the toolbar to open it.
   - Switch dialects between **SQL**, **PostgreSQL**, and **MongoDB (Mongoose)** in the top toolbar.
   - Write or edit schema code in the left editor; the ERD canvas on the right updates live while preserving card positions and colors.
   - **SQL / PostgreSQL**: Supports `CREATE TABLE`, `PRIMARY KEY`, `NOT NULL`, `UNIQUE`, `DEFAULT`, inline/table `FOREIGN KEY ... REFERENCES`, `ALTER TABLE`, and `CREATE [UNIQUE] INDEX`.
   - **MongoDB (Mongoose)**: Follows [Mongoose Schema](https://mongoosejs.com/docs/guide.html) conventions (`new Schema({ ... }, { timestamps: true })`, `Schema.Types.ObjectId`, `ref: '...'`, `required`, `unique`, `index`, `default`, and `mongoose.model(...)`).
2. **Edit Diagram → Live Code**:
   - Click **`+ New Table`** / **`+ New Model`** on the canvas to create a new entity and generate its code automatically.
   - Click any card on the canvas to edit it inline: rename the table/model, pick a header color, add/remove columns, edit column names and types, toggle `PK`, or set `FK` / `ref` targets—the code editor updates immediately.

### Templates, Layout & Saving
- Use the **Templates…** dropdown (`Blog Platform`, `E-Commerce Core`, `Auth & RBAC`, `Blank Schema`) to start quickly.
- Click **Auto Layout** to arrange tables by dependency depth, **Copy** to copy the generated code, or **Save** (`Ctrl+S`) to save your `.dbschema` page (or export `.sql` / `.js` from the standalone tab) directly into your vault.

---

## 7. PDF Viewer & Editor

- Open any `.pdf` file in your vault to view it inside a workspace tab.
- Add text annotations, highlights, and **drawn or typed signatures**, then save directly back to the PDF.

---

## 8. AI Assistant

1. Open **Settings (`Ctrl+,`) → AI Assistant** and add an API key for **Gemini**, **OpenAI**, or **OpenRouter**.
2. Use the AI Assistant in the **Right Sidebar** or open it as a full **AI Assistant tab** (`Ctrl+Shift+A`).
3. Choose your grounding scope in the header:
   - **Entire Vault** (`Vault`)
   - **Current Note** (`Note`)
   - **Current Folder** (`Folder`)
4. Use quick prompts, interrupt an in-flight response, or clear chat history anytime.

---

## 9. Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + N` | New Note |
| `Ctrl + Shift + N` | New Folder |
| `Ctrl + T` | New Tab |
| `Ctrl + W` | Close Current Tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Next / Previous Tab |
| `Ctrl + E` | Toggle Live Preview / Source Mode |
| `Ctrl + S` | Save Active File |
| `Ctrl + F` | Find in Note |
| `Ctrl + H` | Find & Replace in Note |
| `Ctrl + O` | Quick Switcher / Search Vault |
| `Ctrl + Shift + F` | Global Vault Search |
| `Ctrl + P` | Command Palette |
| `Ctrl + Shift + D` | Open Database Builder (ERD Studio) |
| `Ctrl + Shift + A` | Open AI Assistant |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
| `Ctrl + ,` | Open Settings |
