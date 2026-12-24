use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;
use mindvault_core::{
    ArrowKind, CanvasDocument, CanvasEdge, CanvasNode, CanvasNodeKind, DocumentKind, EdgeStyle,
    Rect, Vec2, VectorShape, edge_svg_path,
};
use ui::icons::{ArrowLeftIcon, PlusIcon};

use crate::state::{ActivePage, WebState};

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
    Panning { last_client: Vec2 },
    MovingNode { node_id: String, last_client: Vec2 },
    ResizingNode { node_id: String, handle: ResizeHandle, last_client: Vec2 },
    CreatingShape { tool: CanvasTool, start_world: Vec2, curr_world: Vec2, start_client: Vec2 },
    DrawingConnector { arrow_kind: ArrowKind, from_node: Option<String>, start_world: Vec2, curr_world: Vec2, start_client: Vec2 },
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
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{prefix}-{n}")
}

fn shape_from_tool(tool: CanvasTool) -> Option<(CanvasNodeKind, f64, f64)> {
    match tool {
        CanvasTool::Rect => Some((CanvasNodeKind::Shape { shape: VectorShape::Rectangle, label: String::new() }, 180.0, 110.0)),
        CanvasTool::RoundedRect => Some((CanvasNodeKind::Shape { shape: VectorShape::RoundedRect, label: String::new() }, 200.0, 120.0)),
        CanvasTool::Ellipse => Some((CanvasNodeKind::Shape { shape: VectorShape::Ellipse, label: String::new() }, 140.0, 140.0)),
        CanvasTool::Diamond => Some((CanvasNodeKind::Shape { shape: VectorShape::Diamond, label: String::new() }, 160.0, 120.0)),
        CanvasTool::Text => Some((CanvasNodeKind::Text { text: "Text".to_string() }, 160.0, 40.0)),
        _ => None,
    }
}

#[component]
fn ToolIcon(tool: CanvasTool) -> Element {
    match tool {
        CanvasTool::Select => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: "M4 4l7 17 2.5-6.5L20 12 4 4z" }
            }
        },
        CanvasTool::Pan => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: "M18 11V6a2 2 0 0 0-4 0v4M14 10V4a2 2 0 0 0-4 0v6M10 10.5V6a2 2 0 0 0-4 0v8M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-5.9-2.4L3.3 16.5a2 2 0 0 1 2.8-2.8L8 15" }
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
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                polygon { points: "12,3 21,12 12,21 3,12" }
            }
        },
        CanvasTool::Text => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                path { d: "M4 6h16M12 6v13M9 19h6" }
            }
        },
        CanvasTool::Line => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                line { x1: "5", y1: "19", x2: "19", y2: "5" }
            }
        },
        CanvasTool::Arrow => rsx! {
            svg { width: "14", height: "14", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                line { x1: "5", y1: "19", x2: "19", y2: "5" }
                polyline { points: "9 5 19 5 19 15" }
            }
        },
    }
}

/// Interactive pure-Rust SVG Vector Canvas for Orynthia Web.
#[component]
pub fn CanvasView() -> Element {
    let mut state = use_context::<WebState>();
    let active_note = state.active_note();
    let is_canvas = active_note.as_ref().is_some_and(|n| n.kind == DocumentKind::Canvas);
    let active_path = active_note.as_ref().map(|n| n.path.clone());
    let source_text = active_note.as_ref().map(|n| n.content.clone()).unwrap_or_default();
    let dark = (state.dark_mode)();

    let mut loaded_path = use_signal(|| Option::<String>::None);
    let mut title_draft = use_signal(String::new);
    let mut doc = use_signal(|| CanvasDocument::from_json(&source_text));
    let mut pan = use_signal(|| Vec2::new(80.0, 60.0));
    let mut zoom = use_signal(|| 1.0_f64);
    let mut tool = use_signal(|| CanvasTool::Select);
    let mut selected_node = use_signal(|| Option::<String>::None);
    let mut selected_edge = use_signal(|| Option::<String>::None);
    let mut editing_node = use_signal(|| Option::<String>::None);
    let mut editing_text = use_signal(String::new);
    let mut drag_action = use_signal(|| DragAction::None);
    let mut right_sheet = use_signal(|| Option::<RightClickSheet>::None);
    let mut dock_menu = use_signal(|| Option::<&'static str>::None);
    let mut last_shape_tool = use_signal(|| CanvasTool::Rect);
    let mut last_conn_tool = use_signal(|| CanvasTool::Arrow);

    if is_canvas && loaded_path() != active_path {
        loaded_path.set(active_path.clone());
        title_draft.set(active_note.as_ref().map(|n| n.title.clone()).unwrap_or_default());
        doc.set(CanvasDocument::from_json(&source_text));
        selected_node.set(None);
        selected_edge.set(None);
        editing_node.set(None);
        right_sheet.set(None);
    }

    let mut sync_to_state = move || {
        if is_canvas {
            state.update_active_content(doc.read().to_json());
        }
    };

    let current_pan = pan();
    let current_zoom = zoom();
    let current_tool = tool();
    let current_sel_node = selected_node();
    let current_sel_edge = selected_edge();
    let current_editing = editing_node();
    let current_drag = drag_action();
    let current_sheet = right_sheet();

    let viewport_rect = Rect::new(
        -current_pan.x / current_zoom - 300.0,
        -current_pan.y / current_zoom - 300.0,
        2400.0 / current_zoom + 600.0,
        1600.0 / current_zoom + 600.0,
    );

    let doc_read = doc.read();
    let visible_nodes: Vec<CanvasNode> = doc_read.visible_nodes(viewport_rect).into_iter().cloned().collect();
    let rendered_edges: Vec<(CanvasEdge, String, Vec2)> = doc_read
        .edges
        .iter()
        .filter_map(|e| edge_svg_path(&doc_read, e).map(|(p, m)| (e.clone(), p, m)))
        .collect();
    let editing_node_data = current_editing.as_deref().and_then(|id| doc_read.node_by_id(id)).cloned();
    let sheet_node_data = match &current_sheet {
        Some(RightClickSheet::Node { id, .. }) => doc_read.node_by_id(id).cloned(),
        _ => None,
    };
    let sheet_edge_data = match &current_sheet {
        Some(RightClickSheet::Edge { id, .. }) => doc_read.edges.iter().find(|e| e.id == *id).cloned(),
        _ => None,
    };
    let canvas_bg = doc_read.background_color.clone().unwrap_or_else(|| {
        if dark { "#111318".to_string() } else { "#f1f5f9".to_string() }
    });
    let show_grid = doc_read.show_grid;
    let total_nodes = doc_read.nodes.len();
    let total_edges = doc_read.edges.len();
    drop(doc_read);

    let grid_step = (24.0 * current_zoom).max(8.0);
    let grid_dot_color = if dark { "#262933" } else { "#cbd5e1" };
    let default_edge_stroke = if dark { "#94a3b8" } else { "#475569" };
    let figma_blue = "#0d99ff";
    let zoom_pct = (current_zoom * 100.0).round() as i32;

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
                match e.key() {
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("v") => tool.set(CanvasTool::Select),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("h") => tool.set(CanvasTool::Pan),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("r") => tool.set(CanvasTool::Rect),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("o") => tool.set(CanvasTool::Ellipse),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("t") => tool.set(CanvasTool::Text),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("l") => tool.set(CanvasTool::Line),
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("a") => tool.set(CanvasTool::Arrow),
                    Key::Escape => {
                        right_sheet.set(None);
                        dock_menu.set(None);
                        selected_node.set(None);
                        selected_edge.set(None);
                        tool.set(CanvasTool::Select);
                    }
                    Key::Delete | Key::Backspace => {
                        if let Some(nid) = selected_node() {
                            let mut d = doc.write();
                            d.nodes.retain(|n| n.id != nid);
                            d.edges.retain(|ed| ed.from_node != nid && ed.to_node != nid);
                            drop(d);
                            selected_node.set(None);
                            right_sheet.set(None);
                            sync_to_state();
                        } else if let Some(eid) = selected_edge() {
                            doc.write().edges.retain(|ed| ed.id != eid);
                            selected_edge.set(None);
                            right_sheet.set(None);
                            sync_to_state();
                        }
                    }
                    _ => {}
                }
            },

            // Minimal Header
            div { class: "h-9 shrink-0 border-b border-border bg-sidebar/95 px-3 flex items-center justify-between gap-2",
                div { class: "flex items-center gap-2 min-w-0",
                    button {
                        r#type: "button",
                        class: "h-7 px-2 rounded-md inline-flex items-center gap-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        ArrowLeftIcon { size: 13 }
                        "Notes"
                    }
                    div { class: "h-4 w-px bg-border" }
                    if let Some(old_p) = active_path.clone() {
                        input {
                            r#type: "text",
                            class: "min-w-28 max-w-48 rounded px-1.5 py-0.5 bg-transparent hover:bg-muted/60 focus:bg-muted/80 focus:ring-1 focus:ring-primary text-xs font-medium text-foreground outline-none",
                            value: "{title_draft}",
                            oninput: move |e| {
                                let val = e.value();
                                title_draft.set(val.clone());
                                state.rename_note(&old_p, &val);
                                loaded_path.set(state.active_note().map(|n| n.path));
                            },
                        }
                    }
                    button {
                        r#type: "button",
                        class: "h-7 px-2 rounded-md inline-flex items-center gap-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground",
                        onclick: move |_| state.create_untitled_canvas(),
                        PlusIcon { size: 12 }
                        "New"
                    }
                }
                div { class: "flex items-center gap-1 text-xs",
                    button { r#type: "button", class: "h-7 w-7 rounded hover:bg-accent", onclick: move |_| zoom.set((zoom() - 0.15).clamp(0.25, 4.0)), "-" }
                    span { class: "w-10 text-center text-[11px] font-mono text-muted-foreground", "{zoom_pct}%" }
                    button { r#type: "button", class: "h-7 w-7 rounded hover:bg-accent", onclick: move |_| zoom.set((zoom() + 0.15).clamp(0.25, 4.0)), "+" }
                    button { r#type: "button", class: "h-7 px-2 rounded hover:bg-accent text-xs", onclick: move |_| { pan.set(Vec2::new(80.0, 60.0)); zoom.set(1.0); }, "100%" }
                }
            }

            // Infinite Artboard
            div {
                class: "relative flex-1 min-w-0 min-h-0 overflow-hidden",
                style: "background-color: {canvas_bg};",

                svg {
                    class: "w-full h-full block",
                    style: if current_tool == CanvasTool::Pan { "cursor: grab;" } else if current_tool == CanvasTool::Select { "cursor: default;" } else { "cursor: crosshair;" },
                    onmousemove: move |e: MouseEvent| {
                        let c = e.client_coordinates();
                        let curr = Vec2::new(c.x, c.y);
                        let z = zoom().max(0.25);
                        match drag_action() {
                            DragAction::None => {}
                            DragAction::Panning { last_client } => {
                                let p = pan();
                                pan.set(Vec2::new(p.x + (curr.x - last_client.x), p.y + (curr.y - last_client.y)));
                                drag_action.set(DragAction::Panning { last_client: curr });
                            }
                            DragAction::MovingNode { node_id, last_client } => {
                                let dx = (curr.x - last_client.x) / z;
                                let dy = (curr.y - last_client.y) / z;
                                if let Some(node) = doc.write().node_by_id_mut(&node_id) {
                                    node.x += dx;
                                    node.y += dy;
                                }
                                drag_action.set(DragAction::MovingNode { node_id, last_client: curr });
                            }
                            DragAction::ResizingNode { node_id, handle, last_client } => {
                                let dx = (curr.x - last_client.x) / z;
                                let dy = (curr.y - last_client.y) / z;
                                if let Some(node) = doc.write().node_by_id_mut(&node_id) {
                                    match handle {
                                        ResizeHandle::E => node.width = (node.width + dx).max(24.0),
                                        ResizeHandle::W => { let nw = (node.width - dx).max(24.0); node.x += node.width - nw; node.width = nw; }
                                        ResizeHandle::S => node.height = (node.height + dy).max(20.0),
                                        ResizeHandle::N => { let nh = (node.height - dy).max(20.0); node.y += node.height - nh; node.height = nh; }
                                        ResizeHandle::Se => { node.width = (node.width + dx).max(24.0); node.height = (node.height + dy).max(20.0); }
                                        ResizeHandle::Sw => { let nw = (node.width - dx).max(24.0); node.x += node.width - nw; node.width = nw; node.height = (node.height + dy).max(20.0); }
                                        ResizeHandle::Ne => { node.width = (node.width + dx).max(24.0); let nh = (node.height - dy).max(20.0); node.y += node.height - nh; node.height = nh; }
                                        ResizeHandle::Nw => { let nw = (node.width - dx).max(24.0); let nh = (node.height - dy).max(20.0); node.x += node.width - nw; node.y += node.height - nh; node.width = nw; node.height = nh; }
                                    }
                                }
                                drag_action.set(DragAction::ResizingNode { node_id, handle, last_client: curr });
                            }
                            DragAction::CreatingShape { tool: t, start_world, start_client, .. } => {
                                let curr_world = Vec2::new(start_world.x + (curr.x - start_client.x) / z, start_world.y + (curr.y - start_client.y) / z);
                                drag_action.set(DragAction::CreatingShape { tool: t, start_world, curr_world, start_client });
                            }
                            DragAction::DrawingConnector { arrow_kind, from_node, start_world, start_client, .. } => {
                                let curr_world = Vec2::new(start_world.x + (curr.x - start_client.x) / z, start_world.y + (curr.y - start_client.y) / z);
                                drag_action.set(DragAction::DrawingConnector { arrow_kind, from_node, start_world, curr_world, start_client });
                            }
                        }
                    },
                    onmouseup: move |_| {
                        match drag_action() {
                            DragAction::MovingNode { .. } | DragAction::ResizingNode { .. } => sync_to_state(),
                            DragAction::CreatingShape { tool: t, start_world, curr_world, .. } => {
                                if let Some((kind, dw, dh)) = shape_from_tool(t) {
                                    let rw = (curr_world.x - start_world.x).abs();
                                    let rh = (curr_world.y - start_world.y).abs();
                                    let (x, y, w, h) = if rw < 8.0 && rh < 8.0 {
                                        (start_world.x, start_world.y, dw, dh)
                                    } else {
                                        (start_world.x.min(curr_world.x), start_world.y.min(curr_world.y), rw.max(24.0), rh.max(20.0))
                                    };
                                    let id = next_id("node");
                                    doc.write().nodes.push(CanvasNode::new(id.clone(), kind, x, y, w, h));
                                    selected_node.set(Some(id));
                                    selected_edge.set(None);
                                    tool.set(CanvasTool::Select);
                                    sync_to_state();
                                }
                            }
                            DragAction::DrawingConnector { arrow_kind, from_node, start_world, curr_world, .. }
                                if start_world.distance(curr_world) >= 8.0 =>
                            {
                                let mut d = doc.write();
                                let to_nid = d.hit_test_node(curr_world).map(|n| n.id.clone());
                                let edge = if let (Some(fid), Some(tid)) = (from_node, to_nid) {
                                    if fid != tid {
                                        d.node_by_id(&fid).zip(d.node_by_id(&tid)).map(|(f, t)| {
                                            let (fs, ts) = CanvasDocument::auto_sides(f, t);
                                            CanvasEdge::new_connected(next_id("edge"), fid, fs, tid, ts, arrow_kind, EdgeStyle::Curved)
                                        })
                                    } else { None }
                                } else {
                                    Some(CanvasEdge::new_free(next_id("edge"), start_world, curr_world, arrow_kind))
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
                        zoom.set((zoom() * if dy < 0.0 { 1.08 } else { 0.92 }).clamp(0.25, 4.0));
                    },

                    defs {
                        pattern {
                            id: "web-dot-grid",
                            width: "{grid_step}",
                            height: "{grid_step}",
                            x: "{current_pan.x}",
                            y: "{current_pan.y}",
                            pattern_units: "userSpaceOnUse",
                            circle { cx: "1.5", cy: "1.5", r: "1.2", fill: "{grid_dot_color}" }
                        }
                        marker {
                            id: "web-arrow-end", view_box: "0 0 10 10", ref_x: "8.5", ref_y: "5",
                            marker_width: "6.5", marker_height: "6.5", orient: "auto-start-reverse",
                            path { d: "M 0 1.5 L 9 5 L 0 8.5 z", fill: "context-stroke" }
                        }
                        marker {
                            id: "web-arrow-start", view_box: "0 0 10 10", ref_x: "1.5", ref_y: "5",
                            marker_width: "6.5", marker_height: "6.5", orient: "auto-start-reverse",
                            path { d: "M 10 1.5 L 1 5 L 10 8.5 z", fill: "context-stroke" }
                        }
                    }

                    rect {
                        x: "0", y: "0", width: "100%", height: "100%",
                        fill: if show_grid { "url(#web-dot-grid)" } else { "transparent" },
                        oncontextmenu: move |e: MouseEvent| {
                            e.prevent_default();
                            e.stop_propagation();
                            let c = e.client_coordinates();
                            right_sheet.set(Some(RightClickSheet::Canvas { x: c.x, y: c.y }));
                        },
                        onmousedown: move |e: MouseEvent| {
                            let c = e.client_coordinates();
                            let el = e.element_coordinates();
                            let client_pt = Vec2::new(c.x, c.y);
                            let p = pan();
                            let z = zoom().max(0.25);
                            let world_pt = Vec2::new((el.x - p.x) / z, (el.y - p.y) / z);
                            selected_node.set(None);
                            selected_edge.set(None);
                            right_sheet.set(None);
                            dock_menu.set(None);
                            match current_tool {
                                CanvasTool::Select | CanvasTool::Pan => drag_action.set(DragAction::Panning { last_client: client_pt }),
                                CanvasTool::Rect | CanvasTool::RoundedRect | CanvasTool::Ellipse | CanvasTool::Diamond | CanvasTool::Text => {
                                    drag_action.set(DragAction::CreatingShape { tool: current_tool, start_world: world_pt, curr_world: world_pt, start_client: client_pt });
                                }
                                CanvasTool::Line => drag_action.set(DragAction::DrawingConnector { arrow_kind: ArrowKind::None, from_node: None, start_world: world_pt, curr_world: world_pt, start_client: client_pt }),
                                CanvasTool::Arrow => drag_action.set(DragAction::DrawingConnector { arrow_kind: ArrowKind::End, from_node: None, start_world: world_pt, curr_world: world_pt, start_client: client_pt }),
                            }
                        },
                    }

                    g {
                        transform: "translate({current_pan.x}, {current_pan.y}) scale({current_zoom})",

                        for (edge, path_d, _) in rendered_edges {
                            {
                                let eid = edge.id.clone();
                                let eid_ctx = eid.clone();
                                let is_sel = current_sel_edge.as_deref() == Some(eid.as_str());
                                let stroke_col = if is_sel { figma_blue.to_string() } else { edge.stroke_color.clone().unwrap_or_else(|| default_edge_stroke.to_string()) };
                                let marker_end = if edge.arrow_kind == ArrowKind::None { "none" } else { "url(#web-arrow-end)" };
                                let marker_start = if edge.arrow_kind == ArrowKind::Both { "url(#web-arrow-start)" } else { "none" };
                                rsx! {
                                    g {
                                        path {
                                            d: "{path_d}", fill: "none", stroke: "transparent", stroke_width: "14", style: "cursor: pointer;",
                                            oncontextmenu: move |e: MouseEvent| {
                                                e.prevent_default(); e.stop_propagation();
                                                let c = e.client_coordinates();
                                                selected_node.set(None);
                                                selected_edge.set(Some(eid_ctx.clone()));
                                                right_sheet.set(Some(RightClickSheet::Edge { id: eid_ctx.clone(), x: c.x, y: c.y }));
                                            },
                                            onmousedown: move |e: MouseEvent| {
                                                e.stop_propagation();
                                                right_sheet.set(None);
                                                selected_node.set(None);
                                                selected_edge.set(Some(eid.clone()));
                                            },
                                        }
                                        path {
                                            d: "{path_d}", fill: "none", stroke: "{stroke_col}",
                                            stroke_width: "{edge.stroke_width}",
                                            stroke_dasharray: if edge.dashed { "6 4" } else { "none" },
                                            marker_start: "{marker_start}", marker_end: "{marker_end}", pointer_events: "none",
                                        }
                                    }
                                }
                            }
                        }

                        for node in visible_nodes {
                            {
                                let nid = node.id.clone();
                                let nid_ctx = nid.clone();
                                let nid_dbl = nid.clone();
                                let nid_se = nid.clone();
                                let is_sel = current_sel_node.as_deref() == Some(nid.as_str());
                                let fill_col = node.effective_fill(dark);
                                let border_col = if is_sel { figma_blue.to_string() } else { node.effective_border(dark) };
                                let text_col = node.effective_text_color(dark);
                                let title_text = node.title_or_text().to_string();
                                let x = node.x; let y = node.y; let w = node.width; let h = node.height;
                                let cx = x + w * 0.5; let cy = y + h * 0.5;
                                let radius = node.border_radius.unwrap_or(8.0);
                                let node_center = node.center();

                                rsx! {
                                    g {
                                        key: "{node.id}",
                                        opacity: "{node.opacity}",
                                        style: "cursor: move;",
                                        oncontextmenu: move |e: MouseEvent| {
                                            e.prevent_default(); e.stop_propagation();
                                            let c = e.client_coordinates();
                                            selected_edge.set(None);
                                            selected_node.set(Some(nid_ctx.clone()));
                                            right_sheet.set(Some(RightClickSheet::Node { id: nid_ctx.clone(), x: c.x, y: c.y }));
                                        },
                                        onmousedown: move |e: MouseEvent| {
                                            e.stop_propagation();
                                            right_sheet.set(None);
                                            let c = e.client_coordinates();
                                            let pt = Vec2::new(c.x, c.y);
                                            match current_tool {
                                                CanvasTool::Line => drag_action.set(DragAction::DrawingConnector { arrow_kind: ArrowKind::None, from_node: Some(nid.clone()), start_world: node_center, curr_world: node_center, start_client: pt }),
                                                CanvasTool::Arrow => drag_action.set(DragAction::DrawingConnector { arrow_kind: ArrowKind::End, from_node: Some(nid.clone()), start_world: node_center, curr_world: node_center, start_client: pt }),
                                                _ => {
                                                    selected_edge.set(None);
                                                    selected_node.set(Some(nid.clone()));
                                                    drag_action.set(DragAction::MovingNode { node_id: nid.clone(), last_client: pt });
                                                }
                                            }
                                        },
                                        ondoubleclick: move |e: MouseEvent| {
                                            e.stop_propagation();
                                            editing_text.set(title_text.clone());
                                            editing_node.set(Some(nid_dbl.clone()));
                                        },

                                        match &node.kind {
                                            CanvasNodeKind::Shape { shape: VectorShape::Ellipse, .. } => rsx! {
                                                ellipse { cx: "{cx}", cy: "{cy}", rx: "{w * 0.5}", ry: "{h * 0.5}", fill: "{fill_col}", stroke: "{border_col}", stroke_width: "{node.border_width}" }
                                            },
                                            CanvasNodeKind::Shape { shape: VectorShape::Diamond, .. } => {
                                                let pts = format!("{cx},{y} {rx},{cy} {cx},{by} {x},{cy}", rx = x + w, by = y + h);
                                                rsx! { polygon { points: "{pts}", fill: "{fill_col}", stroke: "{border_col}", stroke_width: "{node.border_width}" } }
                                            }
                                            _ => rsx! {
                                                rect { x: "{x}", y: "{y}", width: "{w}", height: "{h}", rx: "{radius}", ry: "{radius}", fill: "{fill_col}", stroke: "{border_col}", stroke_width: "{node.border_width}" }
                                            },
                                        }

                                        if current_editing.as_deref() != Some(node.id.as_str()) && !title_text.is_empty() {
                                            text {
                                                x: "{cx}", y: "{cy + 4.0}", text_anchor: "middle",
                                                font_size: "{node.font_size}", fill: "{text_col}", pointer_events: "none",
                                                "{title_text}"
                                            }
                                        }

                                        if is_sel {
                                            rect { x: "{x}", y: "{y}", width: "{w}", height: "{h}", fill: "none", stroke: "{figma_blue}", stroke_width: "1.2", pointer_events: "none" }
                                            rect {
                                                x: "{x + w - 4.0}", y: "{y + h - 4.0}", width: "8", height: "8", rx: "1",
                                                fill: "#ffffff", stroke: "{figma_blue}", stroke_width: "1.5", style: "cursor: nwse-resize;",
                                                onmousedown: move |e: MouseEvent| {
                                                    e.stop_propagation();
                                                    let c = e.client_coordinates();
                                                    drag_action.set(DragAction::ResizingNode { node_id: nid_se.clone(), handle: ResizeHandle::Se, last_client: Vec2::new(c.x, c.y) });
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        match current_drag {
                            DragAction::CreatingShape { start_world, curr_world, .. } => {
                                let px = start_world.x.min(curr_world.x);
                                let py = start_world.y.min(curr_world.y);
                                let pw = (curr_world.x - start_world.x).abs();
                                let ph = (curr_world.y - start_world.y).abs();
                                rsx! { rect { x: "{px}", y: "{py}", width: "{pw}", height: "{ph}", fill: "rgba(13, 153, 255, 0.12)", stroke: "{figma_blue}", stroke_width: "1.5", pointer_events: "none" } }
                            }
                            DragAction::DrawingConnector { start_world, curr_world, .. } => rsx! {
                                line { x1: "{start_world.x}", y1: "{start_world.y}", x2: "{curr_world.x}", y2: "{curr_world.y}", stroke: "{figma_blue}", stroke_width: "2", stroke_dasharray: "5 3", pointer_events: "none" }
                            },
                            _ => rsx! {},
                        }
                    }
                }

                if let Some(enode) = editing_node_data {
                    {
                        let left = enode.x * current_zoom + current_pan.x;
                        let top = enode.y * current_zoom + current_pan.y;
                        let width = (enode.width * current_zoom).max(120.0);
                        let height = (enode.height * current_zoom).max(44.0);
                        let eid = enode.id.clone();
                        rsx! {
                            textarea {
                                style: "left: {left}px; top: {top}px; width: {width}px; height: {height}px;",
                                class: "absolute z-30 rounded border-2 border-[#0d99ff] bg-background/95 p-2 text-xs text-foreground outline-none resize-none shadow-lg",
                                value: "{editing_text}", autofocus: true,
                                oninput: move |e| editing_text.set(e.value()),
                                onblur: move |_| {
                                    if let Some(n) = doc.write().node_by_id_mut(&eid) { n.set_text(editing_text()); }
                                    editing_node.set(None);
                                    sync_to_state();
                                },
                            }
                        }
                    }
                }

                if total_nodes == 0 && total_edges == 0 {
                    div { class: "pointer-events-none absolute inset-0 flex items-center justify-center",
                        p { class: "text-xs text-muted-foreground/70", "Pick a tool below and drag to draw · Right-click any shape to style" }
                    }
                }

                if let Some(sheet) = current_sheet {
                    match sheet {
                        RightClickSheet::Node { x: sx, y: sy, .. } => {
                            if let Some(sel) = sheet_node_data {
                                let sid = sel.id.clone();
                                let sid_fill = sid.clone();
                                let sid_border = sid.clone();
                                let sid_bw = sid.clone();
                                let sid_del = sid.clone();
                                let cur_fill = sel.effective_fill(dark);
                                let cur_border = sel.effective_border(dark);
                                rsx! {
                                    div {
                                        style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                        class: "z-50 w-56 rounded-xl border border-border bg-popover/95 p-3 shadow-2xl space-y-2.5 text-xs",
                                        onmousedown: move |e: MouseEvent| e.stop_propagation(),
                                        div { class: "flex items-center justify-between pb-1 border-b border-border/60",
                                            span { class: "font-semibold", "Edit Shape" }
                                            button { r#type: "button", class: "text-muted-foreground hover:text-destructive", onclick: move |_| {
                                                let mut d = doc.write();
                                                d.nodes.retain(|n| n.id != sid_del);
                                                d.edges.retain(|ed| ed.from_node != sid_del && ed.to_node != sid_del);
                                                drop(d);
                                                selected_node.set(None);
                                                right_sheet.set(None);
                                                sync_to_state();
                                            }, "×" }
                                        }
                                        div { class: "flex items-center gap-2",
                                            span { class: "text-[11px] text-muted-foreground w-12", "Fill" }
                                            input { r#type: "color", class: "h-5 w-6 bg-transparent cursor-pointer", value: if cur_fill == "transparent" { "#18181b" } else { "{cur_fill}" }, oninput: move |e| {
                                                if let Some(n) = doc.write().node_by_id_mut(&sid_fill) { n.fill_color = Some(e.value()); }
                                                sync_to_state();
                                            } }
                                        }
                                        div { class: "flex items-center gap-2",
                                            span { class: "text-[11px] text-muted-foreground w-12", "Border" }
                                            input { r#type: "color", class: "h-5 w-6 bg-transparent cursor-pointer", value: if cur_border == "transparent" { "#6366f1" } else { "{cur_border}" }, oninput: move |e| {
                                                if let Some(n) = doc.write().node_by_id_mut(&sid_border) { n.border_color = Some(e.value()); if n.border_width <= 0.0 { n.border_width = 1.5; } }
                                                sync_to_state();
                                            } }
                                            input { r#type: "number", min: "0", max: "24", step: "0.5", class: "w-14 rounded bg-muted/60 px-1.5 py-0.5 text-[11px] outline-none", value: "{sel.border_width}", oninput: move |e| {
                                                if let Ok(v) = e.value().parse::<f64>() { if let Some(n) = doc.write().node_by_id_mut(&sid_bw) { n.border_width = v.clamp(0.0, 24.0); } sync_to_state(); }
                                            } }
                                        }
                                    }
                                }
                            } else { rsx! {} }
                        }
                        RightClickSheet::Edge { x: sx, y: sy, .. } => {
                            if let Some(edge) = sheet_edge_data {
                                let eid_del = edge.id.clone();
                                rsx! {
                                    div {
                                        style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                        class: "z-50 w-44 rounded-xl border border-border bg-popover/95 p-2.5 shadow-2xl space-y-2 text-xs",
                                        onmousedown: move |e: MouseEvent| e.stop_propagation(),
                                        button { r#type: "button", class: "w-full rounded bg-destructive/15 text-destructive py-1 text-xs", onclick: move |_| {
                                            doc.write().edges.retain(|ed| ed.id != eid_del);
                                            selected_edge.set(None);
                                            right_sheet.set(None);
                                            sync_to_state();
                                        }, "Delete Connector" }
                                    }
                                }
                            } else { rsx! {} }
                        }
                        RightClickSheet::Canvas { x: sx, y: sy } => rsx! {
                            div {
                                style: "position: fixed; left: {sx}px; top: {sy}px; transform: translate(8px, 8px);",
                                class: "z-50 w-48 rounded-xl border border-border bg-popover/95 p-3 shadow-2xl space-y-2 text-xs",
                                onmousedown: move |e: MouseEvent| e.stop_propagation(),
                                div { class: "flex items-center gap-1.5 flex-wrap",
                                    for sw in SWATCH_COLORS {
                                        button { r#type: "button", style: "background-color: {sw};", class: "h-4 w-4 rounded-full border border-border", onclick: move |_| {
                                            doc.write().background_color = Some(sw.to_string());
                                            sync_to_state();
                                        } }
                                    }
                                }
                            }
                        },
                    }
                }

                // Bottom Figma Floating Dock
                {
                    let shape_icon_tool = if matches!(current_tool, CanvasTool::Rect | CanvasTool::Ellipse | CanvasTool::Diamond) { current_tool } else { last_shape_tool() };
                    let conn_icon_tool = if matches!(current_tool, CanvasTool::Line | CanvasTool::Arrow) { current_tool } else { last_conn_tool() };
                    let open_menu = dock_menu();

                    rsx! {
                        div { class: "absolute bottom-4 left-1/2 -translate-x-1/2 z-30 flex items-center gap-1 rounded-2xl border border-white/10 bg-[#2c2c2c]/95 px-2 py-1.5 shadow-2xl backdrop-blur text-zinc-200",
                            button { r#type: "button", title: "Move (V)", class: if current_tool == CanvasTool::Select { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(CanvasTool::Select); }, ToolIcon { tool: CanvasTool::Select } }
                            button { r#type: "button", title: "Hand (H)", class: if current_tool == CanvasTool::Pan { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(CanvasTool::Pan); }, ToolIcon { tool: CanvasTool::Pan } }
                            button { r#type: "button", title: "Frame", class: if current_tool == CanvasTool::RoundedRect { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(CanvasTool::RoundedRect); }, ToolIcon { tool: CanvasTool::RoundedRect } }
                            div { class: "relative flex items-center",
                                button { r#type: "button", title: "Shapes", class: if matches!(current_tool, CanvasTool::Rect | CanvasTool::Ellipse | CanvasTool::Diamond) { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(shape_icon_tool); }, ToolIcon { tool: shape_icon_tool } }
                                button { r#type: "button", class: "h-8 w-4 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white", onclick: move |_| dock_menu.set(if open_menu == Some("shape") { None } else { Some("shape") }), "⌄" }
                                if open_menu == Some("shape") {
                                    div { class: "absolute bottom-11 left-0 min-w-36 rounded-xl border border-white/10 bg-[#2c2c2c] p-1 shadow-xl text-xs",
                                        button { r#type: "button", class: "w-full text-left px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff]", onclick: move |_| { last_shape_tool.set(CanvasTool::Rect); tool.set(CanvasTool::Rect); dock_menu.set(None); }, "Rectangle (R)" }
                                        button { r#type: "button", class: "w-full text-left px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff]", onclick: move |_| { last_shape_tool.set(CanvasTool::Ellipse); tool.set(CanvasTool::Ellipse); dock_menu.set(None); }, "Ellipse (O)" }
                                        button { r#type: "button", class: "w-full text-left px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff]", onclick: move |_| { last_shape_tool.set(CanvasTool::Diamond); tool.set(CanvasTool::Diamond); dock_menu.set(None); }, "Diamond" }
                                    }
                                }
                            }
                            div { class: "relative flex items-center",
                                button { r#type: "button", title: "Connectors", class: if matches!(current_tool, CanvasTool::Line | CanvasTool::Arrow) { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(conn_icon_tool); }, ToolIcon { tool: conn_icon_tool } }
                                button { r#type: "button", class: "h-8 w-4 rounded inline-flex items-center justify-center text-zinc-400 hover:text-white", onclick: move |_| dock_menu.set(if open_menu == Some("conn") { None } else { Some("conn") }), "⌄" }
                                if open_menu == Some("conn") {
                                    div { class: "absolute bottom-11 left-0 min-w-32 rounded-xl border border-white/10 bg-[#2c2c2c] p-1 shadow-xl text-xs",
                                        button { r#type: "button", class: "w-full text-left px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff]", onclick: move |_| { last_conn_tool.set(CanvasTool::Line); tool.set(CanvasTool::Line); dock_menu.set(None); }, "Line (L)" }
                                        button { r#type: "button", class: "w-full text-left px-2.5 py-1.5 rounded-lg hover:bg-[#0d99ff]", onclick: move |_| { last_conn_tool.set(CanvasTool::Arrow); tool.set(CanvasTool::Arrow); dock_menu.set(None); }, "Arrow (A)" }
                                    }
                                }
                            }
                            button { r#type: "button", title: "Text (T)", class: if current_tool == CanvasTool::Text { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#0d99ff] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center hover:bg-white/10" }, onclick: move |_| { dock_menu.set(None); tool.set(CanvasTool::Text); }, ToolIcon { tool: CanvasTool::Text } }
                            div { class: "h-6 w-px bg-white/15 mx-1" }
                            button { r#type: "button", title: "Toggle Dot Grid", class: if show_grid { "h-8 w-8 rounded-lg inline-flex items-center justify-center bg-[#3b3b3b] text-white" } else { "h-8 w-8 rounded-lg inline-flex items-center justify-center text-zinc-400 hover:text-white" }, onclick: move |_| { let c = doc.read().show_grid; doc.write().show_grid = !c; sync_to_state(); }, "#" }
                        }
                    }
                }
            }
        }
    }
}
