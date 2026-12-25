use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use crate::editor::bridge::{BridgeMessage, EditorBridge};
use crate::editor::commands::EditorCommand;
use crate::editor::config::EditorConfig;
use crate::editor::events::EditorEvent;
use crate::editor::state::{EditorMode, EditorState};

const CM_BUNDLE_JS: Asset = asset!("/assets/editor/vendor/codemirror.bundle.js");
const EDITOR_JS: Asset = asset!("/assets/editor/editor.js");
const EDITOR_CSS: Asset = asset!("/assets/editor/editor.css");
const DARK_THEME_CSS: Asset = asset!("/assets/editor/themes/dark.css");
const LIGHT_THEME_CSS: Asset = asset!("/assets/editor/themes/light.css");

static NEXT_EDITOR_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

struct BridgeCleanup {
    bridge: Rc<RefCell<Option<EditorBridge>>>,
}

impl Drop for BridgeCleanup {
    fn drop(&mut self) {
        if let Some(b) = self.bridge.borrow_mut().take() {
            b.destroy();
        }
    }
}

/// Reusable CodeMirror 6 Markdown Editor component (Phase 1: Source Mode).
#[component]
pub fn MarkdownEditor(
    /// Authoritative Markdown source passed in by the parent.
    content: String,
    /// Optional document identity (e.g. file path or tab ID).
    #[props(default)]
    doc_id: Option<String>,
    /// Editing mode (`Source`, `LivePreview`, `Reading`).
    #[props(default)]
    mode: EditorMode,
    /// Visual theme (`"dark"` or `"light"`).
    #[props(default = "dark".to_string())]
    theme: String,
    /// Editor behavior & typography configuration.
    #[props(default)]
    config: EditorConfig,
    /// Read-only flag.
    #[props(default = false)]
    read_only: bool,
    /// Callback invoked with updated Markdown when the user edits the document.
    on_change: EventHandler<String>,
    /// Optional callback for state updates (counts, cursor position, readiness).
    #[props(default)]
    on_state_change: Option<EventHandler<EditorState>>,
) -> Element {
    let editor_id = use_hook(|| {
        let n = NEXT_EDITOR_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        format!("orynthia-cm-{n}")
    });

    let mut editor_state = use_signal(|| EditorState::from_content(content.clone(), mode));
    let last_synced_content = use_hook(|| Rc::new(RefCell::new(content.clone())));
    let last_doc_id = use_hook(|| Rc::new(RefCell::new(doc_id.clone())));
    let last_theme = use_hook(|| Rc::new(RefCell::new(theme.clone())));
    let last_mode = use_hook(|| Rc::new(Cell::new(mode)));
    let last_read_only = use_hook(|| Rc::new(Cell::new(read_only)));
    let last_config = use_hook(|| Rc::new(RefCell::new(config.clone())));
    let initialized = use_hook(|| Rc::new(Cell::new(false)));

    let bridge_slot: Rc<RefCell<Option<EditorBridge>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let _cleanup = use_hook(|| {
        Rc::new(BridgeCleanup {
            bridge: bridge_slot.clone(),
        })
    });

    // Sync external content/doc changes into CodeMirror without recreating the instance.
    if initialized.get() {
        let doc_changed = *last_doc_id.borrow() != doc_id;
        let content_differs = *last_synced_content.borrow() != content;
        if doc_changed || content_differs {
            *last_doc_id.borrow_mut() = doc_id.clone();
            *last_synced_content.borrow_mut() = content.clone();
            editor_state.with_mut(|s| {
                s.content = content.clone();
                s.is_dirty = false;
                s.recompute_counts();
            });
            if let Some(ref b) = *bridge_slot.borrow() {
                b.send(BridgeMessage::SetContent {
                    id: editor_id.clone(),
                    content: content.clone(),
                });
            }
        }

        if *last_theme.borrow() != theme {
            *last_theme.borrow_mut() = theme.clone();
            if let Some(ref b) = *bridge_slot.borrow() {
                b.send(BridgeMessage::SetTheme {
                    id: editor_id.clone(),
                    theme: theme.clone(),
                });
            }
        }

        if last_mode.get() != mode {
            last_mode.set(mode);
            editor_state.with_mut(|s| s.mode = mode);
            if let Some(ref b) = *bridge_slot.borrow() {
                b.send(BridgeMessage::SetMode {
                    id: editor_id.clone(),
                    mode,
                });
            }
        }

        if last_read_only.get() != read_only {
            last_read_only.set(read_only);
            if let Some(ref b) = *bridge_slot.borrow() {
                b.send(BridgeMessage::SetReadOnly {
                    id: editor_id.clone(),
                    read_only,
                });
            }
        }

        if *last_config.borrow() != config {
            *last_config.borrow_mut() = config.clone();
            if let Some(ref b) = *bridge_slot.borrow() {
                b.send(BridgeMessage::SetConfig {
                    id: editor_id.clone(),
                    config: config.clone(),
                });
            }
        }
    }

    let host_id = editor_id.clone();
    let init_flag = initialized.clone();
    let init_bridge_slot = bridge_slot.clone();
    let init_synced = last_synced_content.clone();
    let init_content = content.clone();
    let init_theme = theme.clone();
    let init_config = config.clone();
    let bridge_for_undo = bridge_slot.clone();
    let bridge_for_redo = bridge_slot.clone();
    let id_for_undo = editor_id.clone();
    let id_for_redo = editor_id.clone();

    let st = editor_state();

    rsx! {
        document::Link { rel: "stylesheet", href: EDITOR_CSS }
        document::Link { rel: "stylesheet", href: DARK_THEME_CSS }
        document::Link { rel: "stylesheet", href: LIGHT_THEME_CSS }
        document::Script { src: CM_BUNDLE_JS }
        document::Script { src: EDITOR_JS }

        div { class: "flex-1 flex flex-col min-h-0 overflow-hidden bg-background",
            // Phase 1 minimal header controls (Undo / Redo + error banner if any)
            div { class: "h-8 shrink-0 px-3 border-b border-border/60 flex items-center justify-between text-xs text-muted-foreground select-none",
                div { class: "flex items-center gap-1.5",
                    button {
                        r#type: "button",
                        title: "Undo (Ctrl+Z)",
                        class: "h-6 px-2 rounded hover:bg-accent hover:text-foreground transition-colors cursor-pointer",
                        onclick: move |_| {
                            if let Some(ref b) = *bridge_for_undo.borrow() {
                                b.send(BridgeMessage::ExecuteCommand {
                                    id: id_for_undo.clone(),
                                    command: EditorCommand::Undo,
                                });
                            }
                        },
                        "Undo"
                    }
                    button {
                        r#type: "button",
                        title: "Redo (Ctrl+Y)",
                        class: "h-6 px-2 rounded hover:bg-accent hover:text-foreground transition-colors cursor-pointer",
                        onclick: move |_| {
                            if let Some(ref b) = *bridge_for_redo.borrow() {
                                b.send(BridgeMessage::ExecuteCommand {
                                    id: id_for_redo.clone(),
                                    command: EditorCommand::Redo,
                                });
                            }
                        },
                        "Redo"
                    }
                }
                if let Some(ref err) = st.error_message {
                    span { class: "text-destructive truncate max-w-xs", "{err}" }
                }
            }

            // CodeMirror 6 Mount Container (initialized once on mount)
            div {
                id: "{editor_id}",
                class: "cm-editor-host flex-1 min-h-0",
                onmounted: move |_| {
                    if init_flag.get() {
                        return;
                    }
                    init_flag.set(true);
                    let (bridge, rx) = EditorBridge::create(host_id.clone());
                    bridge.send(BridgeMessage::Init {
                        id: host_id.clone(),
                        content: init_content.clone(),
                        mode,
                        theme: init_theme.clone(),
                        read_only,
                        config: init_config.clone(),
                    });
                    *init_bridge_slot.borrow_mut() = Some(bridge);

                    let synced_ref = init_synced.clone();
                    spawn(async move {
                        EditorBridge::run_loop(rx, move |ev| match ev {
                            EditorEvent::EditorReady { line, column } => {
                                editor_state.with_mut(|s| {
                                    s.is_ready = true;
                                    s.cursor_line = line;
                                    s.cursor_column = column;
                                    s.error_message = None;
                                });
                                if let Some(cb) = &on_state_change {
                                    cb.call(editor_state());
                                }
                            }
                            EditorEvent::ContentChanged { content: next } => {
                                *synced_ref.borrow_mut() = next.clone();
                                editor_state.with_mut(|s| {
                                    s.content = next.clone();
                                    s.is_dirty = true;
                                    s.recompute_counts();
                                });
                                on_change.call(next);
                                if let Some(cb) = &on_state_change {
                                    cb.call(editor_state());
                                }
                            }
                            EditorEvent::CursorMoved { line, column, .. } => {
                                editor_state.with_mut(|s| {
                                    s.cursor_line = line;
                                    s.cursor_column = column;
                                });
                                if let Some(cb) = &on_state_change {
                                    cb.call(editor_state());
                                }
                            }
                            EditorEvent::EditorFocused | EditorEvent::EditorBlurred => {}
                            EditorEvent::Error { message } => {
                                editor_state.with_mut(|s| s.error_message = Some(message));
                            }
                        })
                        .await;
                    });
                },
            }

            // Editor Status Bar
            div { class: "h-6 shrink-0 px-3 border-t border-border/60 flex items-center justify-between text-[11px] text-muted-foreground select-none",
                div { class: "flex items-center gap-3",
                    span { "{st.word_count} words" }
                    span { "{st.character_count} chars" }
                    span { "{st.line_count} lines" }
                }
                div { class: "flex items-center gap-3",
                    span { "Ln {st.cursor_line}, Col {st.cursor_column}" }
                    span { "{st.mode.label()}" }
                    span { "Markdown" }
                }
            }
        }
    }
}
