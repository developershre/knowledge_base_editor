use std::path::PathBuf;

use dioxus::prelude::*;
use mindvault_core::{
    apply_pdf_annotations, get_pdf_page_sizes, PdfAnnotation, PdfAnnotationKind, VaultManager,
};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::input::{Input, InputSize, InputVariant};
use ui::components::ui::separator::{Separator, SeparatorOrientation};
use ui::components::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use ui::icons::{
    ArrowLeftIcon, ArrowRightIcon, CloseIcon, CursorIcon, PencilIcon, SaveIcon, TrashIcon,
    TypeIcon,
};

use crate::state::WorkspaceState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PdfDisplayMode {
    Reader,
    Editor,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PdfTool {
    Select,
    Text,
    Highlight,
    Draw,
}

#[derive(Debug, Clone, PartialEq)]
enum PdfDrag {
    None,
    Moving {
        id: String,
        last_norm: (f32, f32),
    },
    Highlighting {
        start: (f32, f32),
        curr: (f32, f32),
    },
    Drawing {
        points: Vec<(f32, f32)>,
    },
}

fn next_ann_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("ann-{nanos:x}")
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

fn rgb_to_css(c: (f32, f32, f32)) -> String {
    let r = (c.0 * 255.0).round() as u8;
    let g = (c.1 * 255.0).round() as u8;
    let b = (c.2 * 255.0).round() as u8;
    format!("rgb({r},{g},{b})")
}

fn refresh_blob_url(bytes: Vec<u8>, mut blob_url: Signal<Option<String>>, mut load_error: Signal<Option<String>>) {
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

/// Interactive PDF Reader, Editor (Text, Highlights, Freehand, Signature), and Text Extractor.
#[component]
pub fn PdfViewer() -> Element {
    let state = use_context::<WorkspaceState>();
    let vault = (state.vault)();
    let rel_path = (state.active_note_path)();

    let mut mode = use_signal(|| PdfDisplayMode::Reader);
    let mut loaded_key = use_signal(|| Option::<PathBuf>::None);
    let mut pdf_bytes = use_signal(Vec::<u8>::new);
    let mut page_sizes = use_signal(|| vec![(612.0_f32, 792.0_f32)]);
    let mut current_page = use_signal(|| 1_u32);
    let mut blob_url = use_signal(|| Option::<String>::None);
    let mut extracted_text = use_signal(|| Option::<String>::None);
    let mut load_error = use_signal(|| Option::<String>::None);

    // Editor state
    let mut tool = use_signal(|| PdfTool::Select);
    let mut ink_color = use_signal(|| (0.07_f32, 0.09_f32, 0.15_f32));
    let mut highlight_color = use_signal(|| (0.98_f32, 0.85_f32, 0.25_f32));
    let mut text_size = use_signal(|| 14.0_f32);
    let mut annotations = use_signal(Vec::<PdfAnnotation>::new);
    let mut selected_ann = use_signal(|| Option::<String>::None);
    let mut drag = use_signal(|| PdfDrag::None);

    // Inline text placement
    let mut pending_text_pos = use_signal(|| Option::<(f32, f32)>::None);
    let mut pending_text_val = use_signal(String::new);

    // Signature pad modal state
    let mut sig_modal_open = use_signal(|| false);
    let mut sig_strokes = use_signal(Vec::<Vec<(f32, f32)>>::new);
    let mut sig_active_stroke = use_signal(Vec::<(f32, f32)>::new);
    let mut sig_drawing = use_signal(|| false);
    let mut sig_typed = use_signal(String::new);
    let mut sig_tab = use_signal(|| "draw".to_string());

    if loaded_key() != rel_path {
        loaded_key.set(rel_path.clone());
        blob_url.set(None);
        extracted_text.set(None);
        load_error.set(None);
        annotations.set(Vec::new());
        selected_ann.set(None);
        pending_text_pos.set(None);
        current_page.set(1);
        mode.set(PdfDisplayMode::Reader);

        if let (Some(info), Some(rel)) = (vault.clone(), rel_path.clone()) {
            let full = info.root_path.join(&rel);
            match std::fs::read(&full) {
                Ok(bytes) => {
                    let sizes = get_pdf_page_sizes(&bytes).unwrap_or_else(|_| vec![(612.0, 792.0)]);
                    page_sizes.set(sizes);
                    pdf_bytes.set(bytes.clone());
                    refresh_blob_url(bytes, blob_url, load_error);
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
    let total_pages = page_sizes.read().len().max(1) as u32;
    let cur_page = current_page().clamp(1, total_pages);
    let (page_w, page_h) = page_sizes
        .read()
        .get((cur_page - 1) as usize)
        .copied()
        .unwrap_or((612.0, 792.0));
    let svg_vh = (1000.0_f32 * (page_h / page_w.max(1.0))).max(400.0);
    let display_w = 720.0_f32;
    let display_h = (display_w * (page_h / page_w.max(1.0))).max(300.0);
    let has_unsaved = !annotations.read().is_empty();

    let page_anns: Vec<PdfAnnotation> = annotations
        .read()
        .iter()
        .filter(|a| a.page == cur_page)
        .cloned()
        .collect();

    let file_label_for_save = file_label.clone();
    let vault_for_save = vault.clone();
    let rel_for_save = rel_path.clone();
    let save_pdf = move |save_as: bool| {
        let mut st = state;
        let raw = pdf_bytes.read().clone();
        let anns = annotations.read().clone();
        if raw.is_empty() {
            return;
        }
        let updated = match apply_pdf_annotations(&raw, &anns) {
            Ok(b) => b,
            Err(err) => {
                st.notify(format!("PDF save failed: {err}"));
                return;
            }
        };
        let target_path = if save_as {
            rfd::FileDialog::new()
                .set_file_name(&file_label_for_save)
                .add_filter("PDF Document", &["pdf"])
                .save_file()
        } else {
            vault_for_save
                .as_ref()
                .zip(rel_for_save.as_ref())
                .map(|(v, r)| v.root_path.join(r))
        };
        let Some(dest) = target_path else {
            return;
        };
        match std::fs::write(&dest, &updated) {
            Ok(()) => {
                if !save_as {
                    pdf_bytes.set(updated.clone());
                    annotations.set(Vec::new());
                    selected_ann.set(None);
                    refresh_blob_url(updated, blob_url, load_error);
                }
                st.notify(format!("Saved PDF to {}", dest.display()));
            }
            Err(err) => st.notify(format!("Write failed: {err}")),
        }
    };
    let mut save_pdf_as = save_pdf.clone();
    let mut save_pdf_in_place = save_pdf;

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0 overflow-hidden bg-background",
            // Toolbar
            div { class: "h-10 shrink-0 px-3 border-b border-border bg-muted/30 flex items-center justify-between gap-2 text-xs select-none",
                div { class: "flex items-center gap-2 min-w-0",
                    Badge { variant: BadgeVariant::Outline, class: "text-[10px]", "PDF" }
                    span { class: "truncate text-foreground/90 font-medium max-w-44", "{file_label}" }
                    if has_unsaved {
                        Badge { variant: BadgeVariant::Secondary, class: "text-[10px] text-primary",
                            "{annotations.read().len()} edits"
                        }
                    }
                }

                if mode() == PdfDisplayMode::Editor {
                    div { class: "flex items-center gap-1",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            disabled: cur_page <= 1,
                            class: "h-7 w-7 p-0",
                            onclick: move |_| current_page.set(cur_page.saturating_sub(1).max(1)),
                            ArrowLeftIcon { size: 13 }
                        }
                        span { class: "text-[11px] font-mono text-muted-foreground px-1",
                            "{cur_page}/{total_pages}"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            disabled: cur_page >= total_pages,
                            class: "h-7 w-7 p-0",
                            onclick: move |_| current_page.set((cur_page + 1).min(total_pages)),
                            ArrowRightIcon { size: 13 }
                        }
                        Separator { orientation: SeparatorOrientation::Vertical, class: "h-4 mx-1" }

                        Button {
                            variant: if tool() == PdfTool::Select { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Xs,
                            title: "Select & Move",
                            class: "h-7 px-2 gap-1",
                            onclick: move |_| tool.set(PdfTool::Select),
                            CursorIcon { size: 13 }
                        }
                        Button {
                            variant: if tool() == PdfTool::Text { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Xs,
                            title: "Add Text",
                            class: "h-7 px-2 gap-1",
                            onclick: move |_| tool.set(PdfTool::Text),
                            TypeIcon { size: 13 }
                            "Text"
                        }
                        Button {
                            variant: if tool() == PdfTool::Highlight { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Xs,
                            title: "Highlight",
                            class: "h-7 px-2 gap-1",
                            onclick: move |_| tool.set(PdfTool::Highlight),
                            "Highlight"
                        }
                        Button {
                            variant: if tool() == PdfTool::Draw { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Xs,
                            title: "Freehand Draw",
                            class: "h-7 px-2 gap-1",
                            onclick: move |_| tool.set(PdfTool::Draw),
                            PencilIcon { size: 13 }
                            "Draw"
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Xs,
                            title: "Add Handwritten or Typed Signature",
                            class: "h-7 px-2.5 gap-1",
                            onclick: move |_| {
                                sig_strokes.set(Vec::new());
                                sig_active_stroke.set(Vec::new());
                                sig_typed.set(String::new());
                                sig_modal_open.set(true);
                            },
                            "Signature"
                        }
                        Separator { orientation: SeparatorOrientation::Vertical, class: "h-4 mx-1" }
                        if selected_ann().is_some() {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Xs,
                                title: "Delete selected annotation",
                                class: "h-7 w-7 p-0 text-destructive hover:bg-destructive/15",
                                onclick: move |_| {
                                    if let Some(sid) = selected_ann() {
                                        annotations.write().retain(|a| a.id != sid);
                                        selected_ann.set(None);
                                    }
                                },
                                TrashIcon { size: 13 }
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            disabled: !has_unsaved,
                            title: "Undo last edit",
                            class: "h-7 px-2 text-[11px]",
                            onclick: move |_| {
                                annotations.write().pop();
                                selected_ann.set(None);
                            },
                            "Undo"
                        }
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Xs,
                            disabled: !has_unsaved,
                            class: "h-7 px-2.5 gap-1 text-[11px]",
                            onclick: move |_| save_pdf_in_place(false),
                            SaveIcon { size: 12 }
                            "Save PDF"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Xs,
                            class: "h-7 px-2 text-[11px]",
                            onclick: move |_| save_pdf_as(true),
                            "Save As"
                        }
                    }
                }

                div { class: "flex items-center gap-1 shrink-0",
                    Button {
                        variant: if mode() == PdfDisplayMode::Reader { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs",
                        onclick: move |_| mode.set(PdfDisplayMode::Reader),
                        "Reader"
                    }
                    Button {
                        variant: if mode() == PdfDisplayMode::Editor { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs",
                        onclick: move |_| mode.set(PdfDisplayMode::Editor),
                        "Edit & Sign"
                    }
                    Button {
                        variant: if mode() == PdfDisplayMode::Text { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs",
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
                        "Text"
                    }
                }
            }

            // Body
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
            } else if mode() == PdfDisplayMode::Editor {
                div { class: "flex-1 min-h-0 overflow-auto bg-muted/20 p-6 flex flex-col items-center gap-3",
                    // Color & font quick bar
                    div { class: "flex items-center gap-3 rounded-xl border border-border/80 bg-card px-3 py-1.5 shadow-sm text-[11px]",
                        span { class: "text-muted-foreground", "Ink:" }
                        for (col, lbl) in [
                            ((0.07, 0.09, 0.15), "Black"),
                            ((0.11, 0.30, 0.85), "Blue"),
                            ((0.86, 0.15, 0.15), "Red"),
                            ((0.06, 0.55, 0.32), "Green"),
                        ] {
                            {
                                let css = rgb_to_css(col);
                                let active = (ink_color().0 - col.0).abs() < 0.02 && (ink_color().2 - col.2).abs() < 0.02;
                                rsx! {
                                    button {
                                        r#type: "button",
                                        title: "{lbl}",
                                        style: "background-color: {css};",
                                        class: if active {
                                            "h-4 w-4 rounded-full ring-2 ring-primary ring-offset-1 ring-offset-background cursor-pointer"
                                        } else {
                                            "h-4 w-4 rounded-full border border-border cursor-pointer"
                                        },
                                        onclick: move |_| ink_color.set(col),
                                    }
                                }
                            }
                        }
                        Separator { orientation: SeparatorOrientation::Vertical, class: "h-4" }
                        span { class: "text-muted-foreground", "Highlight:" }
                        for (hcol, hlbl) in [
                            ((0.98, 0.85, 0.25), "Yellow"),
                            ((0.45, 0.90, 0.55), "Green"),
                            ((0.98, 0.60, 0.78), "Pink"),
                            ((0.45, 0.78, 0.98), "Blue"),
                        ] {
                            {
                                let css = rgb_to_css(hcol);
                                let active = (highlight_color().0 - hcol.0).abs() < 0.02;
                                rsx! {
                                    button {
                                        r#type: "button",
                                        title: "{hlbl}",
                                        style: "background-color: {css};",
                                        class: if active {
                                            "h-4 w-4 rounded-full ring-2 ring-primary ring-offset-1 ring-offset-background cursor-pointer"
                                        } else {
                                            "h-4 w-4 rounded-full border border-border cursor-pointer"
                                        },
                                        onclick: move |_| highlight_color.set(hcol),
                                    }
                                }
                            }
                        }
                        Separator { orientation: SeparatorOrientation::Vertical, class: "h-4" }
                        span { class: "text-muted-foreground", "Text:" }
                        for sz in [12.0_f32, 16.0, 22.0] {
                            Button {
                                variant: if (text_size() - sz).abs() < 0.5 { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                size: ButtonSize::Xs,
                                class: "h-5 px-1.5 text-[10px]",
                                onclick: move |_| text_size.set(sz),
                                "{sz:.0}px"
                            }
                        }
                    }

                    // Page Surface + Interactive SVG Overlay
                    div {
                        style: "width: {display_w}px; height: {display_h}px;",
                        class: "relative shrink-0 rounded-lg border border-border bg-white shadow-2xl overflow-hidden",
                        if let Some(url) = blob_url() {
                            iframe {
                                src: "{url}#page={cur_page}&toolbar=0&navpanes=0&scrollbar=0&view=Fit",
                                class: "absolute inset-0 w-full h-full border-0 pointer-events-none",
                            }
                        }

                        svg {
                            view_box: "0 0 1000 {svg_vh}",
                            class: "absolute inset-0 w-full h-full select-none",
                            style: match tool() {
                                PdfTool::Select => "cursor: default;",
                                PdfTool::Text => "cursor: text;",
                                PdfTool::Highlight | PdfTool::Draw => "cursor: crosshair;",
                            },
                            onmousedown: move |e: MouseEvent| {
                                let el = e.element_coordinates();
                                let nx = (el.x as f32 / display_w).clamp(0.0, 1.0);
                                let ny = (el.y as f32 / display_h).clamp(0.0, 1.0);
                                selected_ann.set(None);
                                match tool() {
                                    PdfTool::Select => {}
                                    PdfTool::Text => {
                                        pending_text_pos.set(Some((nx, ny)));
                                        pending_text_val.set(String::new());
                                    }
                                    PdfTool::Highlight => {
                                        drag.set(PdfDrag::Highlighting {
                                            start: (nx, ny),
                                            curr: (nx, ny),
                                        });
                                    }
                                    PdfTool::Draw => {
                                        drag.set(PdfDrag::Drawing {
                                            points: vec![(nx, ny)],
                                        });
                                    }
                                }
                            },
                            onmousemove: move |e: MouseEvent| {
                                let el = e.element_coordinates();
                                let nx = (el.x as f32 / display_w).clamp(0.0, 1.0);
                                let ny = (el.y as f32 / display_h).clamp(0.0, 1.0);
                                match drag() {
                                    PdfDrag::None => {}
                                    PdfDrag::Moving { id, last_norm } => {
                                        let dx = nx - last_norm.0;
                                        let dy = ny - last_norm.1;
                                        if let Some(ann) = annotations.write().iter_mut().find(|a| a.id == id) {
                                            ann.x = (ann.x + dx).clamp(0.0, 0.95);
                                            ann.y = (ann.y + dy).clamp(0.0, 0.95);
                                        }
                                        drag.set(PdfDrag::Moving { id, last_norm: (nx, ny) });
                                    }
                                    PdfDrag::Highlighting { start, .. } => {
                                        drag.set(PdfDrag::Highlighting { start, curr: (nx, ny) });
                                    }
                                    PdfDrag::Drawing { mut points } => {
                                        if let Some(&last) = points.last() {
                                            let dist = ((nx - last.0).powi(2) + (ny - last.1).powi(2)).sqrt();
                                            if dist > 0.004 {
                                                points.push((nx, ny));
                                                drag.set(PdfDrag::Drawing { points });
                                            }
                                        }
                                    }
                                }
                            },
                            onmouseup: move |_| {
                                match drag() {
                                    PdfDrag::Highlighting { start, curr } => {
                                        let x = start.0.min(curr.0);
                                        let y = start.1.min(curr.1);
                                        let w = (curr.0 - start.0).abs().max(0.03);
                                        let h = (curr.1 - start.1).abs().max(0.018);
                                        let id = next_ann_id();
                                        annotations.write().push(PdfAnnotation {
                                            id: id.clone(),
                                            page: cur_page,
                                            x,
                                            y,
                                            kind: PdfAnnotationKind::Highlight {
                                                width: w,
                                                height: h,
                                                color: highlight_color(),
                                            },
                                        });
                                        selected_ann.set(Some(id));
                                        tool.set(PdfTool::Select);
                                    }
                                    PdfDrag::Drawing { points } if points.len() >= 2 => {
                                        let id = next_ann_id();
                                        annotations.write().push(PdfAnnotation {
                                            id: id.clone(),
                                            page: cur_page,
                                            x: 0.0,
                                            y: 0.0,
                                            kind: PdfAnnotationKind::Freehand {
                                                points,
                                                stroke_width: 2.2,
                                                color: ink_color(),
                                            },
                                        });
                                        selected_ann.set(Some(id));
                                    }
                                    _ => {}
                                }
                                drag.set(PdfDrag::None);
                            },

                            // Existing annotations on current page
                            for ann in page_anns {
                                {
                                    let aid = ann.id.clone();
                                    let is_sel = selected_ann().as_deref() == Some(aid.as_str());
                                    let ax = ann.x * 1000.0;
                                    let ay = ann.y * svg_vh;
                                    rsx! {
                                        g {
                                            key: "{ann.id}",
                                            style: "cursor: move;",
                                            onmousedown: move |e: MouseEvent| {
                                                e.stop_propagation();
                                                let el = e.element_coordinates();
                                                let nx = (el.x as f32 / display_w).clamp(0.0, 1.0);
                                                let ny = (el.y as f32 / display_h).clamp(0.0, 1.0);
                                                selected_ann.set(Some(aid.clone()));
                                                drag.set(PdfDrag::Moving { id: aid.clone(), last_norm: (nx, ny) });
                                            },
                                            match &ann.kind {
                                                PdfAnnotationKind::Highlight { width, height, color } => {
                                                    let rw = width * 1000.0;
                                                    let rh = height * svg_vh;
                                                    let css = rgb_to_css(*color);
                                                    rsx! {
                                                        rect {
                                                            x: "{ax}",
                                                            y: "{ay}",
                                                            width: "{rw}",
                                                            height: "{rh}",
                                                            fill: "{css}",
                                                            opacity: "0.38",
                                                            stroke: if is_sel { "#0d99ff" } else { "none" },
                                                            stroke_width: "2",
                                                        }
                                                    }
                                                }
                                                PdfAnnotationKind::Text { text, font_size, color } => {
                                                    let css = rgb_to_css(*color);
                                                    let fs = font_size * (1000.0 / page_w.max(1.0));
                                                    rsx! {
                                                        g {
                                                            if is_sel {
                                                                rect {
                                                                    x: "{ax - 4.0}",
                                                                    y: "{ay - 2.0}",
                                                                    width: "{(text.len() as f32 * fs * 0.6).max(40.0)}",
                                                                    height: "{fs * 1.4}",
                                                                    fill: "none",
                                                                    stroke: "#0d99ff",
                                                                    stroke_width: "1.5",
                                                                    stroke_dasharray: "4 2",
                                                                }
                                                            }
                                                            text {
                                                                x: "{ax}",
                                                                y: "{ay + fs}",
                                                                font_size: "{fs}",
                                                                fill: "{css}",
                                                                font_family: "sans-serif",
                                                                "{text}"
                                                            }
                                                        }
                                                    }
                                                }
                                                PdfAnnotationKind::Freehand { points, stroke_width, color } => {
                                                    let css = rgb_to_css(*color);
                                                    let d = if points.is_empty() {
                                                        String::new()
                                                    } else {
                                                        let mut s = format!("M {:.1} {:.1}", points[0].0 * 1000.0, points[0].1 * svg_vh);
                                                        for &(px, py) in &points[1..] {
                                                            s.push_str(&format!(" L {:.1} {:.1}", px * 1000.0, py * svg_vh));
                                                        }
                                                        s
                                                    };
                                                    rsx! {
                                                        path {
                                                            d: "{d}",
                                                            fill: "none",
                                                            stroke: if is_sel { "#0d99ff".to_string() } else { css },
                                                            stroke_width: "{stroke_width * 1.6}",
                                                            stroke_linecap: "round",
                                                            stroke_linejoin: "round",
                                                        }
                                                    }
                                                }
                                                PdfAnnotationKind::Signature { strokes, typed, width, height, color } => {
                                                    let bw = width * 1000.0;
                                                    let bh = height * svg_vh;
                                                    let css = rgb_to_css(*color);
                                                    rsx! {
                                                        g {
                                                            rect {
                                                                x: "{ax}",
                                                                y: "{ay}",
                                                                width: "{bw}",
                                                                height: "{bh}",
                                                                fill: "transparent",
                                                                stroke: if is_sel { "#0d99ff" } else { "rgba(13,153,255,0.25)" },
                                                                stroke_width: "1.5",
                                                                stroke_dasharray: if is_sel { "none" } else { "4 3" },
                                                            }
                                                            for stroke in strokes {
                                                                {
                                                                    let sd = if stroke.is_empty() {
                                                                        String::new()
                                                                    } else {
                                                                        let mut s = format!("M {:.1} {:.1}", ax + stroke[0].0 * bw, ay + stroke[0].1 * bh);
                                                                        for &(sx, sy) in &stroke[1..] {
                                                                            s.push_str(&format!(" L {:.1} {:.1}", ax + sx * bw, ay + sy * bh));
                                                                        }
                                                                        s
                                                                    };
                                                                    rsx! {
                                                                        path {
                                                                            d: "{sd}",
                                                                            fill: "none",
                                                                            stroke: "{css}",
                                                                            stroke_width: "3",
                                                                            stroke_linecap: "round",
                                                                            stroke_linejoin: "round",
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            if let Some(sig_txt) = typed {
                                                                text {
                                                                    x: "{ax + 8.0}",
                                                                    y: "{ay + bh * 0.68}",
                                                                    font_size: "{(bh * 0.55).clamp(18.0, 48.0)}",
                                                                    font_style: "italic",
                                                                    font_family: "Georgia, serif",
                                                                    fill: "{css}",
                                                                    "{sig_txt}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Active drag preview
                            match drag() {
                                PdfDrag::Highlighting { start, curr } => {
                                    let x = start.0.min(curr.0) * 1000.0;
                                    let y = start.1.min(curr.1) * svg_vh;
                                    let w = (curr.0 - start.0).abs() * 1000.0;
                                    let h = (curr.1 - start.1).abs() * svg_vh;
                                    let css = rgb_to_css(highlight_color());
                                    rsx! {
                                        rect { x: "{x}", y: "{y}", width: "{w}", height: "{h}", fill: "{css}", opacity: "0.38", pointer_events: "none" }
                                    }
                                }
                                PdfDrag::Drawing { points } if points.len() >= 2 => {
                                    let css = rgb_to_css(ink_color());
                                    let mut d = format!("M {:.1} {:.1}", points[0].0 * 1000.0, points[0].1 * svg_vh);
                                    for &(px, py) in &points[1..] {
                                        d.push_str(&format!(" L {:.1} {:.1}", px * 1000.0, py * svg_vh));
                                    }
                                    rsx! {
                                        path { d: "{d}", fill: "none", stroke: "{css}", stroke_width: "3.2", stroke_linecap: "round", stroke_linejoin: "round", pointer_events: "none" }
                                    }
                                }
                                _ => rsx! {},
                            }
                        }

                        // Inline text input popup
                        if let Some((tx, ty)) = pending_text_pos() {
                            div {
                                style: "left: {tx * display_w}px; top: {ty * display_h}px;",
                                class: "absolute z-30 flex items-center gap-1 rounded-lg border border-primary bg-popover p-1 shadow-xl",
                                Input {
                                    size: InputSize::Sm,
                                    variant: InputVariant::Ghost,
                                    placeholder: "Type text...",
                                    onmounted: move |evt: MountedEvent| {
                                        spawn(async move {
                                            let _ = evt.set_focus(true).await;
                                        });
                                    },
                                    class: "h-7 w-44 px-1.5 text-xs",
                                    value: pending_text_val(),
                                    on_value_change: move |v| pending_text_val.set(v),
                                    onkeydown: move |e: KeyboardEvent| {
                                        if e.key() == Key::Enter {
                                            let val = pending_text_val().trim().to_string();
                                            if !val.is_empty() {
                                                let id = next_ann_id();
                                                annotations.write().push(PdfAnnotation {
                                                    id: id.clone(),
                                                    page: cur_page,
                                                    x: tx,
                                                    y: ty,
                                                    kind: PdfAnnotationKind::Text {
                                                        text: val,
                                                        font_size: text_size(),
                                                        color: ink_color(),
                                                    },
                                                });
                                                selected_ann.set(Some(id));
                                            }
                                            pending_text_pos.set(None);
                                            tool.set(PdfTool::Select);
                                        } else if e.key() == Key::Escape {
                                            pending_text_pos.set(None);
                                        }
                                    },
                                }
                                Button {
                                    variant: ButtonVariant::Primary,
                                    size: ButtonSize::Xs,
                                    class: "h-7 px-2 text-xs",
                                    onclick: move |_| {
                                        let val = pending_text_val().trim().to_string();
                                        if !val.is_empty() {
                                            let id = next_ann_id();
                                            annotations.write().push(PdfAnnotation {
                                                id: id.clone(),
                                                page: cur_page,
                                                x: tx,
                                                y: ty,
                                                kind: PdfAnnotationKind::Text {
                                                    text: val,
                                                    font_size: text_size(),
                                                    color: ink_color(),
                                                },
                                            });
                                            selected_ann.set(Some(id));
                                        }
                                        pending_text_pos.set(None);
                                        tool.set(PdfTool::Select);
                                    },
                                    "Add"
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "flex-1 min-h-0 overflow-y-auto px-10 py-8",
                    div { class: "max-w-3xl mx-auto whitespace-pre-wrap text-sm leading-relaxed text-foreground",
                        "{extracted_text().unwrap_or_default()}"
                    }
                }
            }

            // Signature Pad Modal
            if sig_modal_open() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-xs",
                    onclick: move |_| sig_modal_open.set(false),
                    div {
                        class: "w-[440px] rounded-xl border border-border bg-popover p-4 shadow-2xl space-y-3 text-xs",
                        onclick: move |e: MouseEvent| e.stop_propagation(),
                        div { class: "flex items-center justify-between",
                            span { class: "text-sm font-semibold text-foreground", "Add Signature to Page {cur_page}" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Xs,
                                class: "h-6 w-6 p-0",
                                onclick: move |_| sig_modal_open.set(false),
                                CloseIcon { size: 14 }
                            }
                        }

                        Tabs {
                            value: Some(sig_tab()),
                            on_value_change: move |v| sig_tab.set(v),
                            TabsList { class: "h-8 w-full grid grid-cols-2",
                                TabsTrigger { value: "draw".to_string(), class: "text-xs", "Draw Signature" }
                                TabsTrigger { value: "type".to_string(), class: "text-xs", "Type Signature" }
                            }
                            TabsContent { value: "draw".to_string(), class: "pt-2 space-y-2",
                                div { class: "relative h-40 w-full rounded-lg border border-border bg-white overflow-hidden",
                                    svg {
                                        view_box: "0 0 400 160",
                                        class: "w-full h-full cursor-crosshair select-none",
                                        onmousedown: move |e: MouseEvent| {
                                            let el = e.element_coordinates();
                                            let nx = (el.x as f32 / 400.0).clamp(0.0, 1.0);
                                            let ny = (el.y as f32 / 160.0).clamp(0.0, 1.0);
                                            sig_drawing.set(true);
                                            sig_active_stroke.set(vec![(nx, ny)]);
                                        },
                                        onmousemove: move |e: MouseEvent| {
                                            if !sig_drawing() {
                                                return;
                                            }
                                            let el = e.element_coordinates();
                                            let nx = (el.x as f32 / 400.0).clamp(0.0, 1.0);
                                            let ny = (el.y as f32 / 160.0).clamp(0.0, 1.0);
                                            sig_active_stroke.write().push((nx, ny));
                                        },
                                        onmouseup: move |_| {
                                            if sig_drawing() {
                                                sig_drawing.set(false);
                                                let s = sig_active_stroke();
                                                if s.len() >= 2 {
                                                    sig_strokes.write().push(s);
                                                }
                                                sig_active_stroke.set(Vec::new());
                                            }
                                        },
                                        line { x1: "24", y1: "128", x2: "376", y2: "128", stroke: "#e5e7eb", stroke_width: "1", stroke_dasharray: "4 3" }
                                        for st in sig_strokes() {
                                            {
                                                let d = if st.is_empty() {
                                                    String::new()
                                                } else {
                                                    let mut s = format!("M {:.1} {:.1}", st[0].0 * 400.0, st[0].1 * 160.0);
                                                    for &(px, py) in &st[1..] {
                                                        s.push_str(&format!(" L {:.1} {:.1}", px * 400.0, py * 160.0));
                                                    }
                                                    s
                                                };
                                                let css = rgb_to_css(ink_color());
                                                rsx! {
                                                    path { d: "{d}", fill: "none", stroke: "{css}", stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round" }
                                                }
                                            }
                                        }
                                        if sig_active_stroke().len() >= 2 {
                                            {
                                                let st = sig_active_stroke();
                                                let mut d = format!("M {:.1} {:.1}", st[0].0 * 400.0, st[0].1 * 160.0);
                                                for &(px, py) in &st[1..] {
                                                    d.push_str(&format!(" L {:.1} {:.1}", px * 400.0, py * 160.0));
                                                }
                                                let css = rgb_to_css(ink_color());
                                                rsx! {
                                                    path { d: "{d}", fill: "none", stroke: "{css}", stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round" }
                                                }
                                            }
                                        }
                                    }
                                }
                                div { class: "flex justify-end",
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Xs,
                                        onclick: move |_| {
                                            sig_strokes.set(Vec::new());
                                            sig_active_stroke.set(Vec::new());
                                        },
                                        "Clear Pad"
                                    }
                                }
                            }
                            TabsContent { value: "type".to_string(), class: "pt-2 space-y-2",
                                Input {
                                    value: sig_typed(),
                                    placeholder: "Type your full name...",
                                    class: "h-9 text-sm",
                                    on_value_change: move |v| sig_typed.set(v),
                                }
                                div { class: "h-24 rounded-lg border border-border bg-white flex items-center justify-center px-4",
                                    span {
                                        style: "font-family: Georgia, serif; font-style: italic; font-size: 28px; color: {rgb_to_css(ink_color())};",
                                        if sig_typed().trim().is_empty() { "Signature Preview" } else { "{sig_typed()}" }
                                    }
                                }
                            }
                        }

                        div { class: "flex items-center justify-end gap-2 pt-1",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                class: "h-8 px-3 text-xs",
                                onclick: move |_| sig_modal_open.set(false),
                                "Cancel"
                            }
                            Button {
                                variant: ButtonVariant::Primary,
                                size: ButtonSize::Sm,
                                class: "h-8 px-3 text-xs",
                                onclick: move |_| {
                                    let is_draw = sig_tab() == "draw";
                                    let strokes = if is_draw { sig_strokes() } else { Vec::new() };
                                    let typed = if !is_draw {
                                        let t = sig_typed().trim().to_string();
                                        if t.is_empty() { None } else { Some(t) }
                                    } else {
                                        None
                                    };
                                    if strokes.is_empty() && typed.is_none() {
                                        return;
                                    }
                                    let id = next_ann_id();
                                    annotations.write().push(PdfAnnotation {
                                        id: id.clone(),
                                        page: cur_page,
                                        x: 0.35,
                                        y: 0.72,
                                        kind: PdfAnnotationKind::Signature {
                                            strokes,
                                            typed,
                                            width: 0.28,
                                            height: 0.08,
                                            color: ink_color(),
                                        },
                                    });
                                    selected_ann.set(Some(id));
                                    sig_modal_open.set(false);
                                    tool.set(PdfTool::Select);
                                },
                                "Place on PDF"
                            }
                        }
                    }
                }
            }
        }
    }
}
