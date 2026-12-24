use std::path::PathBuf;

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;
use mindvault_core::{
    edge_svg_path, ArrowKind, CanvasDocument, CanvasEdge, CanvasNode, CanvasNodeKind, DocumentKind,
    EdgeStyle, Rect, Vec2, VectorShape,
};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::icons::{ArrowLeftIcon, PlusIcon, SaveIcon};

use crate::state::{ActivePage, WorkspaceState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CanvasTool {
    Select,
    Pan,
    Rect,
    RoundedRect,
    Ellipse,
    Diamond,
    Text,
    Line,
    Arrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeHandle {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
}

#[derive(Debug, Clone, PartialEq)]
enum DragAction {
    None,
    Panning {
        last_client: Vec2,
    },
    MovingNode {
        node_id: String,
        last_client: Vec2,
    },
    ResizingNode {
        node_id: String,
        handle: ResizeHandle,
        last_client: Vec2,
    },
    CreatingShape {
        tool: CanvasTool,
        start_world: Vec2,
        curr_world: Vec2,
        start_client: Vec2,
    },
    DrawingConnector {
        arrow_kind: ArrowKind,
        from_node: Option<String>,
        start_world: Vec2,
        curr_world: Vec2,
        start_client: Vec2,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum RightClickSheet {
    Node { id: String, x: f64, y: f64 },
    Edge { id: String, x: f64, y: f64 },
    Canvas { x: f64, y: f64 },
}

const SWATCH_COLORS: [&str; 8] = [
    "#ffffff", "#18181b", "#6366f1", "#0ea5e9", "#10b981", "#f59e0b", "#f43f5e", "#a855f7",
];

fn next_id(prefix: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{nanos:x}")
}

fn wrap_svg_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let limit = max_chars.max(6);
    for raw_line in text.lines() {
        if raw_line.trim().is_empty() {
            lines.push(String::new());
            if lines.len() >= max_lines {
                break;
            }
            continue;
        }
        let mut current = String::new();
        for word in raw_line.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.len() + 1 + word.len() <= limit {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(std::mem::take(&mut current));
                if lines.len() >= max_lines {
                    break;
                }
                current.push_str(word);
            }
        }
        if lines.len() >= max_lines {
            break;
        }
        if !current.is_empty() {
            lines.push(current);
        }
        if lines.len() >= max_lines {
            break;
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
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

fn pick_image_data_uri() -> Option<String> {
    let path = rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "svg"])
        .pick_file()?;
    let bytes = std::fs::read(&path).ok()?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        _ => "image/png",
    };
    Some(format!("data:{mime};base64,{}", encode_base64(&bytes)))
}

fn shape_from_tool(tool: CanvasTool) -> Option<(CanvasNodeKind, f64, f64)> {
    match tool {
        CanvasTool::Rect => Some((
            CanvasNodeKind::Shape {
                shape: VectorShape::Rectangle,
                label: String::new(),
            },
            180.0,
            110.0,
        )),
        CanvasTool::RoundedRect => Some((
            CanvasNodeKind::Shape {
                shape: VectorShape::RoundedRect,
                label: String::new(),
            },
            200.0,
            120.0,
        )),
        CanvasTool::Ellipse => Some((
            CanvasNodeKind::Shape {
                shape: VectorShape::Ellipse,
                label: String::new(),
            },
            140.0,
            140.0,
        )),
        CanvasTool::Diamond => Some((
            CanvasNodeKind::Shape {
                shape: VectorShape::Diamond,
                label: String::new(),
            },
            160.0,
            120.0,
        )),
        CanvasTool::Text => Some((
            CanvasNodeKind::Text {
                text: "Text".to_string(),
            },
            160.0,
            40.0,
        )),
        _ => None,
    }
}

/// Compute Figma-style smart alignment guide lines for the currently dragged node.
fn compute_snap_guides(doc: &CanvasDocument, active_id: &str) -> (Option<f64>, Option<f64>) {
    let Some(active) = doc.node_by_id(active_id) else {
        return (None, None);
    };
    let acx = active.x + active.width * 0.5;
    let acy = active.y + active.height * 0.5;
    let ax2 = active.x + active.width;
    let ay2 = active.y + active.height;

    let mut snap_x = None;
    let mut snap_y = None;
    let tol = 4.0;

    for other in &doc.nodes {
        if other.id == active_id {
            continue;
        }
        let ocx = other.x + other.width * 0.5;
        let ocy = other.y + other.height * 0.5;
        let ox2 = other.x + other.width;
        let oy2 = other.y + other.height;

        if snap_x.is_none() {
            for candidate in [other.x, ocx, ox2] {
                if (active.x - candidate).abs() < tol
                    || (acx - candidate).abs() < tol
                    || (ax2 - candidate).abs() < tol
                {
                    snap_x = Some(candidate);
                    break;
                }
            }
        }
        if snap_y.is_none() {
            for candidate in [other.y, ocy, oy2] {
                if (active.y - candidate).abs() < tol
                    || (acy - candidate).abs() < tol
                    || (ay2 - candidate).abs() < tol
                {
                    snap_y = Some(candidate);
                    break;
                }
            }
        }
        if snap_x.is_some() && snap_y.is_some() {
            break;
        }
    }
    (snap_x, snap_y)
}

#[component]
fn ToolIcon(tool: CanvasTool) -> Element {
    match tool {
        CanvasTool::Select => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M4 4l7 17 2.5-6.5L20 12 4 4z" }
            }
        },
        CanvasTool::Pan => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M18 11V6a2 2 0 0 0-4 0v4" }
                path { d: "M14 10V4a2 2 0 0 0-4 0v6" }
                path { d: "M10 10.5V6a2 2 0 0 0-4 0v8" }
                path { d: "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-5.9-2.4L3.3 16.5a2 2 0 0 1 2.8-2.8L8 15" }
            }
        },
        CanvasTool::Rect => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                rect { x: "4", y: "5", width: "16", height: "14", rx: "1.5" }
            }
        },
        CanvasTool::RoundedRect => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                rect { x: "3", y: "6", width: "18", height: "12", rx: "6" }
            }
        },
        CanvasTool::Ellipse => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                circle { cx: "12", cy: "12", r: "8" }
            }
        },
        CanvasTool::Diamond => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linejoin: "round",
                polygon { points: "12,3 21,12 12,21 3,12" }
            }
        },
        CanvasTool::Text => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round",
                path { d: "M4 6h16" }
                path { d: "M12 6v13" }
                path { d: "M9 19h6" }
            }
        },
        CanvasTool::Line => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round",
                line { x1: "5", y1: "19", x2: "19", y2: "5" }
            }
        },
        CanvasTool::Arrow => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "5", y1: "19", x2: "19", y2: "5" }
                polyline { points: "9 5 19 5 19 15" }
            }
        },
    }
}

/// Vector Design Canvas page with Figma-style bottom dock and right-click property sheet.
#[component]
pub fn CanvasView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let active_path = (state.active_note_path)();
    let active_kind = (state.active_doc_kind)();
    let source_text = (state.active_note_content)();
    let dark = (state.dark_mode)();
    let gpu = (state.hardware_acceleration)();

    let is_canvas_file = active_path.is_some() && active_kind == DocumentKind::Canvas;

    let mut loaded_path = use_signal(|| Option::<PathBuf>::None);
    let mut doc = use_signal(|| {
        if is_canvas_file {
            CanvasDocument::from_json(&source_text)
        } else {
            CanvasDocument::default()
        }
    });
    let mut pan = use_signal(|| Vec2::new(80.0, 60.0));
    let mut zoom = use_signal(|| 1.0_f64);
    let mut tool = use_signal(|| CanvasTool::Select);
    let mut space_panning = use_signal(|| false);
    let mut selected_node = use_signal(|| Option::<String>::None);
    let mut selected_edge = use_signal(|| Option::<String>::None);
    let mut editing_node = use_signal(|| Option::<String>::None);
    let mut editing_text = use_signal(String::new);
    let mut drag_action = use_signal(|| DragAction::None);
    let mut right_sheet = use_signal(|| Option::<RightClickSheet>::None);
    let mut dock_menu = use_signal(|| Option::<&'static str>::None);
    let mut canvas_title_draft = use_signal(String::new);
    let mut last_move_tool = use_signal(|| CanvasTool::Select);
    let mut last_shape_tool = use_signal(|| CanvasTool::Rect);
    let mut last_conn_tool = use_signal(|| CanvasTool::Arrow);

    if is_canvas_file && loaded_path() != active_path {
        loaded_path.set(active_path.clone());
        let stem = active_path
            .as_ref()
            .and_then(|p| p.file_stem().or_else(|| p.file_name()))
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();
        canvas_title_draft.set(stem);
        doc.set(CanvasDocument::from_json(&source_text));
        selected_node.set(None);
        selected_edge.set(None);
        editing_node.set(None);
        right_sheet.set(None);
        drag_action.set(DragAction::None);
    }

    let mut sync_to_state = move || {
        if is_canvas_file {
            let json = doc.read().to_json();
            state.active_note_content.set(json);
            state.is_dirty.set(true);
        }
    };

    let current_pan = pan();
    let current_zoom = zoom();
    let current_tool = tool();
    let is_space_pan = space_panning();
    let current_sel_node = selected_node();
    let current_sel_edge = selected_edge();
    let current_editing = editing_node();
    let current_drag = drag_action();
    let current_sheet = right_sheet();

    let viewport_rect = Rect::new(
        -current_pan.x / current_zoom - 300.0,
        -current_pan.y / current_zoom - 300.0,
        2600.0 / current_zoom + 600.0,
        1800.0 / current_zoom + 600.0,
    );

    let doc_read = doc.read();
    let visible_nodes: Vec<CanvasNode> = doc_read
        .visible_nodes(viewport_rect)
        .into_iter()
        .cloned()
        .collect();
    let rendered_edges: Vec<(CanvasEdge, String, Vec2)> = doc_read
        .edges
        .iter()
        .filter_map(|e| edge_svg_path(&doc_read, e).map(|(p, m)| (e.clone(), p, m)))
        .collect();
    let editing_node_data = current_editing
        .as_deref()
        .and_then(|id| doc_read.node_by_id(id))
        .cloned();
    let sheet_node_data = match &current_sheet {
        Some(RightClickSheet::Node { id, .. }) => doc_read.node_by_id(id).cloned(),
        _ => None,
    };
    let sheet_edge_data = match &current_sheet {
        Some(RightClickSheet::Edge { id, .. }) => {
            doc_read.edges.iter().find(|e| e.id == *id).cloned()
        }
        _ => None,
    };
    let (guide_x, guide_y) = match &current_drag {
        DragAction::MovingNode { node_id, .. } | DragAction::ResizingNode { node_id, .. } => {
            compute_snap_guides(&doc_read, node_id)
        }
        _ => (None, None),
    };
    let canvas_bg = doc_read.background_color.clone().unwrap_or_else(|| {
        if dark {
            "#111318".to_string()
        } else {
            "#f1f5f9".to_string()
        }
    });
    let show_grid = doc_read.show_grid;
    let total_nodes = doc_read.nodes.len();
    let total_edges = doc_read.edges.len();
    drop(doc_read);

    let grid_step = (24.0 * current_zoom).max(8.0);
    let grid_dot_color = if dark { "#262933" } else { "#cbd5e1" };
    let default_edge_stroke = if dark { "#94a3b8" } else { "#475569" };
    let figma_blue = "#0d99ff";
    let figma_guide = "#f43f5e";
    let sub_text_color = if dark { "#a1a1aa" } else { "#52525b" };
    let svg_layer_cls = if gpu {
        "w-full h-full block gpu-layer"
    } else {
        "w-full h-full block"
    };
    let zoom_pct = (current_zoom * 100.0).round() as i32;
    let canvas_title = if is_canvas_file {
        active_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Canvas")
            .to_string()
    } else {
        "Untitled.canvas".to_string()
    };

    let svg_cursor = if is_space_pan || current_tool == CanvasTool::Pan {
        "cursor: grab;"
    } else if current_tool == CanvasTool::Select {
        "cursor: default;"
    } else {
        "cursor: crosshair;"
    };

    rsx! {
        div {
            class: "flex-1 flex flex-col min-h-0 overflow-hidden bg-background select-none outline-none",
            tabindex: 0,
            onkeydown: move |e: KeyboardEvent| {
                if editing_node().is_some() {
                    if e.key() == Key::Escape {
                        editing_node.set(None);
                    }
                    return;
                }
                let ctrl = e.modifiers().ctrl();
                match e.key() {
                    Key::Character(ref ch) if ch == " " => {
                        e.prevent_default();
                        space_panning.set(true);
                    }
                    Key::Character(ref ch) if ctrl && ch.eq_ignore_ascii_case("d") => {
                        e.prevent_default();
                        if let Some(sid) = selected_node() {
                            let mut cloned = doc.read().node_by_id(&sid).cloned();
                            if let Some(mut node) = cloned.take() {
                                let new_id = next_id("node");
                                node.id = new_id.clone();
                                node.x += 24.0;
                                node.y += 24.0;
                                doc.write().nodes.push(node);
                                selected_node.set(Some(new_id));
                                sync_to_state();
                            }
                        }
                    }
                    Key::Character(ref ch) if ch == "]" => {
                        if let Some(sid) = selected_node() {
                            let mut d = doc.write();
                            if let Some(pos) = d.nodes.iter().position(|n| n.id == sid) {
                                if pos + 1 < d.nodes.len() {
                                    d.nodes.swap(pos, pos + 1);
                                }
                            }
                            drop(d);
                            sync_to_state();
                        }
                    }
                    Key::Character(ref ch) if ch == "[" => {
                        if let Some(sid) = selected_node() {
                            let mut d = doc.write();
                            if let Some(pos) = d.nodes.iter().position(|n| n.id == sid) {
                                if pos > 0 {
                                    d.nodes.swap(pos, pos - 1);
                                }
                            }
                            drop(d);
                            sync_to_state();
                        }
                    }
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("v") => tool.set(CanvasTool::Select),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("h") => tool.set(CanvasTool::Pan),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("r") => tool.set(CanvasTool::Rect),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("o") => tool.set(CanvasTool::Ellipse),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("t") => tool.set(CanvasTool::Text),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("l") => tool.set(CanvasTool::Line),
                    Key::Character(ref ch) if !ctrl && ch.eq_ignore_ascii_case("a") => tool.set(CanvasTool::Arrow),
                    Key::Escape => {
                        right_sheet.set(None);
                        dock_menu.set(None);
                        selected_node.set(None);
                        selected_edge.set(None);
                        drag_action.set(DragAction::None);
                        tool.set(CanvasTool::Select);
                    }
                    Key::Delete | Key::Backspace => {
                        if let Some(node_id) = selected_node() {
                            let mut d = doc.write();
                            d.nodes.retain(|n| n.id != node_id);
                            d.edges.retain(|ed| ed.from_node != node_id && ed.to_node != node_id);
                            drop(d);
                            selected_node.set(None);
                            right_sheet.set(None);
                            sync_to_state();
                        } else if let Some(edge_id) = selected_edge() {
                            doc.write().edges.retain(|ed| ed.id != edge_id);
                            selected_edge.set(None);
                            right_sheet.set(None);
                            sync_to_state();
                        }
                    }
                    _ => {}
                }
            },
            onkeyup: move |e: KeyboardEvent| {
                if let Key::Character(ref ch) = e.key() {
                    if ch == " " {
                        space_panning.set(false);
                    }
                }
            },

            // Minimal Top Header
            div { class: "h-9 shrink-0 border-b border-border bg-sidebar/95 px-3 flex items-center justify-between gap-2",
                div { class: "flex items-center gap-2 min-w-0",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs gap-1",
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        ArrowLeftIcon { size: 13 }
                        "Notes"
                    }
                    div { class: "h-4 w-px bg-border" }
                    if is_canvas_file {
                        input {
                            r#type: "text",
                            title: "Edit title to rename canvas file",
                            class: "min-w-28 max-w-48 rounded px-1.5 py-0.5 bg-transparent hover:bg-muted/60 focus:bg-muted/80 focus:ring-1 focus:ring-primary text-xs font-medium text-foreground outline-none truncate",
                            value: "{canvas_title_draft}",
                            oninput: move |e| {
                                let val = e.value();
                                canvas_title_draft.set(val.clone());
                                state.rename_active_document(val, false);
                                loaded_path.set((state.active_note_path)());
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    state.rename_active_document(canvas_title_draft(), true);
                                    loaded_path.set((state.active_note_path)());
                                }
                            },
                            onblur: move |_| {
                                state.rename_active_document(canvas_title_draft(), true);
                                loaded_path.set(None);
                            },
                        }
                    } else {
                        span { class: "text-xs font-medium text-foreground truncate max-w-44",
                            "{canvas_title}"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs gap-1",
                        onclick: move |_| {
                            state.create_untitled_canvas();
                        },
                        PlusIcon { size: 12 }
                        "New"
                    }
                }

                div { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 w-7 p-0 text-xs",
                        onclick: move |_| zoom.set((zoom() - 0.15).clamp(0.25, 4.0)),
                        "-"
                    }
                    span { class: "w-10 text-center text-[11px] font-mono text-muted-foreground",
                        "{zoom_pct}%"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 w-7 p-0 text-xs",
                        onclick: move |_| zoom.set((zoom() + 0.15).clamp(0.25, 4.0)),
                        "+"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 px-2 text-xs",
                        onclick: move |_| {
                            pan.set(Vec2::new(80.0, 60.0));
                            zoom.set(1.0);
                        },
                        "100%"
                    }
                    div { class: "h-4 w-px bg-border mx-0.5" }
                    if is_canvas_file {
                        Button {
                            variant: if (state.is_dirty)() { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                            size: ButtonSize::Sm,
                            class: "h-7 px-2.5 text-xs gap-1",
                            onclick: move |_| state.save_active_note(),
                            SaveIcon { size: 12 }
                            "Save"
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            class: "h-7 px-2.5 text-xs gap-1",
                            onclick: move |_| {
                                state.create_untitled_canvas();
                            },
                            SaveIcon { size: 12 }
                            "Create File"
                        }
                    }
                }
            }

            // Full-Bleed Infinite Vector Artboard
            div {
                class: "relative flex-1 min-w-0 min-h-0 overflow-hidden",
                style: "background-color: {canvas_bg};",

                svg {
                    class: "{svg_layer_cls}",
                    style: "{svg_cursor}",
                    onmousemove: move |e: MouseEvent| {
                        let c = e.client_coordinates();
                        let curr = Vec2::new(c.x, c.y);
                        let z = zoom().max(0.25);
                        match drag_action() {
                            DragAction::None => {}
                            DragAction::Panning { last_client } => {
                                let p = pan();
                                pan.set(Vec2::new(
                                    p.x + (curr.x - last_client.x),
                                    p.y + (curr.y - last_client.y),
                                ));
                                drag_action.set(DragAction::Panning { last_client: curr });
                            }
                            DragAction::MovingNode { node_id, last_client } => {
                                let dx = (curr.x - last_client.x) / z;
                                let dy = (curr.y - last_client.y) / z;
                                if let Some(node) = doc.write().node_by_id_mut(&node_id) {
                                    node.x += dx;
                                    node.y += dy;
                                }
                                drag_action.set(DragAction::MovingNode {
                                    node_id,
                                    last_client: curr,
                                });
                            }
                            DragAction::ResizingNode { node_id, handle, last_client } => {
                                let dx = (curr.x - last_client.x) / z;
                                let dy = (curr.y - last_client.y) / z;
                                if let Some(node) = doc.write().node_by_id_mut(&node_id) {
                                    match handle {
                                        ResizeHandle::E => {
                                            node.width = (node.width + dx).max(24.0);
                                        }
                                        ResizeHandle::W => {
                                            let nw = (node.width - dx).max(24.0);
                                            node.x += node.width - nw;
                                            node.width = nw;
                                        }
                                        ResizeHandle::S => {
                                            node.height = (node.height + dy).max(20.0);
                                        }
                                        ResizeHandle::N => {
                                            let nh = (node.height - dy).max(20.0);
                                            node.y += node.height - nh;
                                            node.height = nh;
                                        }
                                        ResizeHandle::Se => {
                                            node.width = (node.width + dx).max(24.0);
                                            node.height = (node.height + dy).max(20.0);
                                        }
                                        ResizeHandle::Sw => {
                                            let nw = (node.width - dx).max(24.0);
                                            node.x += node.width - nw;
                                            node.width = nw;
                                            node.height = (node.height + dy).max(20.0);
                                        }
                                        ResizeHandle::Ne => {
                                            node.width = (node.width + dx).max(24.0);
                                            let nh = (node.height - dy).max(20.0);
                                            node.y += node.height - nh;
                                            node.height = nh;
                                        }
                                        ResizeHandle::Nw => {
                                            let nw = (node.width - dx).max(24.0);
                                            let nh = (node.height - dy).max(20.0);
                                            node.x += node.width - nw;
                                            node.y += node.height - nh;
                                            node.width = nw;
                                            node.height = nh;
                                        }
                                    }
                                }
                                drag_action.set(DragAction::ResizingNode {
                                    node_id,
                                    handle,
                                    last_client: curr,
                                });
                            }
                            DragAction::CreatingShape { tool: t, start_world, start_client, .. } => {
                                let curr_world = Vec2::new(
                                    start_world.x + (curr.x - start_client.x) / z,
                                    start_world.y + (curr.y - start_client.y) / z,
                                );
                                drag_action.set(DragAction::CreatingShape {
                                    tool: t,
                                    start_world,
                                    curr_world,
                                    start_client,
                                });
                            }
                            DragAction::DrawingConnector { arrow_kind, from_node, start_world, start_client, .. } => {
                                let curr_world = Vec2::new(
                                    start_world.x + (curr.x - start_client.x) / z,
                                    start_world.y + (curr.y - start_client.y) / z,
                                );
                                drag_action.set(DragAction::DrawingConnector {
                                    arrow_kind,
                                    from_node,
                                    start_world,
                                    curr_world,
                                    start_client,
                                });
                            }
                        }
                    },
                    onmouseup: move |_| {
                        match drag_action() {
                            DragAction::MovingNode { .. } | DragAction::ResizingNode { .. } => {
                                sync_to_state();
                            }
                            DragAction::CreatingShape { tool: t, start_world, curr_world, .. } => {
                                if let Some((kind, def_w, def_h)) = shape_from_tool(t) {
                                    let raw_w = (curr_world.x - start_world.x).abs();
                                    let raw_h = (curr_world.y - start_world.y).abs();
                                    let (x, y, w, h) = if raw_w < 8.0 && raw_h < 8.0 {
                                        (start_world.x, start_world.y, def_w, def_h)
                                    } else {
                                        (
                                            start_world.x.min(curr_world.x),
                                            start_world.y.min(curr_world.y),
                                            raw_w.max(24.0),
                                            raw_h.max(20.0),
                                        )
                                    };
                                    let id = next_id("node");
                                    doc.write().nodes.push(CanvasNode::new(id.clone(), kind, x, y, w, h));
                                    selected_node.set(Some(id));
                                    selected_edge.set(None);
                                    tool.set(CanvasTool::Select);
                                    sync_to_state();
                                }
                            }
                            DragAction::DrawingConnector {
                                arrow_kind,
                                from_node,
                                start_world,
                                curr_world,
                                ..
                            } if start_world.distance(curr_world) >= 8.0 => {
                                let mut d = doc.write();
                                let to_node_id = d.hit_test_node(curr_world).map(|n| n.id.clone());
                                let edge = if let (Some(fid), Some(tid)) = (from_node, to_node_id) {
                                    if fid != tid {
                                        let sides = d
                                            .node_by_id(&fid)
                                            .zip(d.node_by_id(&tid))
                                            .map(|(f, t)| CanvasDocument::auto_sides(f, t));
                                        sides.map(|(fs, ts)| {
                                            CanvasEdge::new_connected(
                                                next_id("edge"),
                                                fid,
                                                fs,
                                                tid,
                                                ts,
                                                arrow_kind,
                                                EdgeStyle::Curved,
                                            )
                                        })
                                    } else {
                                        None
                                    }
                                } else {
                                    Some(CanvasEdge::new_free(
                                        next_id("edge"),
                                        start_world,
                                        curr_world,
                                        arrow_kind,
                                    ))
                                };
                                if let Some(ed) = edge {
                                    let eid = ed.id.clone();
                                    d.edges.push(ed);
                                    selected_edge.set(Some(eid));
                                    selected_node.set(None);
                                }
                                drop(d);
                                tool.set(CanvasTool::Select);
                                sync_to_state();
                            }
                            _ => {}
                        }
                        drag_action.set(DragAction::None);
                    },
                    onwheel: move |e: WheelEvent| {
                        e.prevent_default();
                        let dy = match e.delta() {
                            WheelDelta::Pixels(v) => v.y,
                            WheelDelta::Lines(v) => v.y * 24.0,
                            WheelDelta::Pages(v) => v.y * 200.0,
                        };
                        let factor = if dy < 0.0 { 1.08 } else { 0.92 };
                        zoom.set((zoom() * factor).clamp(0.25, 4.0));
                    },

                    defs {
                        pattern {
                            id: "canvas-dot-grid",
                            width: "{grid_step}",
                            height: "{grid_step}",
                            x: "{current_pan.x}",
                            y: "{current_pan.y}",
                            pattern_units: "userSpaceOnUse",
                            circle {
                                cx: "1.5",
                                cy: "1.5",
                                r: "1.2",
                                fill: "{grid_dot_color}",
                            }
                        }
                        marker {
                            id: "figma-arrow-end",
                            view_box: "0 0 10 10",
                            ref_x: "8.5",
                            ref_y: "5",
                            marker_width: "6.5",
                            marker_height: "6.5",
                            orient: "auto-start-reverse",
                            path {
                                d: "M 0 1.5 L 9 5 L 0 8.5 z",
                                fill: "context-stroke",
                            }
                        }
                        marker {
                            id: "figma-arrow-start",
                            view_box: "0 0 10 10",
                            ref_x: "1.5",
                            ref_y: "5",
                            marker_width: "6.5",
                            marker_height: "6.5",
                            orient: "auto-start-reverse",
                            path {
                                d: "M 10 1.5 L 1 5 L 10 8.5 z",
                                fill: "context-stroke",
                            }
                        }
                    }

                    // Background Artboard Hit Surface
                    rect {
                        x: "0",
                        y: "0",
                        width: "100%",
                        height: "100%",
                        fill: if show_grid { "url(#canvas-dot-grid)" } else { "transparent" },
                        oncontextmenu: move |e: MouseEvent| {
                            e.prevent_default();
                            e.stop_propagation();
                            let el = e.element_coordinates();
                            right_sheet.set(Some(RightClickSheet::Canvas { x: el.x, y: el.y }));
                        },
                        onmousedown: move |e: MouseEvent| {
                            let c = e.client_coordinates();
                            let el = e.element_coordinates();
                            let client_pt = Vec2::new(c.x, c.y);
                            let p = pan();
                            let z = zoom().max(0.25);
                            let world_pt = Vec2::new((el.x - p.x) / z, (el.y - p.y) / z);

                            if let Some(eid) = editing_node() {
                                if let Some(node) = doc.write().node_by_id_mut(&eid) {
                                    node.set_text(editing_text());
                                }
                                editing_node.set(None);
                                sync_to_state();
                            }
                            selected_node.set(None);
                            selected_edge.set(None);
                            right_sheet.set(None);
                            dock_menu.set(None);

                            if is_space_pan {
                                drag_action.set(DragAction::Panning { last_client: client_pt });
                                return;
                            }

                            match current_tool {
                                CanvasTool::Select | CanvasTool::Pan => {
                                    drag_action.set(DragAction::Panning { last_client: client_pt });
                                }
                                CanvasTool::Rect
                                | CanvasTool::RoundedRect
                                | CanvasTool::Ellipse
                                | CanvasTool::Diamond
                                | CanvasTool::Text => {
                                    drag_action.set(DragAction::CreatingShape {
                                        tool: current_tool,
                                        start_world: world_pt,
                                        curr_world: world_pt,
                                        start_client: client_pt,
                                    });
                                }
                                CanvasTool::Line => {
                                    drag_action.set(DragAction::DrawingConnector {
                                        arrow_kind: ArrowKind::None,
                                        from_node: None,
                                        start_world: world_pt,
                                        curr_world: world_pt,
                                        start_client: client_pt,
                                    });
                                }
                                CanvasTool::Arrow => {
                                    drag_action.set(DragAction::DrawingConnector {
                                        arrow_kind: ArrowKind::End,
                                        from_node: None,
                                        start_world: world_pt,
                                        curr_world: world_pt,
                                        start_client: client_pt,
                                    });
                                }
                            }
                        },
                    }

                    // World-Space Transform Group
                    g {
                        transform: "translate({current_pan.x}, {current_pan.y}) scale({current_zoom})",

                        // Vector Lines & Arrows
                        for (edge, path_d, label_pt) in rendered_edges {
                            {
                                let edge_id = edge.id.clone();
                                let edge_id_ctx = edge.id.clone();
                                let is_edge_sel = current_sel_edge.as_deref() == Some(edge_id.as_str());
                                let base_stroke = edge
                                    .stroke_color
                                    .clone()
                                    .unwrap_or_else(|| default_edge_stroke.to_string());
                                let stroke_col = if is_edge_sel {
                                    figma_blue.to_string()
                                } else {
                                    base_stroke
                                };
                                let stroke_w = if is_edge_sel {
                                    edge.stroke_width + 0.8
                                } else {
                                    edge.stroke_width
                                };
                                let dash = if edge.dashed { "6 4" } else { "none" };
                                let marker_end = match edge.arrow_kind {
                                    ArrowKind::None => "none",
                                    ArrowKind::End | ArrowKind::Both => "url(#figma-arrow-end)",
                                };
                                let marker_start = match edge.arrow_kind {
                                    ArrowKind::Both => "url(#figma-arrow-start)",
                                    _ => "none",
                                };
                                let label_txt = edge.label.clone();
                                rsx! {
                                    g {
                                        path {
                                            d: "{path_d}",
                                            fill: "none",
                                            stroke: "transparent",
                                            stroke_width: "14",
                                            style: "cursor: pointer;",
                                            oncontextmenu: move |e: MouseEvent| {
                                                e.prevent_default();
                                                e.stop_propagation();
                                                let el = e.client_coordinates();
                                                selected_node.set(None);
                                                selected_edge.set(Some(edge_id_ctx.clone()));
                                                right_sheet.set(Some(RightClickSheet::Edge {
                                                    id: edge_id_ctx.clone(),
                                                    x: el.x,
                                                    y: el.y,
                                                }));
                                            },
                                            onmousedown: move |e: MouseEvent| {
                                                e.stop_propagation();
                                                right_sheet.set(None);
                                                selected_node.set(None);
                                                selected_edge.set(Some(edge_id.clone()));
                                            },
                                        }
                                        path {
                                            d: "{path_d}",
                                            fill: "none",
                                            stroke: "{stroke_col}",
                                            stroke_width: "{stroke_w}",
                                            stroke_dasharray: "{dash}",
                                            marker_start: "{marker_start}",
                                            marker_end: "{marker_end}",
                                            pointer_events: "none",
                                        }
                                        if !label_txt.trim().is_empty() {
                                            text {
                                                x: "{label_pt.x}",
                                                y: "{label_pt.y - 6.0}",
                                                text_anchor: "middle",
                                                font_size: "11",
                                                fill: "{sub_text_color}",
                                                pointer_events: "none",
                                                "{label_txt}"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Frustum-Culled Vector Nodes
                        for node in visible_nodes {
                            {
                                let node_id = node.id.clone();
                                let node_id_ctx = node.id.clone();
                                let node_id_dbl = node.id.clone();
                                let nid_nw = node.id.clone();
                                let nid_n = node.id.clone();
                                let nid_ne = node.id.clone();
                                let nid_e = node.id.clone();
                                let nid_se = node.id.clone();
                                let nid_s = node.id.clone();
                                let nid_sw = node.id.clone();
                                let nid_w = node.id.clone();
                                let is_selected = current_sel_node.as_deref() == Some(node_id.as_str());

                                let fill_col = node.effective_fill(dark);
                                let border_col = node.effective_border(dark);
                                let text_col = node.effective_text_color(dark);
                                let stroke_col = if is_selected {
                                    figma_blue.to_string()
                                } else {
                                    border_col
                                };
                                let stroke_w = node.border_width;

                                let title_text = node.title_or_text().to_string();
                                let font_sz = node.font_size.max(8.0);
                                let max_chars = ((node.width - 16.0) / (font_sz * 0.56)).max(6.0) as usize;
                                let line_h = font_sz * 1.35;
                                let max_lines = ((node.height - 12.0) / line_h).max(1.0) as usize;
                                let wrapped = wrap_svg_lines(&title_text, max_chars, max_lines);

                                let x = node.x;
                                let y = node.y;
                                let w = node.width;
                                let h = node.height;
                                let cx = x + w * 0.5;
                                let cy = y + h * 0.5;
                                let is_shape = matches!(node.kind, CanvasNodeKind::Shape { .. });
                                let radius = node.border_radius.unwrap_or(match node.kind {
                                    CanvasNodeKind::Shape { shape: VectorShape::RoundedRect, .. } => 24.0,
                                    CanvasNodeKind::Shape { shape: VectorShape::Rectangle, .. } => 4.0,
                                    _ => 6.0,
                                });
                                let node_center = node.center();
                                let dim_pill = format!("{:.0} × {:.0}", w, h);

                                rsx! {
                                    g {
                                        key: "{node.id}",
                                        opacity: "{node.opacity}",
                                        style: if is_space_pan || current_tool == CanvasTool::Pan {
                                            "cursor: grab;"
                                        } else if matches!(current_tool, CanvasTool::Line | CanvasTool::Arrow) {
                                            "cursor: crosshair;"
                                        } else {
                                            "cursor: move;"
                                        },
                                        oncontextmenu: move |e: MouseEvent| {
                                            e.prevent_default();
                                            e.stop_propagation();
                                            let c = e.client_coordinates();
                                            selected_edge.set(None);
                                            selected_node.set(Some(node_id_ctx.clone()));
                                            right_sheet.set(Some(RightClickSheet::Node {
                                                id: node_id_ctx.clone(),
                                                x: c.x,
                                                y: c.y,
                                            }));
                                        },
                                        onmousedown: move |e: MouseEvent| {
                                            e.stop_propagation();
                                            right_sheet.set(None);
                                            let c = e.client_coordinates();
                                            let pt = Vec2::new(c.x, c.y);

                                            if is_space_pan || current_tool == CanvasTool::Pan {
                                                drag_action.set(DragAction::Panning { last_client: pt });
                                                return;
                                            }

                                            match current_tool {
                                                CanvasTool::Line => {
                                                    drag_action.set(DragAction::DrawingConnector {
                                                        arrow_kind: ArrowKind::None,
                                                        from_node: Some(node_id.clone()),
                                                        start_world: node_center,
                                                        curr_world: node_center,
                                                        start_client: pt,
                                                    });
                                                }
                                                CanvasTool::Arrow => {
                                                    drag_action.set(DragAction::DrawingConnector {
                                                        arrow_kind: ArrowKind::End,
                                                        from_node: Some(node_id.clone()),
                                                        start_world: node_center,
                                                        curr_world: node_center,
                                                        start_client: pt,
                                                    });
                                                }
                                                _ => {
                                                    selected_edge.set(None);
                                                    selected_node.set(Some(node_id.clone()));
                                                    drag_action.set(DragAction::MovingNode {
                                                        node_id: node_id.clone(),
                                                        last_client: pt,
                                                    });
                                                }
                                            }
                                        },
                                        ondoubleclick: move |e: MouseEvent| {
                                            e.stop_propagation();
                                            editing_text.set(title_text.clone());
                                            editing_node.set(Some(node_id_dbl.clone()));
                                        },

                                        match &node.kind {
                                            CanvasNodeKind::Shape { shape: VectorShape::Ellipse, .. } => rsx! {
                                                ellipse {
                                                    cx: "{cx}",
                                                    cy: "{cy}",
                                                    rx: "{w * 0.5}",
                                                    ry: "{h * 0.5}",
                                                    fill: "{fill_col}",
                                                    stroke: "{stroke_col}",
                                                    stroke_width: "{stroke_w}",
                                                }
                                            },
                                            CanvasNodeKind::Shape { shape: VectorShape::Diamond, .. } => {
                                                let pts = format!(
                                                    "{cx},{y} {rx},{cy} {cx},{by} {x},{cy}",
                                                    rx = x + w,
                                                    by = y + h
                                                );
                                                rsx! {
                                                    polygon {
                                                        points: "{pts}",
                                                        fill: "{fill_col}",
                                                        stroke: "{stroke_col}",
                                                        stroke_width: "{stroke_w}",
                                                        stroke_linejoin: "round",
                                                    }
                                                }
                                            }
                                            CanvasNodeKind::Image { src } => rsx! {
                                                g {
                                                    image {
                                                        href: "{src}",
                                                        x: "{x}",
                                                        y: "{y}",
                                                        width: "{w}",
                                                        height: "{h}",
                                                        preserve_aspect_ratio: "xMidYMid meet",
                                                    }
                                                    if stroke_w > 0.0 {
                                                        rect {
                                                            x: "{x}",
                                                            y: "{y}",
                                                            width: "{w}",
                                                            height: "{h}",
                                                            rx: "{radius}",
                                                            ry: "{radius}",
                                                            fill: "none",
                                                            stroke: "{stroke_col}",
                                                            stroke_width: "{stroke_w}",
                                                            pointer_events: "none",
                                                        }
                                                    }
                                                }
                                            },
                                            _ => rsx! {
                                                rect {
                                                    x: "{x}",
                                                    y: "{y}",
                                                    width: "{w}",
                                                    height: "{h}",
                                                    rx: "{radius}",
                                                    ry: "{radius}",
                                                    fill: "{fill_col}",
                                                    stroke: "{stroke_col}",
                                                    stroke_width: "{stroke_w}",
                                                }
                                            },
                                        }

                                        if current_editing.as_deref() != Some(node.id.as_str()) && !title_text.is_empty() {
                                            if is_shape {
                                                for (idx, line) in wrapped.iter().enumerate() {
                                                    {
                                                        let total = wrapped.len() as f64;
                                                        let start_y = cy - (total - 1.0) * (line_h * 0.5) + font_sz * 0.35;
                                                        let ly = start_y + (idx as f64) * line_h;
                                                        rsx! {
                                                            text {
                                                                x: "{cx}",
                                                                y: "{ly}",
                                                                text_anchor: "middle",
                                                                font_size: "{font_sz}",
                                                                font_weight: "500",
                                                                fill: "{text_col}",
                                                                pointer_events: "none",
                                                                "{line}"
                                                            }
                                                        }
                                                    }
                                                }
                                            } else {
                                                for (idx, line) in wrapped.iter().enumerate() {
                                                    {
                                                        let ly = y + font_sz + 6.0 + (idx as f64) * line_h;
                                                        rsx! {
                                                            text {
                                                                x: "{x + 8.0}",
                                                                y: "{ly}",
                                                                font_size: "{font_sz}",
                                                                fill: "{text_col}",
                                                                pointer_events: "none",
                                                                "{line}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        // Figma 8-Handle Selection Box + Blue Dimension Pill
                                        if is_selected {
                                            rect {
                                                x: "{x}",
                                                y: "{y}",
                                                width: "{w}",
                                                height: "{h}",
                                                fill: "none",
                                                stroke: "{figma_blue}",
                                                stroke_width: "1.2",
                                                pointer_events: "none",
                                            }
                                            rect {
                                                x: "{cx - 34.0}",
                                                y: "{y + h + 8.0}",
                                                width: "68",
                                                height: "18",
                                                rx: "4",
                                                fill: "{figma_blue}",
                                                pointer_events: "none",
                                            }
                                            text {
                                                x: "{cx}",
                                                y: "{y + h + 20.5}",
                                                text_anchor: "middle",
                                                font_size: "10.5",
                                                font_weight: "600",
                                                fill: "#ffffff",
                                                pointer_events: "none",
                                                "{dim_pill}"
                                            }
                                            rect {
                                                x: "{x - 4.0}", y: "{y - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: nwse-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_nw.clone(), handle: ResizeHandle::Nw, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{cx - 4.0}", y: "{y - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: ns-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_n.clone(), handle: ResizeHandle::N, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{x + w - 4.0}", y: "{y - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: nesw-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_ne.clone(), handle: ResizeHandle::Ne, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{x + w - 4.0}", y: "{cy - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: ew-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_e.clone(), handle: ResizeHandle::E, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{x + w - 4.0}", y: "{y + h - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: nwse-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_se.clone(), handle: ResizeHandle::Se, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{cx - 4.0}", y: "{y + h - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: ns-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_s.clone(), handle: ResizeHandle::S, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{x - 4.0}", y: "{y + h - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: nesw-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_sw.clone(), handle: ResizeHandle::Sw, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                            rect {
                                                x: "{x - 4.0}", y: "{cy - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5",
                                                style: "cursor: ew-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_w.clone(), handle: ResizeHandle::W, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if let Some(gx) = guide_x {
                            line {
                                x1: "{gx}", y1: "-4000", x2: "{gx}", y2: "4000",
                                stroke: "{figma_guide}", stroke_width: "1", stroke_dasharray: "4 3", pointer_events: "none",
                            }
                        }
                        if let Some(gy) = guide_y {
                            line {
                                x1: "-4000", y1: "{gy}", x2: "4000", y2: "{gy}",
                                stroke: "{figma_guide}", stroke_width: "1", stroke_dasharray: "4 3", pointer_events: "none",
                            }
                        }

                        match current_drag {
                            DragAction::CreatingShape { start_world, curr_world, .. } => {
                                let px = start_world.x.min(curr_world.x);
                                let py = start_world.y.min(curr_world.y);
                                let pw = (curr_world.x - start_world.x).abs();
                                let ph = (curr_world.y - start_world.y).abs();
                                let dim_label = format!("{:.0} × {:.0}", pw, ph);
                                rsx! {
                                    g { pointer_events: "none",
                                        rect {
                                            x: "{px}",
                                            y: "{py}",
                                            width: "{pw}",
                                            height: "{ph}",
                                            fill: "rgba(13, 153, 255, 0.12)",
                                            stroke: "{figma_blue}",
                                            stroke_width: "1.5",
                                        }
                                        rect {
                                            x: "{px + pw * 0.5 - 32.0}",
                                            y: "{py + ph + 8.0}",
                                            width: "64",
                                            height: "18",
                                            rx: "4",
                                            fill: "{figma_blue}",
                                        }
                                        text {
                                            x: "{px + pw * 0.5}",
                                            y: "{py + ph + 20.5}",
                                            text_anchor: "middle",
                                            font_size: "10.5",
                                            font_weight: "600",
                                            fill: "#ffffff",
                                            "{dim_label}"
                                        }
                                    }
                                }
                            }
                            DragAction::DrawingConnector { arrow_kind, start_world, curr_world, .. } => {
                                let marker_end = if arrow_kind == ArrowKind::None {
                                    "none"
                                } else {
                                    "url(#figma-arrow-end)"
                                };
                                rsx! {
                                    line {
                                        x1: "{start_world.x}",
                                        y1: "{start_world.y}",
                                        x2: "{curr_world.x}",
                                        y2: "{curr_world.y}",
                                        stroke: "{figma_blue}",
                                        stroke_width: "2",
                                        stroke_dasharray: "5 3",
                                        marker_end: "{marker_end}",
                                        pointer_events: "none",
                                    }
                                }
                            }
                            _ => rsx! {},
                        }
                    }
                }

                // Inline Text Editor Overlay
                if let Some(enode) = editing_node_data {
                    {
                        let left = enode.x * current_zoom + current_pan.x;
                        let top = enode.y * current_zoom + current_pan.y;
                        let width = (enode.width * current_zoom).max(120.0);
                        let height = (enode.height * current_zoom).max(44.0);
                        let enode_id = enode.id.clone();
                        rsx! {
                            textarea {
                                style: "left: {left}px; top: {top}px; width: {width}px; height: {height}px;",
                                class: "absolute z-30 rounded border-2 border-[#0d99ff] bg-background/95 p-2 text-xs text-foreground outline-none resize-none shadow-lg",
                                value: "{editing_text}",
                                autofocus: true,
                                oninput: move |e| editing_text.set(e.value()),
                                onblur: move |_| {
                                    if let Some(n) = doc.write().node_by_id_mut(&enode_id) {
                                        n.set_text(editing_text());
                                    }
                                    editing_node.set(None);
                                    sync_to_state();
                                },
                            }
                        }
                    }
                }

                // Empty Canvas Hint
                if total_nodes == 0 && total_edges == 0 {
                    div { class: "pointer-events-none absolute inset-0 flex items-center justify-center",
                        div { class: "text-center space-y-1 opacity-60",
                            div { class: "text-xs font-medium text-muted-foreground",
                                "Empty Canvas"
                            }
                            div { class: "text-[11px] text-muted-foreground/80",
                                "Pick a shape, text, line, or arrow below and drag to draw · Right-click any shape to style"
                            }
                        }
                    }
                }

                // Floating Right-Click Edit Sheet (replaces permanent sidebars)
                if let Some(sheet) = current_sheet {
                    match sheet {
                        RightClickSheet::Node { x: sx, y: sy, .. } => {
                            if let Some(sel) = sheet_node_data {
                                let sid = sel.id.clone();
                                let sid_front = sid.clone();
                                let sid_back = sid.clone();
                                let sid_dup = sid.clone();
                                let sid_w = sid.clone();
                                let sid_h = sid.clone();
                                let sid_rad = sid.clone();
                                let sid_op = sid.clone();
                                let sid_fill_pick = sid.clone();
                                let sid_fill_hex = sid.clone();
                                let sid_fill_none = sid.clone();
                                let sid_border_pick = sid.clone();
                                let sid_border_hex = sid.clone();
                                let sid_border_none = sid.clone();
                                let sid_bw = sid.clone();
                                let sid_tc = sid.clone();
                                let sid_fs = sid.clone();
                                let sid_txt = sid.clone();
                                let sid_del = sid.clone();

                                let cur_fill = sel.effective_fill(dark);
                                let cur_border = sel.effective_border(dark);
                                let cur_tc = sel.effective_text_color(dark);
                                let cur_rad = sel.border_radius.unwrap_or(8.0);
                                let cur_txt = sel.title_or_text().to_string();
                                let op_pct = (sel.opacity * 100.0).round() as i32;

                                rsx! {
                                    div {
                                        style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                        class: "z-50 w-64 rounded-xl border border-border bg-popover/95 p-3 shadow-2xl backdrop-blur space-y-3 text-xs",
                                        onmousedown: move |e: MouseEvent| e.stop_propagation(),

                                        div { class: "flex items-center justify-between pb-1.5 border-b border-border/60",
                                            span { class: "font-semibold text-foreground", "Edit Shape" }
                                            div { class: "flex items-center gap-0.5",
                                                button {
                                                    r#type: "button",
                                                    title: "Bring to Front (])",
                                                    class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                                                    onclick: move |_| {
                                                        let mut d = doc.write();
                                                        if let Some(pos) = d.nodes.iter().position(|n| n.id == sid_front) {
                                                            let n = d.nodes.remove(pos);
                                                            d.nodes.push(n);
                                                        }
                                                        drop(d);
                                                        sync_to_state();
                                                    },
                                                    "↑"
                                                }
                                                button {
                                                    r#type: "button",
                                                    title: "Send to Back ([)",
                                                    class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                                                    onclick: move |_| {
                                                        let mut d = doc.write();
                                                        if let Some(pos) = d.nodes.iter().position(|n| n.id == sid_back) {
                                                            let n = d.nodes.remove(pos);
                                                            d.nodes.insert(0, n);
                                                        }
                                                        drop(d);
                                                        sync_to_state();
                                                    },
                                                    "↓"
                                                }
                                                button {
                                                    r#type: "button",
                                                    title: "Duplicate (Ctrl+D)",
                                                    class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-accent hover:text-foreground",
                                                    onclick: move |_| {
                                                        let cloned = doc.read().node_by_id(&sid_dup).cloned();
                                                        if let Some(mut n) = cloned {
                                                            let nid = next_id("node");
                                                            n.id = nid.clone();
                                                            n.x += 24.0;
                                                            n.y += 24.0;
                                                            doc.write().nodes.push(n);
                                                            selected_node.set(Some(nid));
                                                            right_sheet.set(None);
                                                            sync_to_state();
                                                        }
                                                    },
                                                    "⧉"
                                                }
                                                button {
                                                    r#type: "button",
                                                    title: "Delete (Del)",
                                                    class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-destructive/15 hover:text-destructive",
                                                    onclick: move |_| {
                                                        let mut d = doc.write();
                                                        d.nodes.retain(|n| n.id != sid_del);
                                                        d.edges.retain(|ed| ed.from_node != sid_del && ed.to_node != sid_del);
                                                        drop(d);
                                                        selected_node.set(None);
                                                        right_sheet.set(None);
                                                        sync_to_state();
                                                    },
                                                    "×"
                                                }
                                            }
                                        }

                                        div { class: "grid grid-cols-4 gap-1",
                                            label { class: "flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                span { class: "text-[10px] text-muted-foreground", "W" }
                                                input {
                                                    r#type: "number",
                                                    class: "w-full bg-transparent text-[11px] outline-none",
                                                    value: "{sel.width.round()}",
                                                    oninput: move |e| {
                                                        if let Ok(v) = e.value().parse::<f64>() {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_w) {
                                                                n.width = v.max(24.0);
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                            label { class: "flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                span { class: "text-[10px] text-muted-foreground", "H" }
                                                input {
                                                    r#type: "number",
                                                    class: "w-full bg-transparent text-[11px] outline-none",
                                                    value: "{sel.height.round()}",
                                                    oninput: move |e| {
                                                        if let Ok(v) = e.value().parse::<f64>() {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_h) {
                                                                n.height = v.max(20.0);
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                            label { class: "flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                span { class: "text-[10px] text-muted-foreground", "R" }
                                                input {
                                                    r#type: "number",
                                                    class: "w-full bg-transparent text-[11px] outline-none",
                                                    value: "{cur_rad.round()}",
                                                    oninput: move |e| {
                                                        if let Ok(v) = e.value().parse::<f64>() {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_rad) {
                                                                n.border_radius = Some(v.clamp(0.0, 200.0));
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                            label { class: "flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                span { class: "text-[10px] text-muted-foreground", "%" }
                                                input {
                                                    r#type: "number",
                                                    class: "w-full bg-transparent text-[11px] outline-none",
                                                    value: "{op_pct}",
                                                    oninput: move |e| {
                                                        if let Ok(v) = e.value().parse::<f64>() {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_op) {
                                                                n.opacity = (v / 100.0).clamp(0.1, 1.0);
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                        }

                                        // Background / Fill
                                        div { class: "space-y-1",
                                            div { class: "flex items-center justify-between text-[11px] text-muted-foreground",
                                                span { "Background" }
                                                button {
                                                    r#type: "button",
                                                    class: "text-[10px] hover:text-foreground",
                                                    onclick: move |_| {
                                                        if let Some(n) = doc.write().node_by_id_mut(&sid_fill_none) {
                                                            n.fill_color = Some("transparent".to_string());
                                                        }
                                                        sync_to_state();
                                                    },
                                                    "Clear"
                                                }
                                            }
                                            div { class: "flex items-center gap-1.5 rounded bg-muted/60 px-2 py-1",
                                                input {
                                                    r#type: "color",
                                                    class: "h-4 w-4 shrink-0 rounded border-none bg-transparent cursor-pointer p-0",
                                                    value: if cur_fill == "transparent" { "#18181b" } else { "{cur_fill}" },
                                                    oninput: move |e| {
                                                        if let Some(n) = doc.write().node_by_id_mut(&sid_fill_pick) {
                                                            n.fill_color = Some(e.value());
                                                        }
                                                        sync_to_state();
                                                    },
                                                }
                                                input {
                                                    r#type: "text",
                                                    class: "flex-1 bg-transparent text-[11px] font-mono outline-none",
                                                    value: "{cur_fill}",
                                                    oninput: move |e| {
                                                        let val = e.value();
                                                        if val.starts_with('#') || val == "transparent" {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_fill_hex) {
                                                                n.fill_color = Some(val);
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                        }

                                        // Border / Stroke Color & Width
                                        div { class: "space-y-1",
                                            div { class: "flex items-center justify-between text-[11px] text-muted-foreground",
                                                span { "Border" }
                                                button {
                                                    r#type: "button",
                                                    class: "text-[10px] hover:text-foreground",
                                                    onclick: move |_| {
                                                        if let Some(n) = doc.write().node_by_id_mut(&sid_border_none) {
                                                            n.border_color = Some("transparent".to_string());
                                                            n.border_width = 0.0;
                                                        }
                                                        sync_to_state();
                                                    },
                                                    "None"
                                                }
                                            }
                                            div { class: "flex items-center gap-1.5",
                                                div { class: "flex-1 flex items-center gap-1.5 rounded bg-muted/60 px-2 py-1",
                                                    input {
                                                        r#type: "color",
                                                        class: "h-4 w-4 shrink-0 rounded border-none bg-transparent cursor-pointer p-0",
                                                        value: if cur_border == "transparent" { "#6366f1" } else { "{cur_border}" },
                                                        oninput: move |e| {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_border_pick) {
                                                                n.border_color = Some(e.value());
                                                                if n.border_width <= 0.0 {
                                                                    n.border_width = 1.5;
                                                                }
                                                            }
                                                            sync_to_state();
                                                        },
                                                    }
                                                    input {
                                                        r#type: "text",
                                                        class: "w-full bg-transparent text-[11px] font-mono outline-none",
                                                        value: "{cur_border}",
                                                        oninput: move |e| {
                                                            let val = e.value();
                                                            if val.starts_with('#') || val == "transparent" {
                                                                if let Some(n) = doc.write().node_by_id_mut(&sid_border_hex) {
                                                                    n.border_color = Some(val);
                                                                }
                                                                sync_to_state();
                                                            }
                                                        },
                                                    }
                                                }
                                                label { class: "w-14 flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                    span { class: "text-[10px] text-muted-foreground", "W" }
                                                    input {
                                                        r#type: "number",
                                                        min: "0",
                                                        max: "24",
                                                        step: "0.5",
                                                        class: "w-full bg-transparent text-[11px] outline-none",
                                                        value: "{sel.border_width}",
                                                        oninput: move |e| {
                                                            if let Ok(v) = e.value().parse::<f64>() {
                                                                if let Some(n) = doc.write().node_by_id_mut(&sid_bw) {
                                                                    n.border_width = v.clamp(0.0, 24.0);
                                                                }
                                                                sync_to_state();
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                        }

                                        // Text & Font Size
                                        div { class: "space-y-1",
                                            div { class: "flex items-center gap-1.5",
                                                div { class: "flex-1 flex items-center gap-1.5 rounded bg-muted/60 px-2 py-1",
                                                    input {
                                                        r#type: "color",
                                                        class: "h-4 w-4 shrink-0 rounded border-none bg-transparent cursor-pointer p-0",
                                                        value: "{cur_tc}",
                                                        oninput: move |e| {
                                                            if let Some(n) = doc.write().node_by_id_mut(&sid_tc) {
                                                                n.text_color = Some(e.value());
                                                            }
                                                            sync_to_state();
                                                        },
                                                    }
                                                    span { class: "text-[11px] font-mono text-muted-foreground", "{cur_tc}" }
                                                }
                                                label { class: "w-14 flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                    span { class: "text-[10px] text-muted-foreground", "px" }
                                                    input {
                                                        r#type: "number",
                                                        class: "w-full bg-transparent text-[11px] outline-none",
                                                        value: "{sel.font_size.round()}",
                                                        oninput: move |e| {
                                                            if let Ok(v) = e.value().parse::<f64>() {
                                                                if let Some(n) = doc.write().node_by_id_mut(&sid_fs) {
                                                                    n.font_size = v.clamp(8.0, 72.0);
                                                                }
                                                                sync_to_state();
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                            input {
                                                r#type: "text",
                                                placeholder: "Label / text...",
                                                class: "w-full rounded bg-muted/60 px-2 py-1.5 text-xs outline-none focus:ring-1 focus:ring-[#0d99ff]",
                                                value: "{cur_txt}",
                                                oninput: move |e| {
                                                    if let Some(n) = doc.write().node_by_id_mut(&sid_txt) {
                                                        n.set_text(e.value());
                                                    }
                                                    sync_to_state();
                                                },
                                            }
                                        }
                                    }
                                }
                            } else {
                                rsx! {}
                            }
                        }
                        RightClickSheet::Edge { x: sx, y: sy, .. } => {
                            if let Some(edge) = sheet_edge_data {
                                let eid = edge.id.clone();
                                let eid_line = eid.clone();
                                let eid_end = eid.clone();
                                let eid_both = eid.clone();
                                let eid_str = eid.clone();
                                let eid_cur = eid.clone();
                                let eid_col = eid.clone();
                                let eid_w = eid.clone();
                                let eid_dash = eid.clone();
                                let eid_lbl = eid.clone();
                                let eid_del = eid.clone();
                                let cur_col = edge
                                    .stroke_color
                                    .clone()
                                    .unwrap_or_else(|| default_edge_stroke.to_string());

                                rsx! {
                                    div {
                                        style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                        class: "z-50 w-60 rounded-xl border border-border bg-popover/95 p-3 shadow-2xl backdrop-blur space-y-2.5 text-xs",
                                        onmousedown: move |e: MouseEvent| e.stop_propagation(),

                                        div { class: "flex items-center justify-between pb-1.5 border-b border-border/60",
                                            span { class: "font-semibold text-foreground", "Edit Connector" }
                                            button {
                                                r#type: "button",
                                                class: "h-6 w-6 rounded inline-flex items-center justify-center text-muted-foreground hover:bg-destructive/15 hover:text-destructive",
                                                onclick: move |_| {
                                                    doc.write().edges.retain(|ed| ed.id != eid_del);
                                                    selected_edge.set(None);
                                                    right_sheet.set(None);
                                                    sync_to_state();
                                                },
                                                "×"
                                            }
                                        }

                                        div { class: "grid grid-cols-3 gap-1",
                                            Button {
                                                variant: if edge.arrow_kind == ArrowKind::None { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ButtonSize::Sm,
                                                class: "h-6 text-[11px]",
                                                onclick: move |_| {
                                                    if let Some(ed) = doc.write().edge_by_id_mut(&eid_line) {
                                                        ed.arrow_kind = ArrowKind::None;
                                                    }
                                                    sync_to_state();
                                                },
                                                "Line"
                                            }
                                            Button {
                                                variant: if edge.arrow_kind == ArrowKind::End { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ButtonSize::Sm,
                                                class: "h-6 text-[11px]",
                                                onclick: move |_| {
                                                    if let Some(ed) = doc.write().edge_by_id_mut(&eid_end) {
                                                        ed.arrow_kind = ArrowKind::End;
                                                    }
                                                    sync_to_state();
                                                },
                                                "Arrow"
                                            }
                                            Button {
                                                variant: if edge.arrow_kind == ArrowKind::Both { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ButtonSize::Sm,
                                                class: "h-6 text-[11px]",
                                                onclick: move |_| {
                                                    if let Some(ed) = doc.write().edge_by_id_mut(&eid_both) {
                                                        ed.arrow_kind = ArrowKind::Both;
                                                    }
                                                    sync_to_state();
                                                },
                                                "Both"
                                            }
                                        }

                                        div { class: "grid grid-cols-2 gap-1",
                                            Button {
                                                variant: if edge.edge_style == EdgeStyle::Straight { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ButtonSize::Sm,
                                                class: "h-6 text-[11px]",
                                                onclick: move |_| {
                                                    if let Some(ed) = doc.write().edge_by_id_mut(&eid_str) {
                                                        ed.edge_style = EdgeStyle::Straight;
                                                    }
                                                    sync_to_state();
                                                },
                                                "Straight"
                                            }
                                            Button {
                                                variant: if edge.edge_style == EdgeStyle::Curved { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ButtonSize::Sm,
                                                class: "h-6 text-[11px]",
                                                onclick: move |_| {
                                                    if let Some(ed) = doc.write().edge_by_id_mut(&eid_cur) {
                                                        ed.edge_style = EdgeStyle::Curved;
                                                    }
                                                    sync_to_state();
                                                },
                                                "Curved"
                                            }
                                        }

                                        div { class: "flex items-center gap-1.5",
                                            div { class: "flex-1 flex items-center gap-1.5 rounded bg-muted/60 px-2 py-1",
                                                input {
                                                    r#type: "color",
                                                    class: "h-4 w-4 shrink-0 rounded border-none bg-transparent cursor-pointer p-0",
                                                    value: "{cur_col}",
                                                    oninput: move |e| {
                                                        if let Some(ed) = doc.write().edge_by_id_mut(&eid_col) {
                                                            ed.stroke_color = Some(e.value());
                                                        }
                                                        sync_to_state();
                                                    },
                                                }
                                                span { class: "text-[11px] font-mono text-muted-foreground", "{cur_col}" }
                                            }
                                            label { class: "w-14 flex items-center gap-1 rounded bg-muted/60 px-1.5 py-1",
                                                span { class: "text-[10px] text-muted-foreground", "W" }
                                                input {
                                                    r#type: "number",
                                                    min: "1",
                                                    max: "12",
                                                    step: "0.5",
                                                    class: "w-full bg-transparent text-[11px] outline-none",
                                                    value: "{edge.stroke_width}",
                                                    oninput: move |e| {
                                                        if let Ok(v) = e.value().parse::<f64>() {
                                                            if let Some(ed) = doc.write().edge_by_id_mut(&eid_w) {
                                                                ed.stroke_width = v.clamp(1.0, 12.0);
                                                            }
                                                            sync_to_state();
                                                        }
                                                    },
                                                }
                                            }
                                        }

                                        Button {
                                            variant: if edge.dashed { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                            size: ButtonSize::Sm,
                                            class: "w-full h-6 text-[11px]",
                                            onclick: move |_| {
                                                if let Some(ed) = doc.write().edge_by_id_mut(&eid_dash) {
                                                    ed.dashed = !ed.dashed;
                                                }
                                                sync_to_state();
                                            },
                                            if edge.dashed { "Dashed: On" } else { "Dashed: Off" }
                                        }

                                        input {
                                            r#type: "text",
                                            placeholder: "Label...",
                                            class: "w-full rounded bg-muted/60 px-2 py-1 text-xs outline-none",
                                            value: "{edge.label}",
                                            oninput: move |e| {
                                                if let Some(ed) = doc.write().edge_by_id_mut(&eid_lbl) {
                                                    ed.label = e.value();
                                                }
                                                sync_to_state();
                                            },
                                        }
                                    }
                                }
                            } else {
                                rsx! {}
                            }
                        }
                        RightClickSheet::Canvas { x: sx, y: sy } => rsx! {
                            div {
                                style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                class: "z-50 w-56 rounded-xl border border-border bg-popover/95 p-3 shadow-2xl backdrop-blur space-y-2.5 text-xs",
                                onmousedown: move |e: MouseEvent| e.stop_propagation(),

                                div { class: "flex items-center justify-between pb-1.5 border-b border-border/60",
                                    span { class: "font-semibold text-foreground", "Canvas" }
                                    button {
                                        r#type: "button",
                                        class: "text-[10px] text-muted-foreground hover:text-foreground",
                                        onclick: move |_| {
                                            doc.write().background_color = None;
                                            sync_to_state();
                                        },
                                        "Reset"
                                    }
                                }
                                div { class: "flex items-center gap-1.5 flex-wrap",
                                    input {
                                        r#type: "color",
                                        class: "h-5 w-5 rounded border-none bg-transparent cursor-pointer p-0",
                                        value: "{canvas_bg}",
                                        oninput: move |e| {
                                            doc.write().background_color = Some(e.value());
                                            sync_to_state();
                                        },
                                    }
                                    for sw in SWATCH_COLORS {
                                        button {
                                            r#type: "button",
                                            style: "background-color: {sw};",
                                            class: "h-4 w-4 rounded-full border border-border/80 hover:scale-110 transition-transform",
                                            onclick: move |_| {
                                                doc.write().background_color = Some(sw.to_string());
                                                sync_to_state();
                                            },
                                        }
                                    }
                                }
                                Button {
                                    variant: if show_grid { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                    size: ButtonSize::Sm,
                                    class: "w-full h-7 text-xs",
                                    onclick: move |_| {
                                        let cur = doc.read().show_grid;
                                        doc.write().show_grid = !cur;
                                        sync_to_state();
                                    },
                                    if show_grid { "Dot Grid: Visible" } else { "Dot Grid: Hidden" }
                                }
                            }
                        },
                    }
                }

                // Figma UI3 Floating Bottom Tool Dock
                {
                    let move_active = matches!(current_tool, CanvasTool::Select | CanvasTool::Pan);
                    let move_icon_tool = if move_active { current_tool } else { last_move_tool() };
                    let frame_active = current_tool == CanvasTool::RoundedRect;
                    let shape_active = matches!(current_tool, CanvasTool::Rect | CanvasTool::Ellipse | CanvasTool::Diamond);
                    let shape_icon_tool = if shape_active { current_tool } else { last_shape_tool() };
                    let conn_active = matches!(current_tool, CanvasTool::Line | CanvasTool::Arrow);
                    let conn_icon_tool = if conn_active { current_tool } else { last_conn_tool() };
                    let text_active = current_tool == CanvasTool::Text;
                    let open_menu = dock_menu();

                    rsx! {
                        div { class: "absolute bottom-4 left-1/2 -translate-x-1/2 z-30 flex items-center gap-1 rounded-2xl border border-white/10 bg-[#2c2c2c]/95 px-2 py-1.5 shadow-2xl backdrop-blur text-zinc-200",

                            // Group 1: Move / Hand
                            div { class: "relative flex items-center",
                                button {
                                    r#type: "button",
                                    title: "Move (V) / Hand (H)",
                                    class: if move_active {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white"
                                    } else {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10"
                                    },
                                    onclick: move |_| {
                                        dock_menu.set(None);
                                        tool.set(move_icon_tool);
                                    },
                                    ToolIcon { tool: move_icon_tool }
                                }
                                button {
                                    r#type: "button",
                                    title: "Move & Hand tools",
                                    class: "h-8 w-4 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white",
                                    onclick: move |_| {
                                        dock_menu.set(if open_menu == Some("move") { None } else { Some("move") });
                                    },
                                    svg { width: "10", height: "10", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.2",
                                        polyline { points: "6 9 12 15 18 9" }
                                    }
                                }
                                if open_menu == Some("move") {
                                    div { class: "absolute bottom-11 left-0 min-w-36 rounded-xl border border-white/10 bg-[#2c2c2c] p-1 shadow-xl text-xs",
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_move_tool.set(CanvasTool::Select);
                                                tool.set(CanvasTool::Select);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Select } "Move" }
                                            span { class: "text-[10px] opacity-70", "V" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_move_tool.set(CanvasTool::Pan);
                                                tool.set(CanvasTool::Pan);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Pan } "Hand tool" }
                                            span { class: "text-[10px] opacity-70", "H" }
                                        }
                                    }
                                }
                            }

                            // Group 2: Frame / Rounded Box
                            button {
                                r#type: "button",
                                title: "Frame / Rounded Box",
                                class: if frame_active {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white"
                                } else {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10"
                                },
                                onclick: move |_| {
                                    dock_menu.set(None);
                                    tool.set(CanvasTool::RoundedRect);
                                },
                                ToolIcon { tool: CanvasTool::RoundedRect }
                            }

                            // Group 3: Shapes
                            div { class: "relative flex items-center",
                                button {
                                    r#type: "button",
                                    title: "Shapes (R / O)",
                                    class: if shape_active {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white"
                                    } else {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10"
                                    },
                                    onclick: move |_| {
                                        dock_menu.set(None);
                                        tool.set(shape_icon_tool);
                                    },
                                    ToolIcon { tool: shape_icon_tool }
                                }
                                button {
                                    r#type: "button",
                                    title: "More shapes",
                                    class: "h-8 w-4 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white",
                                    onclick: move |_| {
                                        dock_menu.set(if open_menu == Some("shape") { None } else { Some("shape") });
                                    },
                                    svg { width: "10", height: "10", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.2",
                                        polyline { points: "6 9 12 15 18 9" }
                                    }
                                }
                                if open_menu == Some("shape") {
                                    div { class: "absolute bottom-11 left-0 min-w-40 rounded-xl border border-white/10 bg-[#2c2c2c] p-1 shadow-xl text-xs",
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_shape_tool.set(CanvasTool::Rect);
                                                tool.set(CanvasTool::Rect);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Rect } "Rectangle" }
                                            span { class: "text-[10px] opacity-70", "R" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_shape_tool.set(CanvasTool::Ellipse);
                                                tool.set(CanvasTool::Ellipse);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Ellipse } "Ellipse" }
                                            span { class: "text-[10px] opacity-70", "O" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_shape_tool.set(CanvasTool::Diamond);
                                                tool.set(CanvasTool::Diamond);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Diamond } "Diamond" }
                                        }
                                    }
                                }
                            }

                            // Group 4: Connectors (Line / Arrow)
                            div { class: "relative flex items-center",
                                button {
                                    r#type: "button",
                                    title: "Line (L) / Arrow (A)",
                                    class: if conn_active {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white"
                                    } else {
                                        "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10"
                                    },
                                    onclick: move |_| {
                                        dock_menu.set(None);
                                        tool.set(conn_icon_tool);
                                    },
                                    ToolIcon { tool: conn_icon_tool }
                                }
                                button {
                                    r#type: "button",
                                    title: "Line & Arrow tools",
                                    class: "h-8 w-4 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white",
                                    onclick: move |_| {
                                        dock_menu.set(if open_menu == Some("conn") { None } else { Some("conn") });
                                    },
                                    svg { width: "10", height: "10", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.2",
                                        polyline { points: "6 9 12 15 18 9" }
                                    }
                                }
                                if open_menu == Some("conn") {
                                    div { class: "absolute bottom-11 left-0 min-w-36 rounded-xl border border-white/10 bg-[#2c2c2c] p-1 shadow-xl text-xs",
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_conn_tool.set(CanvasTool::Line);
                                                tool.set(CanvasTool::Line);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Line } "Line" }
                                            span { class: "text-[10px] opacity-70", "L" }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff] hover:text-white",
                                            onclick: move |_| {
                                                last_conn_tool.set(CanvasTool::Arrow);
                                                tool.set(CanvasTool::Arrow);
                                                dock_menu.set(None);
                                            },
                                            span { class: "flex items-center gap-2", ToolIcon { tool: CanvasTool::Arrow } "Arrow" }
                                            span { class: "text-[10px] opacity-70", "A" }
                                        }
                                    }
                                }
                            }

                            // Group 5: Text
                            button {
                                r#type: "button",
                                title: "Text (T)",
                                class: if text_active {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white"
                                } else {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10"
                                },
                                onclick: move |_| {
                                    dock_menu.set(None);
                                    tool.set(CanvasTool::Text);
                                },
                                ToolIcon { tool: CanvasTool::Text }
                            }

                            // Group 6: Insert Image
                            button {
                                r#type: "button",
                                title: "Add Image",
                                class: "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-200 hover:bg-white/10",
                                onclick: move |_| {
                                    dock_menu.set(None);
                                    if let Some(src) = pick_image_data_uri() {
                                        let z = zoom().max(0.25);
                                        let p = pan();
                                        let wx = (-p.x + 220.0) / z;
                                        let wy = (-p.y + 140.0) / z;
                                        let id = next_id("img");
                                        doc.write().nodes.push(CanvasNode::new(
                                            id.clone(),
                                            CanvasNodeKind::Image { src },
                                            wx,
                                            wy,
                                            260.0,
                                            180.0,
                                        ));
                                        selected_node.set(Some(id));
                                        selected_edge.set(None);
                                        tool.set(CanvasTool::Select);
                                        sync_to_state();
                                    }
                                },
                                svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                                    circle { cx: "8.5", cy: "8.5", r: "1.5" }
                                    polyline { points: "21 15 16 10 5 21" }
                                }
                            }

                            div { class: "h-6 w-px bg-white/15 mx-1" }

                            // Dot Grid Toggle
                            button {
                                r#type: "button",
                                title: "Toggle Dot Grid",
                                class: if show_grid {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#3b3b3b] text-zinc-100 shadow-sm"
                                } else {
                                    "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-400 hover:text-white"
                                },
                                onclick: move |_| {
                                    let cur = doc.read().show_grid;
                                    doc.write().show_grid = !cur;
                                    sync_to_state();
                                },
                                svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                                    rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                                    rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                                    rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
                                    rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
