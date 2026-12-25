use serde::{Deserialize, Serialize};

/// Commands sent from Rust to the CodeMirror 6 JavaScript instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EditorCommand {
    Undo,
    Redo,
    Focus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_commands() {
        let json = serde_json::to_string(&EditorCommand::Undo).expect("serialize Undo");
        assert_eq!(json, r#"{"type":"Undo"}"#);
    }
}
