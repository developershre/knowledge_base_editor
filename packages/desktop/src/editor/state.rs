use serde::{Deserialize, Serialize};

/// Editing mode supported by the Markdown editor engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EditorMode {
    #[default]
    Source,
    LivePreview,
    Reading,
}

impl EditorMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Source => "Source",
            Self::LivePreview => "Live Preview",
            Self::Reading => "Reading",
        }
    }
}

/// Rust-side observable state of a `MarkdownEditor` instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorState {
    pub content: String,
    pub mode: EditorMode,
    pub word_count: usize,
    pub character_count: usize,
    pub line_count: usize,
    pub cursor_line: usize,
    pub cursor_column: usize,
    pub is_dirty: bool,
    pub is_ready: bool,
    pub error_message: Option<String>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            content: String::new(),
            mode: EditorMode::Source,
            word_count: 0,
            character_count: 0,
            line_count: 1,
            cursor_line: 1,
            cursor_column: 1,
            is_dirty: false,
            is_ready: false,
            error_message: None,
        }
    }
}

impl EditorState {
    pub fn from_content(content: impl Into<String>, mode: EditorMode) -> Self {
        let content = content.into();
        let mut state = Self {
            content,
            mode,
            ..Default::default()
        };
        state.recompute_counts();
        state
    }

    pub fn recompute_counts(&mut self) {
        self.character_count = self.content.chars().count();
        self.word_count = self.content.split_whitespace().count();
        self.line_count = if self.content.is_empty() {
            1
        } else {
            self.content.split('\n').count()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_chars_and_lines() {
        let s = EditorState::from_content("# Hello\n\nThis is **Markdown**.", EditorMode::Source);
        assert_eq!(s.word_count, 5);
        assert_eq!(s.line_count, 3);
        assert_eq!(s.character_count, 30);
    }

    #[test]
    fn empty_document_has_one_line_and_zero_words() {
        let s = EditorState::from_content("", EditorMode::Source);
        assert_eq!(s.word_count, 0);
        assert_eq!(s.character_count, 0);
        assert_eq!(s.line_count, 1);
    }
}
