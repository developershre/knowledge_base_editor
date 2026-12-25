use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::DocumentKind;

use crate::state::WorkspaceState;

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Renders Image, Audio, and Video vault files in an Obsidian-style centered media canvas.
#[component]
pub fn MediaViewer() -> Element {
    let state = use_context::<WorkspaceState>();
    let vault = (state.vault)();
    let rel_path = (state.active_note_path)();
    let kind = (state.active_doc_kind)();

    let mut loaded_key = use_signal(|| Option::<PathBuf>::None);
    let mut data_url = use_signal(|| Option::<String>::None);
    let mut file_size_kb = use_signal(|| 0usize);
    let mut load_error = use_signal(|| Option::<String>::None);

    if loaded_key() != rel_path {
        loaded_key.set(rel_path.clone());
        data_url.set(None);
        load_error.set(None);

        if let (Some(info), Some(rel)) = (vault.clone(), rel_path.clone()) {
            let full_path = info.root_path.join(&rel);
            match std::fs::read(&full_path) {
                Ok(bytes) => {
                    file_size_kb.set((bytes.len() / 1024).max(1));
                    let mime = DocumentKind::mime_type_for_path(&full_path);
                    let encoded = encode_base64(&bytes);
                    data_url.set(Some(format!("data:{mime};base64,{encoded}")));
                }
                Err(err) => {
                    load_error.set(Some(format!("Failed to load media file: {err}")));
                }
            }
        }
    }

    let file_name = rel_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Media")
        .to_string();

    rsx! {
        div { class: "flex-1 flex flex-col items-center justify-center p-8 min-h-0 overflow-auto bg-background",
            if let Some(err) = load_error() {
                div { class: "rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive",
                    "{err}"
                }
            } else if let Some(src) = data_url() {
                match kind {
                    DocumentKind::Image => rsx! {
                        div { class: "flex flex-col items-center gap-3 max-w-full max-h-full",
                            img {
                                src: "{src}",
                                alt: "{file_name}",
                                class: "max-w-full max-h-[75vh] rounded-lg border border-border object-contain shadow-sm",
                            }
                            span { class: "text-xs text-muted-foreground",
                                "{file_name} · {file_size_kb()} KB"
                            }
                        }
                    },
                    DocumentKind::Audio => rsx! {
                        div { class: "w-full max-w-md rounded-xl border border-border bg-card p-6 space-y-4 shadow-sm",
                            div { class: "space-y-1",
                                div { class: "text-sm font-medium text-foreground truncate", "{file_name}" }
                                div { class: "text-xs text-muted-foreground", "Audio · {file_size_kb()} KB" }
                            }
                            audio {
                                src: "{src}",
                                controls: true,
                                class: "w-full",
                            }
                        }
                    },
                    DocumentKind::Video => rsx! {
                        div { class: "flex flex-col items-center gap-3 max-w-full max-h-full",
                            video {
                                src: "{src}",
                                controls: true,
                                class: "max-w-full max-h-[75vh] rounded-lg border border-border bg-black shadow-sm",
                            }
                            span { class: "text-xs text-muted-foreground",
                                "{file_name} · {file_size_kb()} KB"
                            }
                        }
                    },
                    _ => rsx! {},
                }
            } else {
                span { class: "text-xs text-muted-foreground", "Loading media..." }
            }
        }
    }
}
