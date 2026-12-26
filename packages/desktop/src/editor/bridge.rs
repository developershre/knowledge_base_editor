use dioxus::document::eval;
use serde::Serialize;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::editor::commands::EditorCommand;
use crate::editor::config::EditorConfig;
use crate::editor::events::EditorEvent;
use crate::editor::state::EditorMode;

/// Outbound Rust → JavaScript bridge messages for CodeMirror 6.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "op")]
pub enum BridgeMessage {
    Init {
        id: String,
        content: String,
        mode: EditorMode,
        theme: String,
        read_only: bool,
        config: EditorConfig,
    },
    SetContent {
        id: String,
        content: String,
    },
    SetMode {
        id: String,
        mode: EditorMode,
    },
    SetTheme {
        id: String,
        theme: String,
    },
    SetConfig {
        id: String,
        config: EditorConfig,
    },
    SetReadOnly {
        id: String,
        read_only: bool,
    },
    ExecuteCommand {
        id: String,
        command: EditorCommand,
    },
    Destroy {
        id: String,
    },
}

/// Sender handle for one mounted CodeMirror 6 instance.
#[derive(Clone)]
pub struct EditorBridge {
    editor_id: String,
    tx: UnboundedSender<BridgeMessage>,
}

impl EditorBridge {
    /// Start the JS message pump for `editor_id` and return `(bridge, rx_pump_future_parts)`.
    pub fn create(editor_id: String) -> (Self, UnboundedReceiver<BridgeMessage>) {
        let (tx, rx) = unbounded_channel();
        (Self { editor_id, tx }, rx)
    }

    pub fn send(&self, msg: BridgeMessage) {
        let _ = self.tx.send(msg);
    }

    pub fn destroy(&self) {
        self.send(BridgeMessage::Destroy {
            id: self.editor_id.clone(),
        });
    }

    /// Run the bidirectional JS ↔ Rust event loop until `Destroy` or WebView teardown.
    pub async fn run_loop(
        mut rx: UnboundedReceiver<BridgeMessage>,
        mut on_event: impl FnMut(EditorEvent),
    ) {
        let js = r#"
            (async () => {
                const waitForEditorApi = async () => {
                    for (let i = 0; i < 60; i++) {
                        if (window.MindVaultEditor && window.CM6) return true;
                        await new Promise(r => setTimeout(r, 25));
                    }
                    return false;
                };

                const ready = await waitForEditorApi();
                if (!ready) {
                    dioxus.send({
                        type: "Error",
                        message: "CodeMirror 6 assets failed to load in WebView."
                    });
                    return;
                }

                const emit = (ev) => dioxus.send(ev);
                dioxus.send({ type: "BridgeReady" });

                while (true) {
                    let msg;
                    try {
                        msg = await dioxus.recv();
                    } catch (_) {
                        break;
                    }
                    if (!msg || !msg.op) continue;
                    const api = window.MindVaultEditor;
                    try {
                        switch (msg.op) {
                            case "Init":
                                api.initializeEditor({
                                    id: msg.id,
                                    content: msg.content,
                                    mode: msg.mode,
                                    theme: msg.theme,
                                    readOnly: msg.read_only,
                                    config: msg.config,
                                }, emit);
                                break;
                            case "SetContent":
                                api.setContent(msg.id, msg.content);
                                break;
                            case "SetMode":
                                api.setMode(msg.id, msg.mode);
                                break;
                            case "SetTheme":
                                api.setTheme(msg.id, msg.theme);
                                break;
                            case "SetConfig":
                                api.setConfig(msg.id, msg.config);
                                break;
                            case "SetReadOnly":
                                api.setReadOnly(msg.id, msg.read_only);
                                break;
                            case "ExecuteCommand":
                                api.executeCommand(msg.id, msg.command);
                                break;
                            case "Destroy":
                                api.destroyEditor(msg.id);
                                return;
                        }
                    } catch (err) {
                        emit({
                            type: "Error",
                            message: String(err && err.message ? err.message : err),
                        });
                    }
                }
            })();
        "#;

        let mut eval_handle = eval(js);
        // Wait for JS `waitForEditorApi()` and `BridgeReady` before sending `Init`
        // so `BridgeMessage::Init` is never dropped before `dioxus.recv()` is active.
        match eval_handle.recv::<serde_json::Value>().await {
            Ok(val) => {
                if val.get("type").and_then(|t| t.as_str()) != Some("BridgeReady") {
                    if let Ok(ev) = serde_json::from_value::<EditorEvent>(val) {
                        on_event(ev);
                    }
                    return;
                }
            }
            Err(_) => return,
        }

        loop {
            tokio::select! {
                Some(msg) = rx.recv() => {
                    let is_destroy = matches!(msg, BridgeMessage::Destroy { .. });
                    if let Ok(val) = serde_json::to_value(msg) {
                        let _ = eval_handle.send(val);
                    }
                    if is_destroy {
                        break;
                    }
                }
                ev_res = eval_handle.recv::<EditorEvent>() => {
                    match ev_res {
                        Ok(ev) => on_event(ev),
                        Err(_) => break,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_init_and_set_content_messages() {
        let msg = BridgeMessage::SetContent {
            id: "cm-1".to_string(),
            content: "# Title".to_string(),
        };
        let v = serde_json::to_value(&msg).expect("serialize BridgeMessage");
        assert_eq!(v["op"], "SetContent");
        assert_eq!(v["id"], "cm-1");
        assert_eq!(v["content"], "# Title");
    }
}
