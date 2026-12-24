use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::VaultManager;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};

use crate::state::WorkspaceState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PdfDisplayMode {
    Reader,
    Text,
}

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

/// Native WebView PDF Reader with lazy text extraction toggle.
#[component]
pub fn PdfViewer() -> Element {
    let state = use_context::<WorkspaceState>();
    let vault = (state.vault)();
    let rel_path = (state.active_note_path)();

    let mut mode = use_signal(|| PdfDisplayMode::Reader);
    let mut loaded_key = use_signal(|| Option::<PathBuf>::None);
    let mut blob_url = use_signal(|| Option::<String>::None);
    let mut extracted_text = use_signal(|| Option::<String>::None);
    let mut load_error = use_signal(|| Option::<String>::None);

    if loaded_key() != rel_path {
        loaded_key.set(rel_path.clone());
        blob_url.set(None);
        extracted_text.set(None);
        load_error.set(None);
        mode.set(PdfDisplayMode::Reader);

        if let (Some(info), Some(rel)) = (vault.clone(), rel_path.clone()) {
            let full = info.root_path.join(&rel);
            match std::fs::read(&full) {
                Ok(bytes) => {
                    let b64 = encode_base64(&bytes);
                    spawn(async move {
                        let mut eval = document::eval(
                            r#"
                            const b64 = await dioxus.recv();
                            try {
                                if (window.__orynthiaPdfUrl) {
                                    URL.revokeObjectURL(window.__orynthiaPdfUrl);
                                }
                                const bin = atob(b64);
                                const arr = new Uint8Array(bin.length);
                                for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
                                const blob = new Blob([arr], { type: 'application/pdf' });
                                const url = URL.createObjectURL(blob);
                                window.__orynthiaPdfUrl = url;
                                dioxus.send(url);
                            } catch (_) {
                                dioxus.send('');
                            }
                            "#,
                        );
                        let _ = eval.send(b64);
                        if let Ok(url) = eval.recv::<String>().await {
                            if !url.is_empty() {
                                blob_url.set(Some(url));
                            } else {
                                load_error.set(Some("Could not create PDF preview URL.".into()));
                            }
                        }
                    });
                }
                Err(err) => {
                    load_error.set(Some(format!("Failed to read PDF: {err}")));
                }
            }
        }
    }

    let file_label = rel_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Document.pdf")
        .to_string();

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0 overflow-hidden bg-background",
            // Compact PDF Reader Toolbar
            div { class: "h-9 shrink-0 px-3 border-b border-border bg-muted/30 flex items-center justify-between text-xs",
                div { class: "flex items-center gap-2 min-w-0",
                    Badge { variant: BadgeVariant::Outline, class: "text-[10px]", "PDF" }
                    span { class: "truncate text-foreground/90 font-medium", "{file_label}" }
                }
                div { class: "flex items-center gap-1",
                    Button {
                        variant: if mode() == PdfDisplayMode::Reader { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-6 px-2 text-xs",
                        onclick: move |_| mode.set(PdfDisplayMode::Reader),
                        "PDF Reader"
                    }
                    Button {
                        variant: if mode() == PdfDisplayMode::Text { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-6 px-2 text-xs",
                        onclick: move |_| {
                            if extracted_text().is_none() {
                                if let (Some(info), Some(rel)) = ((state.vault)(), (state.active_note_path)()) {
                                    let text = VaultManager::read_document(&info.root_path, &rel)
                                        .map(|d| d.text)
                                        .unwrap_or_else(|e| format!("Failed to extract text: {e}"));
                                    extracted_text.set(Some(text));
                                }
                            }
                            mode.set(PdfDisplayMode::Text);
                        },
                        "Extracted Text"
                    }
                }
            }

            if mode() == PdfDisplayMode::Reader {
                if let Some(err) = load_error() {
                    div { class: "flex-1 flex items-center justify-center p-6 text-xs text-destructive",
                        "{err}"
                    }
                } else if let Some(url) = blob_url() {
                    iframe {
                        src: "{url}",
                        class: "flex-1 w-full h-full border-0 bg-background",
                    }
                } else {
                    div { class: "flex-1 flex items-center justify-center text-xs text-muted-foreground",
                        "Loading PDF..."
                    }
                }
            } else {
                div { class: "flex-1 overflow-y-auto px-8 py-6",
                    pre { class: "max-w-3xl mx-auto text-xs font-mono whitespace-pre-wrap leading-relaxed text-foreground/90",
                        "{extracted_text().unwrap_or_default()}"
                    }
                }
            }
        }
    }
}
