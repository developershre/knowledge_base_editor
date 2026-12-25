use serde::{Deserialize, Serialize};

/// Configuration for the reusable Markdown editor component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorConfig {
    pub font_size: u16,
    pub line_height: f32,
    pub line_wrapping: bool,
    pub show_line_numbers: bool,
    pub spellcheck: bool,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            font_size: 15,
            line_height: 1.65,
            line_wrapping: true,
            show_line_numbers: false,
            spellcheck: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrips_json() {
        let cfg = EditorConfig {
            font_size: 16,
            line_height: 1.8,
            line_wrapping: false,
            show_line_numbers: true,
            spellcheck: false,
        };
        let json = serde_json::to_string(&cfg).expect("serialize config");
        let back: EditorConfig = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(cfg, back);
    }
}
