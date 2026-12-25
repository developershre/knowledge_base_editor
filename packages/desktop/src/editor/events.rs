use serde::{Deserialize, Serialize};

/// Events emitted from the CodeMirror 6 JavaScript host to Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EditorEvent {
    EditorReady {
        line: usize,
        column: usize,
    },
    ContentChanged {
        content: String,
    },
    CursorMoved {
        line: usize,
        column: usize,
        selection_from: usize,
        selection_to: usize,
    },
    EditorFocused,
    EditorBlurred,
    Error {
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_content_changed_and_cursor_moved() {
        let ev1: EditorEvent =
            serde_json::from_str(r#"{"type":"ContentChanged","content":"hello"}"#)
                .expect("ContentChanged");
        assert_eq!(
            ev1,
            EditorEvent::ContentChanged {
                content: "hello".to_string()
            }
        );

        let ev2: EditorEvent = serde_json::from_str(
            r#"{"type":"CursorMoved","line":3,"column":7,"selection_from":12,"selection_to":18}"#,
        )
        .expect("CursorMoved");
        assert_eq!(
            ev2,
            EditorEvent::CursorMoved {
                line: 3,
                column: 7,
                selection_from: 12,
                selection_to: 18,
            }
        );
    }
}
