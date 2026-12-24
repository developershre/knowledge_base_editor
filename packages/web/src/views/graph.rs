use std::f64::consts::TAU;

use dioxus::prelude::*;
use mindvault_core::DocumentKind;
use ui::icons::{ArrowLeftIcon, NetworkIcon};

use crate::state::{ActivePage, WebState};

/// Interactive pure-Rust SVG Knowledge Graph for the web workspace.
#[component]
pub fn GraphView() -> Element {
    let mut state = use_context::<WebState>();
    let notes = (state.notes)();
    let edges = state.graph_edges();
    let dark = (state.dark_mode)();

    let count = notes.len().max(1);
    let cx = 420.0_f64;
    let cy = 270.0_f64;
    let radius = if count <= 2 { 130.0 } else { 185.0 };

    let positions: Vec<(String, String, DocumentKind, f64, f64)> = notes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let angle = (i as f64) * TAU / (count as f64) - std::f64::consts::FRAC_PI_2;
            let x = cx + radius * angle.cos();
            let y = cy + radius * angle.sin();
            (n.path.clone(), n.title.clone(), n.kind, x, y)
        })
        .collect();

    let edge_stroke = if dark { "#475569" } else { "#94a3b8" };
    let label_fill = if dark { "#e2e8f0" } else { "#1e293b" };

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0 overflow-hidden bg-background",
            div { class: "h-9 shrink-0 px-3 border-b border-border flex items-center justify-between text-xs",
                div { class: "flex items-center gap-2",
                    button {
                        r#type: "button",
                        class: "h-7 px-2 rounded-md inline-flex items-center gap-1 hover:bg-accent text-muted-foreground hover:text-foreground",
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        ArrowLeftIcon { size: 13 }
                        "Workspace"
                    }
                    span { class: "font-medium text-foreground flex items-center gap-1.5",
                        NetworkIcon { size: 14, class: "text-primary" }
                        "Knowledge Graph"
                    }
                }
                span { class: "text-[11px] text-muted-foreground",
                    "{positions.len()} notes · {edges.len()} links"
                }
            }

            div { class: "flex-1 min-h-0 flex items-center justify-center overflow-hidden p-4",
                svg {
                    view_box: "0 0 840 540",
                    class: "w-full h-full max-w-4xl max-h-[600px]",
                    for (src, dst) in edges {
                        {
                            let p1 = positions.iter().find(|(p, ..)| p == &src);
                            let p2 = positions.iter().find(|(p, ..)| p == &dst);
                            if let (Some((_, _, _, x1, y1)), Some((_, _, _, x2, y2))) = (p1, p2) {
                                rsx! {
                                    line {
                                        x1: "{x1}",
                                        y1: "{y1}",
                                        x2: "{x2}",
                                        y2: "{y2}",
                                        stroke: "{edge_stroke}",
                                        stroke_width: "1.6",
                                        stroke_opacity: "0.75",
                                    }
                                }
                            } else {
                                rsx! {}
                            }
                        }
                    }

                    for (path, title, kind, nx, ny) in positions {
                        {
                            let node_fill = if kind == DocumentKind::Canvas {
                                "#0d99ff"
                            } else {
                                "#6366f1"
                            };
                            let open_p = path.clone();
                            rsx! {
                                g {
                                    style: "cursor: pointer;",
                                    onclick: move |_| state.open_note(open_p.clone()),
                                    circle {
                                        cx: "{nx}",
                                        cy: "{ny}",
                                        r: "16",
                                        fill: "{node_fill}",
                                        stroke: "#ffffff",
                                        stroke_width: "2",
                                    }
                                    text {
                                        x: "{nx}",
                                        y: "{ny + 30.0}",
                                        text_anchor: "middle",
                                        font_size: "12",
                                        font_weight: "500",
                                        fill: "{label_fill}",
                                        "{title}"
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
