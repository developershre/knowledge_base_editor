use std::path::PathBuf;

use dioxus::prelude::*;
use serde::Serialize;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{ArrowRightIcon, FolderOpenIcon, HomeIcon, NetworkIcon};

use crate::state::{ActivePage, WorkspaceState};

#[derive(Serialize)]
struct GraphNodePayload {
    id: String,
    title: String,
    path: String,
    kind: String,
}

#[derive(Serialize)]
struct GraphEdgePayload {
    source: String,
    target: String,
}

#[derive(Serialize)]
struct GraphPayload {
    nodes: Vec<GraphNodePayload>,
    edges: Vec<GraphEdgePayload>,
    gpu: bool,
    dark: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphDisplayMode {
    Canvas,
    List,
}

/// Interactive GPU-accelerated Knowledge Graph and list overview backed by SQLite.
#[component]
pub fn GraphView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let mut display_mode = use_signal(|| GraphDisplayMode::Canvas);
    let db = (state.db)();
    let stats = (state.vault_stats)();
    let gpu = (state.hardware_acceleration)();
    let dark = (state.dark_mode)();

    let (notes, edges) = match db {
        Some(ref database) => (
            database.list_notes().unwrap_or_default(),
            database.all_resolved_edges().unwrap_or_default(),
        ),
        None => (Vec::new(), Vec::new()),
    };

    let payload_json = if display_mode() == GraphDisplayMode::Canvas && !notes.is_empty() {
        let payload = GraphPayload {
            nodes: notes
                .iter()
                .map(|n| GraphNodePayload {
                    id: n.file_path.to_string_lossy().replace('\\', "/"),
                    title: n.title.clone(),
                    path: n.file_path.to_string_lossy().replace('\\', "/"),
                    kind: n.doc_kind.clone(),
                })
                .collect(),
            edges: edges
                .iter()
                .map(|e| GraphEdgePayload {
                    source: e.source_path.to_string_lossy().replace('\\', "/"),
                    target: e.target_path.to_string_lossy().replace('\\', "/"),
                })
                .collect(),
            gpu,
            dark,
        };
        serde_json::to_string(&payload).ok()
    } else {
        None
    };

    use_effect(move || {
        let Some(json) = payload_json.clone() else {
            return;
        };
        let mut eval = document::eval(GRAPH_CANVAS_SCRIPT);
        let _ = eval.send(json);
        let mut click_state = state;
        spawn(async move {
            while let Ok(path) = eval.recv::<String>().await {
                if !path.is_empty() {
                    click_state.open_note(PathBuf::from(path));
                }
            }
        });
    });

    rsx! {
        div { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
            div { class: "h-9 shrink-0 px-4 border-b border-border/70 flex items-center justify-between text-xs select-none",
                div { class: "flex items-center gap-2 font-medium text-foreground",
                    NetworkIcon { size: 16, class: "text-primary" }
                    "Knowledge Graph"
                    span { class: "text-muted-foreground font-normal",
                        "· {stats.notes_count} nodes · {edges.len()} edges"
                    }
                    Badge { variant: BadgeVariant::Outline, class: "text-[10px] px-1.5 py-0",
                        if gpu { "GPU" } else { "CPU" }
                    }
                }
                div { class: "flex items-center gap-1",
                    if (state.vault)().is_some() {
                        Button {
                            variant: if display_mode() == GraphDisplayMode::Canvas { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            onclick: move |_| display_mode.set(GraphDisplayMode::Canvas),
                            "Canvas"
                        }
                        Button {
                            variant: if display_mode() == GraphDisplayMode::List { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            onclick: move |_| display_mode.set(GraphDisplayMode::List),
                            "List"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "h-7 gap-1.5 text-xs ml-1",
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        HomeIcon { size: 14 }
                        "Workspace"
                    }
                }
            }

            if (state.vault)().is_none() {
                div { class: "flex-1 flex items-center justify-center p-6",
                    div { class: "w-full max-w-xs flex flex-col items-center text-center gap-3",
                        NetworkIcon { size: 26, class: "text-primary/80" }
                        div { class: "space-y-1",
                            p { class: "text-sm font-medium text-foreground", "No Vault Opened" }
                            p { class: "text-xs text-muted-foreground",
                                "Open a vault to inspect note relationships."
                            }
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "h-7 text-xs gap-1.5",
                            onclick: move |_| state.open_vault_dialog(),
                            FolderOpenIcon { size: 14 }
                            "Open Vault"
                        }
                    }
                }
            } else if display_mode() == GraphDisplayMode::Canvas {
                div { class: "flex-1 relative min-h-0 overflow-hidden",
                    canvas {
                        id: "mindvault-graph-canvas",
                        class: "w-full h-full block gpu-layer cursor-grab active:cursor-grabbing",
                    }
                    div { class: "absolute bottom-3 left-3 text-[11px] text-muted-foreground/80 bg-background/80 px-2.5 py-1 rounded-lg border border-border/60 select-none pointer-events-none",
                        "Drag to pan · Scroll to zoom · Click a node to open"
                    }
                }
            } else {
                ScrollArea {
                    orientation: ScrollAreaOrientation::Vertical,
                    class: "flex-1 min-h-0",
                    ScrollAreaViewport { class: "h-full w-full overflow-y-auto overflow-x-hidden p-6",
                        div { class: "max-w-3xl mx-auto grid grid-cols-1 md:grid-cols-2 gap-6",
                            div { class: "space-y-2",
                                div { class: "px-2 text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                                    "Documents ({notes.len()})"
                                }
                                div { class: "space-y-0.5",
                                    for note in notes {
                                        {
                                            let path = note.file_path.clone();
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-xs hover:bg-accent/60 transition-colors text-left",
                                                    onclick: move |_| state.open_note(path.clone()),
                                                    span { class: "font-medium text-foreground truncate", "{note.title}" }
                                                    Badge { variant: BadgeVariant::Outline, class: "text-[9px] px-1.5 py-0",
                                                        "{note.doc_kind}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "space-y-2",
                                div { class: "px-2 text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                                    "Connections ({edges.len()})"
                                }
                                if edges.is_empty() {
                                    p { class: "px-2 text-xs text-muted-foreground",
                                        "No resolved [[WikiLinks]] yet."
                                    }
                                } else {
                                    div { class: "space-y-1",
                                        for edge in edges {
                                            {
                                                let src = edge.source_path.clone();
                                                let tgt = edge.target_path.clone();
                                                rsx! {
                                                    div { class: "flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg bg-muted/35 text-xs",
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-foreground hover:text-primary truncate",
                                                            onclick: move |_| state.open_note(src.clone()),
                                                            "{edge.source_title}"
                                                        }
                                                        span { class: "text-muted-foreground shrink-0", ArrowRightIcon { size: 14 } }
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-primary hover:underline truncate",
                                                            onclick: move |_| state.open_note(tgt.clone()),
                                                            "{edge.target_title}"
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
                }
            }
        }
    }
}

const GRAPH_CANVAS_SCRIPT: &str = r##"
const raw = await dioxus.recv();
const data = JSON.parse(raw);
const canvas = document.getElementById("mindvault-graph-canvas");
if (!canvas) return;
const ctx = canvas.getContext("2d", { desynchronized: !!data.gpu, alpha: true });
if (!ctx) return;

const dpr = window.devicePixelRatio || 1;
const resize = () => {
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
};
resize();
const ro = new ResizeObserver(resize);
ro.observe(canvas);

const nodes = data.nodes.map((n, i) => {
    const angle = (i / Math.max(1, data.nodes.length)) * Math.PI * 2;
    const radius = Math.min(180, 40 + data.nodes.length * 8);
    return { ...n, x: Math.cos(angle) * radius, y: Math.sin(angle) * radius, vx: 0, vy: 0 };
});
const byId = new Map(nodes.map(n => [n.id, n]));
const edges = data.edges.map(e => ({ s: byId.get(e.source), t: byId.get(e.target) })).filter(e => e.s && e.t);

let camX = 0, camY = 0, zoom = 1;
let dragging = false, moved = false, dragX = 0, dragY = 0;
let hovered = null;

const screenToWorld = (sx, sy) => {
    const rect = canvas.getBoundingClientRect();
    return {
        x: (sx - rect.width / 2 - camX) / zoom,
        y: (sy - rect.height / 2 - camY) / zoom,
    };
};

canvas.addEventListener("mousedown", (e) => {
    dragging = true; moved = false;
    dragX = e.clientX; dragY = e.clientY;
});
window.addEventListener("mousemove", (e) => {
    const rect = canvas.getBoundingClientRect();
    if (dragging) {
        const dx = e.clientX - dragX;
        const dy = e.clientY - dragY;
        if (Math.abs(dx) > 2 || Math.abs(dy) > 2) moved = true;
        camX += dx; camY += dy;
        dragX = e.clientX; dragY = e.clientY;
    }
    const w = screenToWorld(e.clientX - rect.left, e.clientY - rect.top);
    hovered = nodes.find(n => Math.hypot(n.x - w.x, n.y - w.y) <= 12 / zoom) || null;
});
window.addEventListener("mouseup", () => { dragging = false; });
canvas.addEventListener("click", () => {
    if (!moved && hovered) {
        dioxus.send(hovered.path);
    }
});
canvas.addEventListener("wheel", (e) => {
    e.preventDefault();
    const factor = e.deltaY < 0 ? 1.1 : 0.9;
    zoom = Math.max(0.25, Math.min(3.5, zoom * factor));
}, { passive: false });

const accent = data.dark ? "#818cf8" : "#4f46e5";
const nodeFill = data.dark ? "#e4e4e7" : "#27272a";
const edgeColor = data.dark ? "rgba(161,161,170,0.28)" : "rgba(82,82,91,0.25)";
const labelColor = data.dark ? "#d4d4d8" : "#27272a";

let frameId = 0;
const tick = () => {
    if (!canvas.isConnected) {
        ro.disconnect();
        cancelAnimationFrame(frameId);
        return;
    }
    // Simple spring-repulsion simulation
    for (let i = 0; i < nodes.length; i++) {
        const a = nodes[i];
        a.vx += -a.x * 0.002;
        a.vy += -a.y * 0.002;
        for (let j = i + 1; j < nodes.length; j++) {
            const b = nodes[j];
            let dx = a.x - b.x, dy = a.y - b.y;
            let d2 = dx * dx + dy * dy + 1;
            let f = 900 / d2;
            a.vx += dx * f; a.vy += dy * f;
            b.vx -= dx * f; b.vy -= dy * f;
        }
    }
    for (const e of edges) {
        const dx = e.t.x - e.s.x, dy = e.t.y - e.s.y;
        const d = Math.hypot(dx, dy) || 1;
        const f = (d - 110) * 0.02;
        const fx = (dx / d) * f, fy = (dy / d) * f;
        e.s.vx += fx; e.s.vy += fy;
        e.t.vx -= fx; e.t.vy -= fy;
    }
    for (const n of nodes) {
        n.vx *= 0.85; n.vy *= 0.85;
        n.x += n.vx; n.y += n.vy;
    }

    const w = canvas.width / dpr;
    const h = canvas.height / dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.translate(w / 2 + camX, h / 2 + camY);
    ctx.scale(zoom, zoom);

    ctx.lineWidth = 1.2 / zoom;
    for (const e of edges) {
        const hi = hovered && (e.s === hovered || e.t === hovered);
        ctx.strokeStyle = hi ? accent : edgeColor;
        ctx.beginPath();
        ctx.moveTo(e.s.x, e.s.y);
        ctx.lineTo(e.t.x, e.t.y);
        ctx.stroke();
    }

    ctx.font = `${11 / Math.sqrt(zoom)}px Segoe UI, sans-serif`;
    ctx.textAlign = "center";
    for (const n of nodes) {
        const isHover = n === hovered;
        ctx.fillStyle = isHover ? accent : nodeFill;
        ctx.beginPath();
        ctx.arc(n.x, n.y, isHover ? 7 : 5, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = isHover ? accent : labelColor;
        ctx.fillText(n.title, n.x, n.y + 16);
    }

    frameId = requestAnimationFrame(tick);
};
frameId = requestAnimationFrame(tick);
"##;
