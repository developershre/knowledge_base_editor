
---
title: Markdown Complete Test Document
author: Developer
date: 2026-12-26
tags:
  - markdown
  - testing
  - editor
  - rendering
description: A comprehensive Markdown rendering and editing test.
---

# Markdown Complete Test Document

> A comprehensive document to test Markdown parsing, editing, preview, formatting, and exporting.
>
> **Purpose:** Test every major Markdown feature supported by your application.

---

# 1. Headings

# Heading 1
## Heading 2
### Heading 3
#### Heading 4
##### Heading 5
###### Heading 6

Normal paragraph after headings.

---

# 2. Text Formatting

This is a normal paragraph.

**This is bold text.**

__This is also bold text.__

*This is italic text.*

_This is also italic text._

***This is bold and italic text.***

___This is also bold and italic text.___

~~This text is deleted.~~

This is `inline code`.

This is <u>underlined text</u> using HTML.

This is <mark>highlighted text</mark>.

This is <small>small text</small>.

This is <sub>subscript</sub> and this is <sup>superscript</sup>.

This is a paragraph with **bold**, *italic*, ~~deleted~~, and `code` together.

---

# 3. Paragraphs and Line Breaks

This is the first paragraph.

This is the second paragraph.

This is the third paragraph.

This line ends with two spaces.  
This line should appear below the previous line.

This is another paragraph.

---

# 4. Blockquotes

> This is a simple blockquote.

> This is a multiline blockquote.
>
> It contains multiple paragraphs.

> Nested blockquote:
>
> > This is a nested blockquote.
> >
> > > This is a third-level blockquote.

> Blockquote with formatting:
>
> **Important:** Read the documentation.
>
> - First point
> - Second point

---

# 5. Lists

## Unordered List

- Apple
- Banana
- Orange
- Mango

## Different Unordered List Markers

* First item
* Second item
* Third item

+ First item
+ Second item
+ Third item

## Ordered List

1. Introduction
2. Installation
3. Configuration
4. Development
5. Deployment

## Nested Lists

1. Frontend
   - React
   - Vue
   - Angular
2. Backend
   - Node.js
   - Rust
   - Python
3. Database
   - SQLite
   - PostgreSQL
   - MongoDB

## Task Lists

- [x] Create project
- [x] Setup dependencies
- [ ] Implement editor
- [ ] Implement preview
- [ ] Add export functionality

## Nested Task Lists

- [x] Frontend
  - [x] Sidebar
  - [x] Toolbar
  - [ ] Editor
- [ ] Backend
  - [ ] Database
  - [ ] File management

---

# 6. Links

## Standard Links

[Google](https://www.google.com)

[GitHub](https://github.com "GitHub Website")

<https://www.example.com>

<developer@example.com>

## Reference Links

[OpenAI][openai]

[GitHub][github]

[OpenAI][openai]

[openai]: https://openai.com "OpenAI"
[github]: https://github.com "GitHub"

## Relative Links

[Open another file](./another-file.md)

[Open images folder](./images/)

## Anchor Links

[Go to Code Examples](#8-code-blocks)

---

# 7. Images

## Standard Image

![Sample Image](https://placehold.co/800x400/png)

## Image with Title

![Placeholder Image](https://placehold.co/400x200 "Sample Image")

## Linked Image

[![GitHub](https://placehold.co/200x100/png)](https://github.com)

## Reference Image

![Demo Image][demo-image]

[demo-image]: https://placehold.co/300x150/png "Reference Image"

---

# 8. Code Blocks

## Inline Code

Use `println!("Hello World")` to print text in Rust.

## Plain Code

```
This is a plain code block.
No language specified.
```

## JavaScript

```javascript
function greet(name) {
    return `Hello, ${name}!`;
}

console.log(greet("Developer"));
```

## TypeScript

```typescript
interface User {
    id: number;
    name: string;
    email: string;
}

const user: User = {
    id: 1,
    name: "John",
    email: "john@example.com"
};
```

## Rust

```rust
fn main() {
    let message = "Hello, Markdown!";
    println!("{}", message);
}
```

## Python

```python
def fibonacci(n):
    if n <= 1:
        return n

    return fibonacci(n - 1) + fibonacci(n - 2)

for i in range(10):
    print(fibonacci(i))
```

## SQL

```sql
SELECT
    employee_id,
    employee_name,
    department
FROM employees
WHERE status = 'ACTIVE'
ORDER BY employee_name ASC;
```

## JSON

```json
{
    "application": "Markdown Editor",
    "version": "1.0.0",
    "features": [
        "Live Preview",
        "Syntax Highlighting",
        "Export"
    ],
    "enabled": true
}
```

## HTML

```html
<!DOCTYPE html>
<html>
<head>
    <title>Markdown Test</title>
</head>
<body>
    <h1>Hello World</h1>
</body>
</html>
```

## CSS

```css
.container {
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 20px;
}
```

## Bash

```bash
#!/bin/bash

echo "Starting application..."
cargo build --release
echo "Build completed!"
```

## Diff

```diff
- const version = "0.9.0";
+ const version = "1.0.0";
```

---

# 9. Tables

## Basic Table

| Name | Age | Country |
|---|---|---|
| John | 25 | USA |
| Alice | 30 | UK |
| Rahul | 22 | India |

## Alignment

| Left Aligned | Center Aligned | Right Aligned |
|:---|:---:|---:|
| Left | Center | Right |
| Text | Text | Text |
| 100 | 200 | 300 |

## Table with Formatting

| Feature | Description | Status |
|---|---|---|
| **Editor** | Markdown editing | Complete |
| *Preview* | Live rendering | In Progress |
| `Export` | PDF generation | Pending |

## Larger Table

| ID | Product | Category | Price | Quantity | Available |
|---|---|---|---:|---:|---|
| 001 | Laptop | Electronics | 55000 | 5 | Yes |
| 002 | Keyboard | Accessories | 1200 | 20 | Yes |
| 003 | Mouse | Accessories | 500 | 50 | No |
| 004 | Monitor | Electronics | 15000 | 10 | Yes |

---

# 10. Horizontal Rules

First section.

---

Second section.

***

Third section.

___

Fourth section.

---

# 11. Escaping Special Characters

\*Not italic text\*

\**Not bold text\**

\# Not a heading

\[Not a link](https://example.com)

\`Not inline code\`

Characters: \* \_ \# \+ \- \. \! \| \{ \}

---

# 12. Mathematical Expressions

## Inline Mathematics

Einstein's equation: $E = mc^2$

Pythagorean theorem: $a^2 + b^2 = c^2$

Quadratic formula: $x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$

## Block Mathematics

### Quadratic Formula

$$
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$

### Summation

$$
\sum_{i=1}^{n} i = \frac{n(n+1)}{2}
$$

### Integral

$$
\int_{0}^{1} x^2 \, dx = \frac{1}{3}
$$

### Matrix

$$
A =
\begin{bmatrix}
1 & 2 & 3 \\
4 & 5 & 6 \\
7 & 8 & 9
\end{bmatrix}
$$

### Greek Letters

$$
\alpha + \beta + \gamma = \theta
$$

### Limits

$$
\lim_{x \to 0} \frac{\sin x}{x} = 1
$$

### Derivatives

$$
\frac{d}{dx}(x^2) = 2x
$$

---

# 13. Mermaid Diagrams

## Flowchart

```mermaid
flowchart TD
    A([Start]) --> B[Initialize Application]
    B --> C{Database Available?}
    C -->|Yes| D[Load Dashboard]
    C -->|No| E[Show Error]
    E --> B
    D --> F([End])
```

## Sequence Diagram

```mermaid
sequenceDiagram
    actor User
    participant UI as Frontend
    participant API as Backend
    participant DB as Database

    User->>UI: Login
    UI->>API: Send Credentials
    API->>DB: Validate User
    DB-->>API: User Found
    API-->>UI: Return JWT
    UI-->>User: Login Successful
```

## Class Diagram

```mermaid
classDiagram
    class User {
        +int id
        +String name
        +login()
        +logout()
    }

    class Project {
        +int id
        +String title
        +create()
    }

    class Task {
        +int id
        +String title
        +complete()
    }

    User "1" --> "*" Project
    Project "1" --> "*" Task
```

## Entity Relationship Diagram

```mermaid
erDiagram
    USER ||--o{ PROJECT : creates
    PROJECT ||--o{ TASK : contains

    USER {
        int id PK
        string name
        string email
    }

    PROJECT {
        int id PK
        string title
        int user_id FK
    }

    TASK {
        int id PK
        string title
        string status
    }
```

## State Diagram

```mermaid
stateDiagram-v2
    [*] --> Draft
    Draft --> Pending : Submit
    Pending --> Approved : Approve
    Pending --> Rejected : Reject
    Rejected --> Draft : Edit
    Approved --> Completed
    Completed --> [*]
```

## Gantt Chart

```mermaid
gantt
    title Development Timeline
    dateFormat YYYY-MM-DD

    section Planning
    Requirements :done, a1, 2026-12-01, 3d
    Design :done, a2, after a1, 4d

    section Development
    Backend :active, b1, 2026-12-08, 7d
    Frontend :b2, after b1, 10d

    section Testing
    Testing :c1, after b2, 4d
```

## Pie Chart

```mermaid
pie showData
    title Development Time
    "Frontend" : 40
    "Backend" : 35
    "Testing" : 15
    "Documentation" : 10
```

## Git Graph

```mermaid
gitGraph
    commit id: "Initial Commit"
    commit id: "Add Database"
    branch feature
    checkout feature
    commit id: "Add Editor"
    commit id: "Add Preview"
    checkout main
    merge feature
    commit id: "Release v1.0"
```

---

# 14. HTML Elements

## Details and Summary

<details>
<summary>Click to expand</summary>

This is hidden content.

You can include:

- Lists
- **Bold text**
- Links

</details>

## Keyboard Input

Press <kbd>Ctrl</kbd> + <kbd>S</kbd> to save.

Press <kbd>Ctrl</kbd> + <kbd>Z</kbd> to undo.

## Abbreviation

The <abbr title="HyperText Markup Language">HTML</abbr> standard is used for web documents.

## Superscript and Subscript

Water: H<sub>2</sub>O

Square: X<sup>2</sup>

## Progress

<progress value="70" max="100">70%</progress>

## Definition List

<dl>
    <dt>Markdown</dt>
    <dd>A lightweight markup language.</dd>

    <dt>Mermaid</dt>
    <dd>A text-based diagramming tool.</dd>

    <dt>LaTeX</dt>
    <dd>A typesetting system for mathematical expressions.</dd>
</dl>

---

# 15. Footnotes

Markdown is a lightweight markup language.[^1]

It supports formatting and structured documents.[^2]

[^1]: Markdown was created by John Gruber.
[^2]: Extended Markdown implementations add additional features.

---

# 16. Definition Lists

Markdown
: A lightweight markup language.

Mermaid
: A diagramming and charting tool.

KaTeX
: A JavaScript math typesetting library.

---

# 17. Admonitions / Callouts

> [!NOTE]
> This is a note callout.

> [!TIP]
> This is a useful tip.

> [!IMPORTANT]
> This is important information.

> [!WARNING]
> Be careful while modifying files.

> [!CAUTION]
> This operation cannot be undone.

> [!DANGER]
> This is a dangerous operation.

> [!SUCCESS]
> Operation completed successfully.

---

# 18. Emoji

:smile: :rocket: :fire: :computer:

😀 😎 🚀 🔥 💻 🎯

---

# 19. Nested Mixed Content

> ## Project Documentation
>
> This project contains:
>
> 1. Frontend
>    - Editor
>    - Preview
> 2. Backend
>    - Database
>    - File System
>
> ```rust
> fn main() {
>     println!("Hello from nested code!");
> }
> ```
>
> **End of nested content.**

---

# 20. Long Text and Wrapping

This is a deliberately long paragraph designed to test text wrapping, horizontal overflow, layout behavior, line spacing, word breaking, and the handling of extremely long content in your Markdown renderer. The text should automatically wrap according to the available container width without breaking the overall document layout.

ThisIsAnExtremelyLongWordWithoutAnySpacesToTestHowYourApplicationHandlesLongUnbrokenTextAndWhetherItCausesHorizontalOverflowInTheEditorOrPreview.

---

# 21. Unicode and International Text

English: Hello World

Hindi: नमस्ते दुनिया

Japanese: こんにちは世界

Chinese: 你好，世界

Arabic: مرحبا بالعالم

Russian: Привет мир

Special characters: © ® ™ € £ ¥ ₹

Symbols: → ← ↑ ↓ ↔ ⇒ ⇔ ± × ÷ ≠ ≤ ≥ ∞

---

# 22. Edge Cases

## Empty Heading

##

## Empty List

-

## Consecutive Formatting

***Bold italic text***

## Multiple Blank Lines



Text after multiple blank lines.

## Empty Link

[]()

## Empty Image

![]()

## Special Table Characters

| Column 1 | Column 2 |
|---|---|
| A \| B | Value |
| C | D |

## Repeated Code

```text
```

## Long Inline Code

`This is a deliberately long inline code section to test horizontal scrolling and overflow behavior inside paragraphs.`

---

# 23. Document Metadata

| Property | Value |
|---|---|
| Document | Markdown Complete Test |
| Version | 1.0.0 |
| Format | Markdown |
| Encoding | UTF-8 |
| Created | 2026-12-26 |
| Status | Testing |

---

# 24. Final Checklist

- [x] Headings
- [x] Paragraphs
- [x] Bold and italic
- [x] Strikethrough
- [x] Inline code
- [x] Blockquotes
- [x] Nested blockquotes
- [x] Ordered lists
- [x] Unordered lists
- [x] Task lists
- [x] Links
- [x] Images
- [x] Code blocks
- [x] Syntax highlighting
- [x] Tables
- [x] Horizontal rules
- [x] Escaping
- [x] LaTeX mathematics
- [x] Mermaid diagrams
- [x] HTML elements
- [x] Footnotes
- [x] Definition lists
- [x] Admonitions
- [x] Emoji
- [x] Unicode
- [x] Edge cases

---

# End of Markdown Test

**If everything renders correctly, your Markdown engine is ready for more advanced testing.**

Last updated: 2026-12-26
