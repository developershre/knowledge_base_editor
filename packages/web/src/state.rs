use dioxus::prelude::*;
use mindvault_core::{parse_document_blocks, BlockKind, CanvasDocument, DocumentKind, InlineSpan};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebNote {
    pub path: String,
    pub title: String,
    pub kind: DocumentKind,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePage {
    #[default]
    Workspace,
    Graph,
    Canvas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorMode {
    #[default]
    Hybrid,
    Split,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeftPanel {
    #[default]
    Explorer,
    Search,
    Tags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightPanel {
    #[default]
    Backlinks,
    Outgoing,
    Properties,
    Outline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabItem {
    NewTab,
    Document { title: String, path: String },
}

impl TabItem {
    pub fn label(&self) -> &str {
        match self {
            Self::NewTab => "New tab",
            Self::Document { title, .. } => title,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub path: String,
    pub title: String,
    pub kind: DocumentKind,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCount {
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Copy)]
pub struct WebState {
    pub dark_mode: Signal<bool>,
    pub left_sidebar_open: Signal<bool>,
    pub right_sidebar_open: Signal<bool>,
    pub left_panel: Signal<LeftPanel>,
    pub right_panel: Signal<RightPanel>,
    pub active_page: Signal<ActivePage>,
    pub editor_mode: Signal<EditorMode>,
    pub notes: Signal<Vec<WebNote>>,
    pub open_tabs: Signal<Vec<TabItem>>,
    pub active_tab_index: Signal<usize>,
    pub active_note_path: Signal<Option<String>>,
    pub editing_block_id: Signal<Option<usize>>,
    pub search_query: Signal<String>,
    pub selected_tag: Signal<Option<String>>,
    pub sqlite_ready: Signal<bool>,
}

fn starter_notes() -> Vec<WebNote> {
    let mut canvas_doc = CanvasDocument::default();
    let a = mindvault_core::CanvasNode::new(
        "n1".into(),
        mindvault_core::CanvasNodeKind::Shape {
            shape: mindvault_core::VectorShape::RoundedRect,
            label: "Orynthia Web".into(),
        },
        80.0,
        100.0,
        180.0,
        80.0,
    );
    let b = mindvault_core::CanvasNode::new(
        "n2".into(),
        mindvault_core::CanvasNodeKind::Shape {
            shape: mindvault_core::VectorShape::Ellipse,
            label: "Vector Canvas".into(),
        },
        360.0,
        100.0,
        160.0,
        90.0,
    );
    let (fs, ts) = CanvasDocument::auto_sides(&a, &b);
    let edge = mindvault_core::CanvasEdge::new_connected(
        "e1".into(),
        "n1".into(),
        fs,
        "n2".into(),
        ts,
        mindvault_core::ArrowKind::End,
        mindvault_core::EdgeStyle::Curved,
    );
    canvas_doc.nodes.push(a);
    canvas_doc.nodes.push(b);
    canvas_doc.edges.push(edge);

    vec![
        WebNote {
            path: "Welcome.md".into(),
            title: "Welcome".into(),
            kind: DocumentKind::Markdown,
            content: "---\ntags:\n  - orynthia\n  - guide\n---\n\n# Welcome to Orynthia\n\nA local-first knowledge workspace running in Rust & WebAssembly.\n\n## Explore\n\n- Connect ideas with [[Architecture]] and [[Notes/Ideas]]\n- Design diagrams in [[Design]]\n- Click any paragraph or heading to edit it inline\n\n> Your Markdown notes and vector canvases live locally in your browser.\n".into(),
        },
        WebNote {
            path: "Architecture.md".into(),
            title: "Architecture".into(),
            kind: DocumentKind::Markdown,
            content: "---\ntags:\n  - rust\n  - architecture\n---\n\n# Architecture\n\nOrynthia shares `mindvault-core` across Desktop and Web:\n\n- **Markdown & YAML Engine** powered by `pulldown-cmark`\n- **Vector Canvas Engine** built from scratch in Rust\n- **Live WikiLinks & Backlinks** computed across your vault\n\nBack to [[Welcome]].\n".into(),
        },
        WebNote {
            path: "Notes/Ideas.md".into(),
            title: "Ideas".into(),
            kind: DocumentKind::Markdown,
            content: "# Ideas\n\n- Sketch system flows on the [[Design]] canvas\n- Tag notes with #ideas or #rust to group them in the Tags panel\n\nSee [[Welcome]] for more.\n".into(),
        },
        WebNote {
            path: "Design.canvas".into(),
            title: "Design".into(),
            kind: DocumentKind::Canvas,
            content: canvas_doc.to_json(),
        },
    ]
}

impl WebState {
    pub fn init() -> Self {
        let initial_notes = starter_notes();
        let first_title = initial_notes[0].title.clone();
        let first_path = initial_notes[0].path.clone();
        let state = Self {
            dark_mode: use_signal(|| true),
            left_sidebar_open: use_signal(|| true),
            right_sidebar_open: use_signal(|| true),
            left_panel: use_signal(LeftPanel::default),
            right_panel: use_signal(RightPanel::default),
            active_page: use_signal(ActivePage::default),
            editor_mode: use_signal(EditorMode::default),
            notes: use_signal(move || initial_notes),
            open_tabs: use_signal(move || {
                vec![TabItem::Document {
                    title: first_title.clone(),
                    path: first_path.clone(),
                }]
            }),
            active_tab_index: use_signal(|| 0usize),
            active_note_path: use_signal(move || Some(starter_notes()[0].path.clone())),
            editing_block_id: use_signal(|| None),
            search_query: use_signal(String::new),
            selected_tag: use_signal(|| None),
            sqlite_ready: use_signal(|| false),
        };

        // Initialize SQLite WASM + IndexedDB (and fall back to localStorage) on mount
        let mut notes_sig = state.notes;
        let mut tabs_sig = state.open_tabs;
        let mut active_sig = state.active_note_path;
        let mut sqlite_sig = state.sqlite_ready;
        use_effect(move || {
            spawn(async move {
                let starter = starter_notes();
                let (ok, sqlite_notes) = crate::db::init_web_sqlite(&starter).await;
                sqlite_sig.set(ok);
                if ok && !sqlite_notes.is_empty() {
                    let first = sqlite_notes[0].clone();
                    notes_sig.set(sqlite_notes);
                    tabs_sig.set(vec![TabItem::Document {
                        title: first.title,
                        path: first.path.clone(),
                    }]);
                    active_sig.set(Some(first.path));
                    return;
                }

                let mut eval = document::eval(
                    r#"
                    try {
                        const raw = localStorage.getItem('orynthia_web_vault_v1');
                        dioxus.send(raw || '');
                    } catch (_) {
                        dioxus.send('');
                    }
                    "#,
                );
                if let Ok(raw) = eval.recv::<String>().await {
                    if !raw.is_empty() {
                        if let Ok(saved) = serde_json::from_str::<Vec<WebNote>>(&raw) {
                            if !saved.is_empty() {
                                let first = saved[0].clone();
                                notes_sig.set(saved);
                                tabs_sig.set(vec![TabItem::Document {
                                    title: first.title,
                                    path: first.path.clone(),
                                }]);
                                active_sig.set(Some(first.path));
                            }
                        }
                    }
                }
            });
        });

        state
    }

    pub fn persist_to_browser(&self) {
        let notes = (self.notes)();
        if (self.sqlite_ready)() {
            crate::db::sync_notes_to_sqlite(&notes);
        }
        if let Ok(json) = serde_json::to_string(&notes) {
            let eval = document::eval(
                r#"
                const data = await dioxus.recv();
                try { localStorage.setItem('orynthia_web_vault_v1', data); } catch (_) {}
                "#,
            );
            let _ = eval.send(json);
        }
    }

    pub fn active_note(&self) -> Option<WebNote> {
        let path = (self.active_note_path)()?;
        (self.notes)().into_iter().find(|n| n.path == path)
    }

    pub fn update_active_content(&mut self, content: String) {
        let Some(path) = (self.active_note_path)() else {
            return;
        };
        let mut list = self.notes.write();
        if let Some(note) = list.iter_mut().find(|n| n.path == path) {
            note.content = content;
        }
        drop(list);
        self.persist_to_browser();
    }

    pub fn open_note(&mut self, path: String) {
        let note_opt = (self.notes)().into_iter().find(|n| n.path == path);
        let Some(note) = note_opt else {
            return;
        };
        let mut tabs = (self.open_tabs)();
        if let Some(idx) = tabs
            .iter()
            .position(|t| matches!(t, TabItem::Document { path: p, .. } if p == &path))
        {
            self.active_tab_index.set(idx);
        } else {
            let idx = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
            let item = TabItem::Document {
                title: note.title.clone(),
                path: note.path.clone(),
            };
            if tabs.is_empty() {
                tabs.push(item);
                self.active_tab_index.set(0);
            } else {
                tabs[idx] = item;
            }
            self.open_tabs.set(tabs);
        }
        self.active_note_path.set(Some(note.path));
        self.editing_block_id.set(None);
        self.active_page.set(if note.kind == DocumentKind::Canvas {
            ActivePage::Canvas
        } else {
            ActivePage::Workspace
        });
        self.normalize_tabs();
    }

    /// Re-align the tab strip with the document that is actually open.
    ///
    /// Keeps the same invariants as the desktop workspace: at most one empty
    /// placeholder (and only as the selected tab), an in-range active index,
    /// and a selection that points at `active_note_path`.
    fn normalize_tabs(&mut self) {
        let tabs = (self.open_tabs)();
        if tabs.is_empty() {
            self.open_tabs.set(vec![TabItem::NewTab]);
            self.active_tab_index.set(0);
            return;
        }

        let original_len = tabs.len();
        let old_active = (self.active_tab_index)().min(original_len - 1);

        let mut kept: Vec<TabItem> = Vec::with_capacity(original_len);
        let mut new_active = 0usize;
        let mut pruned = false;
        for (i, tab) in tabs.into_iter().enumerate() {
            if matches!(tab, TabItem::NewTab) && i != old_active {
                pruned = true;
                continue;
            }
            if i == old_active {
                new_active = kept.len();
            }
            kept.push(tab);
        }

        if let Some(active_path) = (self.active_note_path)() {
            let selected_is_active = matches!(
                kept.get(new_active),
                Some(TabItem::Document { path, .. }) if *path == active_path
            );
            if !selected_is_active {
                if let Some(idx) = kept.iter().position(
                    |t| matches!(t, TabItem::Document { path, .. } if *path == active_path),
                ) {
                    new_active = idx;
                }
            }
        }

        if pruned {
            self.open_tabs.set(kept);
        }
        if new_active != (self.active_tab_index)() {
            self.active_tab_index.set(new_active);
        }
    }

    pub fn new_tab(&mut self) {
        let tabs = (self.open_tabs)();
        let active = (self.active_tab_index)().min(tabs.len().saturating_sub(1));
        // Already sitting on an empty placeholder: don't stack another one.
        if tabs
            .get(active)
            .is_some_and(|t| matches!(t, TabItem::NewTab))
        {
            return;
        }

        let mut tabs = tabs;
        tabs.push(TabItem::NewTab);
        let idx = tabs.len() - 1;
        self.open_tabs.set(tabs);
        self.active_tab_index.set(idx);
        self.active_note_path.set(None);
        self.editing_block_id.set(None);
        self.active_page.set(ActivePage::Workspace);
        self.normalize_tabs();
    }

    pub fn select_tab(&mut self, idx: usize) {
        let tabs = (self.open_tabs)();
        let Some(tab) = tabs.get(idx).cloned() else {
            return;
        };
        self.active_tab_index.set(idx);
        match tab {
            TabItem::NewTab => {
                self.active_note_path.set(None);
                self.editing_block_id.set(None);
                self.active_page.set(ActivePage::Workspace);
            }
            TabItem::Document { path, .. } => {
                self.open_note(path);
            }
        }
        self.normalize_tabs();
    }

    pub fn close_tab(&mut self, idx: usize) {
        let mut tabs = (self.open_tabs)();
        if idx >= tabs.len() {
            return;
        }
        tabs.remove(idx);
        if tabs.is_empty() {
            tabs.push(TabItem::NewTab);
        }
        // Land on the tab that slid into this slot, but never on an empty
        // placeholder while a document tab is still open.
        let mut next_idx = idx.min(tabs.len() - 1);
        if matches!(tabs[next_idx], TabItem::NewTab) {
            if let Some(doc_idx) = tabs
                .iter()
                .position(|t| matches!(t, TabItem::Document { .. }))
            {
                next_idx = doc_idx;
            }
        }
        self.open_tabs.set(tabs);
        self.select_tab(next_idx);
    }

    pub fn create_untitled_note(&mut self) {
        let existing = (self.notes)();
        let mut idx = 0usize;
        let title = loop {
            let cand = if idx == 0 {
                "Untitled".to_string()
            } else {
                format!("Untitled {idx}")
            };
            let path = format!("{cand}.md");
            if !existing.iter().any(|n| n.path.eq_ignore_ascii_case(&path)) {
                break cand;
            }
            idx += 1;
        };
        let path = format!("{title}.md");
        self.notes.write().push(WebNote {
            path: path.clone(),
            title: title.clone(),
            kind: DocumentKind::Markdown,
            content: format!("# {title}\n\n"),
        });
        self.left_sidebar_open.set(true);
        self.left_panel.set(LeftPanel::Explorer);
        self.persist_to_browser();
        self.open_note(path);
    }

    pub fn create_untitled_canvas(&mut self) {
        let existing = (self.notes)();
        let mut idx = 0usize;
        let title = loop {
            let cand = if idx == 0 {
                "Untitled".to_string()
            } else {
                format!("Untitled {idx}")
            };
            let path = format!("{cand}.canvas");
            if !existing.iter().any(|n| n.path.eq_ignore_ascii_case(&path)) {
                break cand;
            }
            idx += 1;
        };
        let path = format!("{title}.canvas");
        self.notes.write().push(WebNote {
            path: path.clone(),
            title,
            kind: DocumentKind::Canvas,
            content: CanvasDocument::default().to_json(),
        });
        self.left_sidebar_open.set(true);
        self.left_panel.set(LeftPanel::Explorer);
        self.persist_to_browser();
        self.open_note(path);
    }

    pub fn rename_note(&mut self, old_path: &str, new_title: &str) {
        let trimmed = new_title.trim();
        if trimmed.is_empty() {
            return;
        }
        let sanitized: String = trimmed
            .chars()
            .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
            .collect();
        let sanitized = sanitized.trim().to_string();
        if sanitized.is_empty() {
            return;
        }

        let ext = old_path.rsplit('.').next().unwrap_or("md");
        let stem = sanitized
            .strip_suffix(&format!(".{ext}"))
            .unwrap_or(&sanitized)
            .to_string();
        if stem.is_empty() {
            return;
        }
        let folder_prefix = old_path
            .rsplit_once('/')
            .map(|(dir, _)| format!("{dir}/"))
            .unwrap_or_default();
        let new_path = format!("{folder_prefix}{stem}.{ext}");
        if new_path == old_path {
            return;
        }
        if (self.notes)().iter().any(|n| n.path == new_path) {
            return;
        }

        {
            let mut list = self.notes.write();
            if let Some(note) = list.iter_mut().find(|n| n.path == old_path) {
                note.path = new_path.clone();
                note.title = stem.clone();
            }
        }
        if (self.active_note_path)().as_deref() == Some(old_path) {
            self.active_note_path.set(Some(new_path.clone()));
        }
        let mut tabs = (self.open_tabs)();
        for tab in &mut tabs {
            if let TabItem::Document { title, path } = tab {
                if path == old_path {
                    *title = stem.clone();
                    *path = new_path.clone();
                }
            }
        }
        self.open_tabs.set(tabs);
        self.persist_to_browser();
    }

    pub fn delete_note(&mut self, path: &str) {
        self.notes.write().retain(|n| n.path != path);
        let mut tabs = (self.open_tabs)();
        tabs.retain(|t| !matches!(t, TabItem::Document { path: p, .. } if p == path));
        if tabs.is_empty() {
            tabs.push(TabItem::NewTab);
        }
        self.open_tabs.set(tabs);
        if (self.active_note_path)().as_deref() == Some(path) {
            let next_idx =
                (self.active_tab_index)().min((self.open_tabs)().len().saturating_sub(1));
            self.select_tab(next_idx);
        }
        self.persist_to_browser();
    }

    pub fn open_wikilink(&mut self, target: &str) {
        let clean = target
            .split('|')
            .next()
            .unwrap_or(target)
            .split('#')
            .next()
            .unwrap_or(target)
            .trim();
        if clean.is_empty() {
            return;
        }
        let found = (self.notes)().into_iter().find(|n| {
            n.title.eq_ignore_ascii_case(clean)
                || n.path.eq_ignore_ascii_case(clean)
                || n.path.eq_ignore_ascii_case(&format!("{clean}.md"))
                || n.path.eq_ignore_ascii_case(&format!("{clean}.canvas"))
        });
        if let Some(note) = found {
            self.open_note(note.path);
        } else {
            let path = format!("{clean}.md");
            self.notes.write().push(WebNote {
                path: path.clone(),
                title: clean.to_string(),
                kind: DocumentKind::Markdown,
                content: format!("# {clean}\n\n"),
            });
            self.persist_to_browser();
            self.open_note(path);
        }
    }

    pub fn search_vault(&self, query: &str) -> Vec<SearchHit> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        (self.notes)()
            .into_iter()
            .filter_map(|note| {
                let title_match = note.title.to_ascii_lowercase().contains(&q);
                let content_lower = note.content.to_ascii_lowercase();
                let pos = content_lower.find(&q);
                if !title_match && pos.is_none() {
                    return None;
                }
                let snippet = if let Some(idx) = pos {
                    let start = idx.saturating_sub(28);
                    let end = (idx + q.len() + 48).min(note.content.len());
                    note.content[start..end].replace('\n', " ")
                } else {
                    note.content.lines().take(2).collect::<Vec<_>>().join(" ")
                };
                Some(SearchHit {
                    path: note.path,
                    title: note.title,
                    kind: note.kind,
                    snippet,
                })
            })
            .collect()
    }

    pub fn outgoing_links_for(&self, path: &str) -> Vec<String> {
        let Some(note) = (self.notes)().into_iter().find(|n| n.path == path) else {
            return Vec::new();
        };
        let mut links = Vec::new();
        for block in parse_document_blocks(note.kind, &note.content) {
            match block.kind {
                BlockKind::Paragraph { spans } => collect_wikilinks(&spans, &mut links),
                BlockKind::List { items, .. } => {
                    for item in items {
                        collect_wikilinks(&item.spans, &mut links);
                    }
                }
                _ => {}
            }
        }
        links
    }

    pub fn backlinks_for(&self, target_path: &str) -> Vec<(String, String)> {
        let Some(target) = (self.notes)().into_iter().find(|n| n.path == target_path) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for note in (self.notes)() {
            if note.path == target_path {
                continue;
            }
            let links = self.outgoing_links_for(&note.path);
            let matches_target = links.iter().any(|l| {
                let clean = l
                    .split('|')
                    .next()
                    .unwrap_or(l)
                    .split('#')
                    .next()
                    .unwrap_or(l)
                    .trim();
                clean.eq_ignore_ascii_case(&target.title)
                    || clean.eq_ignore_ascii_case(&target.path)
            });
            if matches_target {
                out.push((note.path, note.title));
            }
        }
        out
    }

    pub fn tags_for(&self, path: &str) -> Vec<String> {
        let Some(note) = (self.notes)().into_iter().find(|n| n.path == path) else {
            return Vec::new();
        };
        extract_tags_from_note(&note)
    }

    pub fn all_tags(&self) -> Vec<TagCount> {
        let mut map: Vec<(String, usize)> = Vec::new();
        for note in &(self.notes)() {
            for tag in extract_tags_from_note(note) {
                if let Some(entry) = map.iter_mut().find(|(t, _)| *t == tag) {
                    entry.1 += 1;
                } else {
                    map.push((tag, 1));
                }
            }
        }
        map.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        map.into_iter()
            .map(|(name, count)| TagCount { name, count })
            .collect()
    }

    pub fn notes_with_tag(&self, tag: &str) -> Vec<WebNote> {
        (self.notes)()
            .into_iter()
            .filter(|n| extract_tags_from_note(n).iter().any(|t| t == tag))
            .collect()
    }

    pub fn graph_edges(&self) -> Vec<(String, String)> {
        let all = (self.notes)();
        let mut edges = Vec::new();
        for note in &all {
            for link in self.outgoing_links_for(&note.path) {
                let clean = link
                    .split('|')
                    .next()
                    .unwrap_or(&link)
                    .split('#')
                    .next()
                    .unwrap_or(&link)
                    .trim();
                if let Some(target) = all.iter().find(|n| {
                    n.title.eq_ignore_ascii_case(clean)
                        || n.path.eq_ignore_ascii_case(clean)
                        || n.path.eq_ignore_ascii_case(&format!("{clean}.md"))
                }) {
                    edges.push((note.path.clone(), target.path.clone()));
                }
            }
        }
        edges
    }
}

fn collect_wikilinks(spans: &[InlineSpan], out: &mut Vec<String>) {
    for span in spans {
        if let InlineSpan::WikiLink(target) = span {
            if !out.contains(target) {
                out.push(target.clone());
            }
        }
    }
}

fn extract_tags_from_note(note: &WebNote) -> Vec<String> {
    let mut tags = Vec::new();
    for block in parse_document_blocks(note.kind, &note.content) {
        match block.kind {
            BlockKind::Frontmatter { entries } | BlockKind::YamlSection { entries } => {
                for entry in entries {
                    if entry.key.eq_ignore_ascii_case("tags") {
                        for item in entry.items {
                            let clean = item.trim().trim_start_matches('#').to_string();
                            if !clean.is_empty() && !tags.contains(&clean) {
                                tags.push(clean);
                            }
                        }
                    }
                }
            }
            BlockKind::Paragraph { spans } => collect_inline_tags(&spans, &mut tags),
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_inline_tags(&item.spans, &mut tags);
                }
            }
            _ => {}
        }
    }
    tags
}

fn collect_inline_tags(spans: &[InlineSpan], out: &mut Vec<String>) {
    for span in spans {
        if let InlineSpan::Text(t) = span {
            for word in t.split_whitespace() {
                if let Some(rest) = word.strip_prefix('#') {
                    let clean: String = rest
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                        .collect();
                    if !clean.is_empty() && !out.contains(&clean) {
                        out.push(clean);
                    }
                }
            }
        }
    }
}
