//! Pure-Rust document chunking, BM25-style retrieval, RAG prompt assembly, and citation matching.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::{AssistantScope, Citation};
#[cfg(not(target_arch = "wasm32"))]
use crate::{DocumentKind, VaultManager, VaultNode};

const MAX_CHUNK_CHARS: usize = 900;
const MAX_TOTAL_CONTEXT_CHARS: usize = 12_000;
const MAX_SINGLE_DOC_BYTES: u64 = 512 * 1024;
const MAX_CORPUS_DOCS: usize = 400;

const STOPWORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
    "from", "as", "is", "was", "are", "were", "be", "been", "being", "have", "has", "had", "do",
    "does", "did", "will", "would", "could", "should", "may", "might", "can", "about", "into",
    "over", "after", "this", "that", "these", "those", "it", "its", "they", "them", "their", "we",
    "our", "you", "your", "i", "me", "my", "what", "which", "who", "whom", "whose", "where",
    "when", "why", "how", "all", "any", "some", "no", "not", "only", "very", "just", "also",
    "than", "then", "so", "if", "because", "while", "during", "through", "between", "tell",
    "give", "show", "list", "find", "explain", "describe", "please", "summarize", "summary",
    "overview", "notes", "note", "vault", "document", "documents", "file", "files", "key",
    "points", "main", "ideas", "themes", "topics",
];

/// In-memory document representation ready for chunking and retrieval.
#[derive(Debug, Clone)]
pub struct VaultCorpusDoc {
    pub title: String,
    pub rel_path: PathBuf,
    pub content: String,
    pub tags: Vec<String>,
    pub outgoing_links: Vec<String>,
    pub is_active: bool,
}

/// Ranked excerpt selected to ground an LLM response.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextChunk {
    pub title: String,
    pub rel_path: PathBuf,
    pub heading: Option<String>,
    pub excerpt: String,
    pub tags: Vec<String>,
    pub score: f64,
}

/// Collect readable vault documents matching `scope`, substituting `active_content` for the
/// currently open note so unsaved edits are immediately visible to the assistant.
#[cfg(not(target_arch = "wasm32"))]
pub fn collect_vault_docs(
    vault_root: &Path,
    tree: &[VaultNode],
    active_path: Option<&Path>,
    active_content: &str,
    scope: AssistantScope,
    tags_by_path: &HashMap<PathBuf, Vec<String>>,
    links_by_path: &HashMap<PathBuf, Vec<String>>,
) -> Vec<VaultCorpusDoc> {
    let active_folder = active_path.and_then(|p| p.parent());
    let mut flat = Vec::new();
    flatten_nodes(tree, &mut flat);

    let mut docs = Vec::new();
    for (name, rel_path, kind) in flat {
        if docs.len() >= MAX_CORPUS_DOCS {
            break;
        }
        if !matches!(
            kind,
            DocumentKind::Markdown
                | DocumentKind::Text
                | DocumentKind::Yaml
                | DocumentKind::Pdf
        ) {
            continue;
        }

        let is_active = active_path.is_some_and(|ap| ap == rel_path.as_path());
        match scope {
            AssistantScope::EntireVault => {}
            AssistantScope::ActiveNote => {
                if !is_active {
                    continue;
                }
            }
            AssistantScope::ActiveFolder => match active_folder {
                Some(folder) => {
                    let same_folder = rel_path.parent().is_some_and(|p| p == folder);
                    if !same_folder && !is_active {
                        continue;
                    }
                }
                None => {
                    if !is_active {
                        continue;
                    }
                }
            },
        }

        let content = if is_active && kind != DocumentKind::Pdf {
            active_content.to_string()
        } else {
            let full_path = vault_root.join(&rel_path);
            if let Ok(meta) = std::fs::metadata(&full_path)
                && meta.len() > MAX_SINGLE_DOC_BYTES
                && kind != DocumentKind::Pdf
            {
                continue;
            }
            match VaultManager::read_document(vault_root, &rel_path) {
                Ok(doc) => doc.text,
                Err(_) => continue,
            }
        };

        if content.trim().is_empty() {
            continue;
        }

        let title = rel_path
            .file_stem()
            .or_else(|| rel_path.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or(&name)
            .to_string();

        let tags = tags_by_path.get(&rel_path).cloned().unwrap_or_default();
        let outgoing_links = links_by_path.get(&rel_path).cloned().unwrap_or_default();

        docs.push(VaultCorpusDoc {
            title,
            rel_path,
            content,
            tags,
            outgoing_links,
            is_active,
        });
    }

    docs
}

#[cfg(not(target_arch = "wasm32"))]
fn flatten_nodes(nodes: &[VaultNode], out: &mut Vec<(String, PathBuf, DocumentKind)>) {
    for node in nodes {
        match node {
            VaultNode::Folder { children, .. } => flatten_nodes(children, out),
            VaultNode::Note {
                name,
                relative_path,
                kind,
            } => out.push((name.clone(), relative_path.clone(), *kind)),
        }
    }
}

/// Split a document into heading-aware text chunks bounded by `MAX_CHUNK_CHARS`.
pub fn chunk_document(doc: &VaultCorpusDoc) -> Vec<ContextChunk> {
    let mut chunks = Vec::new();
    let mut current_heading: Option<String> = None;
    let mut buf = String::new();

    let flush = |buf: &mut String, heading: &Option<String>, chunks: &mut Vec<ContextChunk>| {
        let trimmed = buf.trim();
        if !trimmed.is_empty() {
            chunks.push(ContextChunk {
                title: doc.title.clone(),
                rel_path: doc.rel_path.clone(),
                heading: heading.clone(),
                excerpt: trimmed.to_string(),
                tags: doc.tags.clone(),
                score: 0.0,
            });
        }
        buf.clear();
    };

    for raw_line in doc.content.lines() {
        let trimmed = raw_line.trim_start();
        if let Some(level_text) = parse_markdown_heading(trimmed) {
            flush(&mut buf, &current_heading, &mut chunks);
            current_heading = Some(level_text.to_string());
            continue;
        }

        if raw_line.trim().is_empty() && buf.len() >= MAX_CHUNK_CHARS / 2 {
            flush(&mut buf, &current_heading, &mut chunks);
            continue;
        }

        if !buf.is_empty() && buf.len() + raw_line.len() + 1 > MAX_CHUNK_CHARS {
            flush(&mut buf, &current_heading, &mut chunks);
        }

        if !raw_line.trim().is_empty() || !buf.is_empty() {
            if !buf.is_empty() {
                buf.push('\n');
            }
            if raw_line.chars().count() > MAX_CHUNK_CHARS {
                let mut part = String::new();
                for ch in raw_line.chars() {
                    part.push(ch);
                    if part.len() >= MAX_CHUNK_CHARS - 16 {
                        buf.push_str(&part);
                        flush(&mut buf, &current_heading, &mut chunks);
                        part.clear();
                    }
                }
                if !part.is_empty() {
                    buf.push_str(&part);
                }
            } else {
                buf.push_str(raw_line);
            }
        }
    }

    flush(&mut buf, &current_heading, &mut chunks);
    chunks
}

fn parse_markdown_heading(line: &str) -> Option<&str> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) {
        let rest = &line[hashes..];
        if let Some(after_space) = rest.strip_prefix(' ') {
            let text = after_space.trim();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn tokenize(text: &str, filter_stopwords: bool) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter_map(|w| {
            let clean = w.trim_matches(|c| c == '-' || c == '_').to_ascii_lowercase();
            if clean.len() < 2 {
                return None;
            }
            if filter_stopwords && STOPWORDS.contains(&clean.as_str()) {
                return None;
            }
            Some(clean)
        })
        .collect()
}

fn is_overview_query(query: &str) -> bool {
    let lower = query.to_ascii_lowercase();
    [
        "summarize",
        "summary",
        "overview",
        "key points",
        "main ideas",
        "themes",
        "topics",
        "what is in",
        "what's in",
        "all notes",
        "entire vault",
        "this vault",
        "this note",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

/// Rank and select the best vault excerpts using BM25 scoring with title/tag/link/phrase boosts.
pub fn retrieve_context(
    docs: &[VaultCorpusDoc],
    query: &str,
    max_chunks: usize,
) -> (Vec<ContextChunk>, Vec<Citation>) {
    let mut all_chunks = Vec::new();
    let mut active_paths = HashSet::new();
    let mut links_by_path: HashMap<&Path, String> = HashMap::new();

    for doc in docs {
        if doc.is_active {
            active_paths.insert(doc.rel_path.as_path());
        }
        if !doc.outgoing_links.is_empty() {
            links_by_path.insert(doc.rel_path.as_path(), doc.outgoing_links.join(" "));
        }
        all_chunks.extend(chunk_document(doc));
    }

    if all_chunks.is_empty() || max_chunks == 0 {
        return (Vec::new(), Vec::new());
    }

    let query_terms: Vec<String> = {
        let filtered = tokenize(query, true);
        if filtered.is_empty() {
            tokenize(query, false)
        } else {
            filtered
        }
    };
    let lower_query = query.trim().to_ascii_lowercase();
    let overview = is_overview_query(query);

    let n = all_chunks.len() as f64;
    let mut doc_freq: HashMap<String, usize> = HashMap::new();
    let mut term_freqs: Vec<HashMap<String, usize>> = Vec::with_capacity(all_chunks.len());
    let mut chunk_lens: Vec<usize> = Vec::with_capacity(all_chunks.len());

    for chunk in &all_chunks {
        let mut combined = String::with_capacity(chunk.excerpt.len() + chunk.title.len() + 64);
        combined.push_str(&chunk.title);
        combined.push(' ');
        if let Some(ref h) = chunk.heading {
            combined.push_str(h);
            combined.push(' ');
        }
        for t in &chunk.tags {
            combined.push_str(t);
            combined.push(' ');
        }
        if let Some(links) = links_by_path.get(chunk.rel_path.as_path()) {
            combined.push_str(links);
            combined.push(' ');
        }
        combined.push_str(&chunk.excerpt);

        let tokens = tokenize(&combined, false);
        chunk_lens.push(tokens.len().max(1));
        let mut tf = HashMap::new();
        for tok in tokens {
            *tf.entry(tok).or_insert(0usize) += 1;
        }
        for tok in tf.keys() {
            *doc_freq.entry(tok.clone()).or_insert(0usize) += 1;
        }
        term_freqs.push(tf);
    }

    let avgdl = (chunk_lens.iter().sum::<usize>() as f64 / n).max(1.0);
    let k1 = 1.5;
    let b = 0.75;
    let active_boost = lower_query.contains("this note")
        || lower_query.contains("current note")
        || lower_query.contains("this page")
        || lower_query.contains("active note");

    for (idx, chunk) in all_chunks.iter_mut().enumerate() {
        let tf = &term_freqs[idx];
        let dl = chunk_lens[idx] as f64;
        let mut score = 0.0;

        for term in &query_terms {
            let df = *doc_freq.get(term).unwrap_or(&0) as f64;
            if df == 0.0 {
                continue;
            }
            let freq = *tf.get(term).unwrap_or(&0) as f64;
            if freq > 0.0 {
                let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
                let denom = freq + k1 * (1.0 - b + b * dl / avgdl);
                score += idf * (freq * (k1 + 1.0)) / denom;
            }

            let title_lower = chunk.title.to_ascii_lowercase();
            if title_lower.contains(term.as_str()) {
                score += 2.5;
            }
            if chunk
                .heading
                .as_ref()
                .is_some_and(|h| h.to_ascii_lowercase().contains(term.as_str()))
            {
                score += 1.5;
            }
            if chunk
                .tags
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(term.as_str()))
            {
                score += 2.0;
            }
        }

        if lower_query.len() >= 4
            && chunk.excerpt.to_ascii_lowercase().contains(&lower_query)
        {
            score += 4.0;
        }

        if active_boost && active_paths.contains(chunk.rel_path.as_path()) {
            score += 5.0;
        }

        chunk.score = score;
    }

    let mut selected: Vec<ContextChunk> = Vec::new();
    let max_positive = all_chunks.iter().any(|c| c.score > 0.0);

    if overview && (!max_positive || query_terms.len() <= 2) {
        // Spread chunks across distinct notes for vault/note summaries so coverage is broad.
        let mut by_doc: BTreeMap<PathBuf, Vec<ContextChunk>> = BTreeMap::new();
        for chunk in all_chunks {
            by_doc.entry(chunk.rel_path.clone()).or_default().push(chunk);
        }
        // Prioritize active note chunks first if active_boost applies.
        let mut doc_queues: Vec<Vec<ContextChunk>> = by_doc.into_values().collect();
        doc_queues.sort_by(|a, b| {
            let a_act = a.first().is_some_and(|c| active_paths.contains(c.rel_path.as_path()));
            let b_act = b.first().is_some_and(|c| active_paths.contains(c.rel_path.as_path()));
            b_act.cmp(&a_act)
        });

        let mut total_chars = 0usize;
        let mut round = 0usize;
        while selected.len() < max_chunks && total_chars < MAX_TOTAL_CONTEXT_CHARS {
            let mut added_any = false;
            for q in &doc_queues {
                if let Some(chunk) = q.get(round) {
                    if total_chars + chunk.excerpt.len() > MAX_TOTAL_CONTEXT_CHARS
                        && !selected.is_empty()
                    {
                        continue;
                    }
                    total_chars += chunk.excerpt.len();
                    selected.push(chunk.clone());
                    added_any = true;
                    if selected.len() >= max_chunks {
                        break;
                    }
                }
            }
            if !added_any {
                break;
            }
            round += 1;
        }
    } else {
        all_chunks.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.rel_path.cmp(&b.rel_path))
        });

        let mut total_chars = 0usize;
        let mut per_doc_count: HashMap<PathBuf, usize> = HashMap::new();
        let per_doc_cap = if docs.len() <= 2 { max_chunks } else { 3 };

        for chunk in all_chunks {
            if max_positive && chunk.score <= 0.0 && !selected.is_empty() {
                break;
            }
            let count = per_doc_count.entry(chunk.rel_path.clone()).or_insert(0);
            if *count >= per_doc_cap {
                continue;
            }
            if total_chars + chunk.excerpt.len() > MAX_TOTAL_CONTEXT_CHARS && !selected.is_empty() {
                continue;
            }
            total_chars += chunk.excerpt.len();
            *count += 1;
            selected.push(chunk);
            if selected.len() >= max_chunks {
                break;
            }
        }
    }

    let mut seen_paths = BTreeSet::new();
    let mut citations = Vec::new();
    for chunk in &selected {
        if seen_paths.insert(chunk.rel_path.clone()) {
            citations.push(Citation {
                title: chunk.title.clone(),
                rel_path: chunk.rel_path.clone(),
            });
        }
    }

    (selected, citations)
}

/// Build the system prompt and grounded user message for the LLM.
pub fn build_rag_prompt(
    vault_name: &str,
    scope: AssistantScope,
    total_docs: usize,
    chunks: &[ContextChunk],
) -> String {
    let mut prompt = format!(
        "You are Orynthia AI, a concise, accurate knowledge assistant embedded inside the user's personal knowledge vault \"{vault_name}\" ({total_docs} readable note(s) in current scope: {}).\n\
        Answer questions, summarize, and connect ideas strictly based on the vault excerpts provided below.\n\
        Rules:\n\
        - Cite supporting notes inline using WikiLink format like [[Note Title]].\n\
        - Do not invent facts that are not supported by the excerpts. If the excerpts lack the answer, say so clearly.\n\
        - Use clean, structured Markdown (short paragraphs, bullet lists, or headings where helpful).\n\n",
        scope.label(),
    );

    if chunks.is_empty() {
        prompt.push_str("No relevant note excerpts were found in the current scope.");
        return prompt;
    }

    prompt.push_str("=== VAULT EXCERPTS ===\n");
    for (idx, chunk) in chunks.iter().enumerate() {
        prompt.push_str(&format!("\n[{}] Title: {}", idx + 1, chunk.title));
        prompt.push_str(&format!(" | Path: {}", chunk.rel_path.display()));
        if let Some(ref heading) = chunk.heading {
            prompt.push_str(&format!(" | Section: {heading}"));
        }
        if !chunk.tags.is_empty() {
            let tag_list = chunk
                .tags
                .iter()
                .map(|t| format!("#{t}"))
                .collect::<Vec<_>>()
                .join(", ");
            prompt.push_str(&format!(" | Tags: {tag_list}"));
        }
        prompt.push('\n');
        prompt.push_str(&chunk.excerpt);
        prompt.push('\n');
    }
    prompt.push_str("=== END EXCERPTS ===");
    prompt
}

/// Return clickable citations referenced in `answer`, falling back to `fallback_citations`
/// when the model paraphrases without explicit `[[Title]]` references.
pub fn extract_citations(answer: &str, fallback_citations: &[Citation]) -> Vec<Citation> {
    let lower_answer = answer.to_ascii_lowercase();
    let mut matched = Vec::new();
    let mut seen = BTreeSet::new();

    for c in fallback_citations {
        let wikilink = format!("[[{}]]", c.title).to_ascii_lowercase();
        let title_lower = c.title.to_ascii_lowercase();
        if (lower_answer.contains(&wikilink)
            || (title_lower.len() >= 3 && lower_answer.contains(&title_lower)))
            && seen.insert(c.rel_path.clone())
        {
            matched.push(c.clone());
        }
    }

    if matched.is_empty() {
        fallback_citations.to_vec()
    } else {
        matched
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_doc(title: &str, rel: &str, content: &str, tags: &[&str], active: bool) -> VaultCorpusDoc {
        VaultCorpusDoc {
            title: title.to_string(),
            rel_path: PathBuf::from(rel),
            content: content.to_string(),
            tags: tags.iter().map(|s| (*s).to_string()).collect(),
            outgoing_links: Vec::new(),
            is_active: active,
        }
    }

    #[test]
    fn chunks_by_markdown_headings() {
        let doc = sample_doc(
            "Rust",
            "Rust.md",
            "# Ownership\nEach value has a single owner.\n\n## Borrowing\nReferences borrow without moving.",
            &["rust"],
            false,
        );
        let chunks = chunk_document(&doc);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].heading.as_deref(), Some("Ownership"));
        assert_eq!(chunks[1].heading.as_deref(), Some("Borrowing"));
    }

    #[test]
    fn bm25_ranks_matching_note_first() {
        let docs = vec![
            sample_doc(
                "Gardening",
                "Gardening.md",
                "Water tomatoes every morning in summer.",
                &["home"],
                false,
            ),
            sample_doc(
                "Rust Memory",
                "Rust Memory.md",
                "# Ownership\nRust enforces memory safety via the borrow checker without garbage collection.",
                &["programming", "rust"],
                false,
            ),
        ];

        let (chunks, citations) = retrieve_context(&docs, "how does rust borrow checker work?", 4);
        assert!(!chunks.is_empty());
        assert_eq!(chunks[0].title, "Rust Memory");
        assert_eq!(citations[0].rel_path, PathBuf::from("Rust Memory.md"));
    }

    #[test]
    fn overview_query_spreads_across_notes() {
        let docs = vec![
            sample_doc("Alpha", "Alpha.md", "Alpha content about planning.", &[], false),
            sample_doc("Beta", "Beta.md", "Beta content about execution.", &[], false),
            sample_doc("Gamma", "Gamma.md", "Gamma content about review.", &[], false),
        ];

        let (chunks, citations) = retrieve_context(&docs, "Summarize this vault", 3);
        assert_eq!(chunks.len(), 3);
        assert_eq!(citations.len(), 3);
    }

    #[test]
    fn extracts_explicit_wikilink_citations() {
        let retrieved = vec![
            Citation {
                title: "Alpha".into(),
                rel_path: PathBuf::from("Alpha.md"),
            },
            Citation {
                title: "Beta".into(),
                rel_path: PathBuf::from("Beta.md"),
            },
        ];
        let matched = extract_citations("According to [[Beta]], the deadline moved.", &retrieved);
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].title, "Beta");
    }

    #[test]
    fn rag_prompt_contains_excerpt_metadata() {
        let docs = vec![sample_doc(
            "Architecture",
            "Notes/Architecture.md",
            "# Core\nLocal-first Markdown storage.",
            &["design"],
            true,
        )];
        let (chunks, _) = retrieve_context(&docs, "local-first storage", 4);
        let prompt = build_rag_prompt("MyVault", AssistantScope::EntireVault, 1, &chunks);
        assert!(prompt.contains("MyVault"));
        assert!(prompt.contains("Notes/Architecture.md"));
        assert!(prompt.contains("#design"));
        assert!(prompt.contains("Local-first Markdown storage."));
    }
}
