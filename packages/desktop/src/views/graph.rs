use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;

use dioxus::prelude::*;
use serde::Serialize;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::scroll_area::{ScrollArea, ScrollAreaOrientation, ScrollAreaViewport};
use ui::icons::{
    ArrowRightIcon, ChevronDownIcon, ChevronRightIcon, CloseIcon, FolderOpenIcon, HomeIcon,
    MaximizeIcon, NetworkIcon, RestoreIcon, SettingsIcon,
};

use crate::state::{ActivePage, WorkspaceState};

#[derive(Serialize)]
struct GraphNodePayload {
    id: String,
    title: String,
    path: String,
    kind: String,
    is_center: bool,
}

#[derive(Serialize)]
struct GraphEdgePayload {
    source: String,
    target: String,
}

#[derive(Serialize)]
struct GraphSettingsPayload {
    arrows: bool,
    show_labels: bool,
    node_size: f32,
    link_thickness: f32,
    center_force: f32,
    repel_force: f32,
    link_distance: f32,
    is_local: bool,
}

#[derive(Serialize)]
struct GraphPayload {
    nodes: Vec<GraphNodePayload>,
    edges: Vec<GraphEdgePayload>,
    gpu: bool,
    dark: bool,
    settings: GraphSettingsPayload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphDisplayMode {
    Canvas,
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphScope {
    Local,
    Global,
}

/// Interactive Obsidian-style Knowledge Graph (Local & Global) with floating Filters/Display/Forces panel.
#[component]
pub fn GraphView(#[props(default = false)] split_mode: bool) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let active_path_str = (state.active_note_path)()
        .map(|p| p.to_string_lossy().replace('\\', "/"));

    let mut display_mode = use_signal(|| GraphDisplayMode::Canvas);
    let mut scope = use_signal(|| {
        if active_path_str.is_some() {
            GraphScope::Local
        } else {
            GraphScope::Global
        }
    });

    // Floating settings panel state (Obsidian style)
    let mut panel_open = use_signal(|| true);
    let mut sec_filters = use_signal(|| false);
    let mut sec_display = use_signal(|| false);
    let mut sec_forces = use_signal(|| false);

    // Filter & visual controls
    let mut filter_query = use_signal(String::new);
    let mut show_attachments = use_signal(|| false);
    let mut show_orphans = use_signal(|| true);
    let mut local_depth = use_signal(|| 1usize);
    let mut show_arrows = use_signal(|| false);
    let mut show_labels = use_signal(|| true);
    let mut node_size = use_signal(|| 6.0f32);
    let mut link_thickness = use_signal(|| 1.0f32);
    let mut center_force = use_signal(|| 0.002f32);
    let mut repel_force = use_signal(|| 950.0f32);
    let mut link_distance = use_signal(|| 145.0f32);

    let db = (state.db)();
    let gpu = (state.hardware_acceleration)();
    let dark = (state.dark_mode)();

    let (all_notes, all_edges) = match db {
        Some(ref database) => (
            database.list_notes().unwrap_or_default(),
            database.all_resolved_edges().unwrap_or_default(),
        ),
        None => (Vec::new(), Vec::new()),
    };

    let effective_scope = if active_path_str.is_some() {
        scope()
    } else {
        GraphScope::Global
    };

    // Build filtered node & edge sets (Local BFS or Global)
    let q_lower = filter_query().trim().to_ascii_lowercase();
    let include_attachments = show_attachments();
    let include_orphans = show_orphans();

    let mut note_by_id: HashMap<String, _> = HashMap::with_capacity(all_notes.len());
    for n in &all_notes {
        let id = n.file_path.to_string_lossy().replace('\\', "/");
        note_by_id.insert(id, n);
    }

    // Adjacency list for Local Graph BFS
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for e in &all_edges {
        let s = e.source_path.to_string_lossy().replace('\\', "/");
        let t = e.target_path.to_string_lossy().replace('\\', "/");
        adj.entry(s.clone()).or_default().push(t.clone());
        adj.entry(t).or_default().push(s);
    }

    let mut depth_map: HashMap<String, usize> = HashMap::new();
    let allowed_ids: HashSet<String> = if effective_scope == GraphScope::Local {
        if let Some(ref center_id) = active_path_str {
            let mut visited = HashSet::new();
            let mut queue = VecDeque::new();
            visited.insert(center_id.clone());
            depth_map.insert(center_id.clone(), 0);
            queue.push_back((center_id.clone(), 0usize));
            let max_depth = local_depth();
            while let Some((curr, d)) = queue.pop_front() {
                if d >= max_depth {
                    continue;
                }
                if let Some(neighbors) = adj.get(&curr) {
                    for nb in neighbors {
                        if visited.insert(nb.clone()) {
                            depth_map.insert(nb.clone(), d + 1);
                            queue.push_back((nb.clone(), d + 1));
                        }
                    }
                }
            }
            visited
        } else {
            note_by_id.keys().cloned().collect()
        }
    } else {
        note_by_id.keys().cloned().collect()
    };

    let is_attachment_kind = |kind: &str| {
        matches!(kind, "PDF" | "IMG" | "AUD" | "VID")
    };

    // Filter nodes by attachment toggle and text query
    let mut candidate_ids: HashSet<String> = allowed_ids
        .into_iter()
        .filter(|id| {
            let Some(n) = note_by_id.get(id) else {
                return false;
            };
            if Some(id) == active_path_str.as_ref() {
                return true;
            }
            if !include_attachments && is_attachment_kind(&n.doc_kind) {
                return false;
            }
            if !q_lower.is_empty() && !n.title.to_ascii_lowercase().contains(&q_lower) {
                return false;
            }
            true
        })
        .collect();

    let filtered_edges: Vec<(String, String)> = all_edges
        .iter()
        .filter_map(|e| {
            let s = e.source_path.to_string_lossy().replace('\\', "/");
            let t = e.target_path.to_string_lossy().replace('\\', "/");
            let keep_main = effective_scope != GraphScope::Local
                || depth_map.get(&s) != depth_map.get(&t);
            if candidate_ids.contains(&s) && candidate_ids.contains(&t) && keep_main {
                Some((s, t))
            } else {
                None
            }
        })
        .collect();

    if !include_orphans {
        let mut connected = HashSet::new();
        for (s, t) in &filtered_edges {
            connected.insert(s.clone());
            connected.insert(t.clone());
        }
        if let Some(ref center) = active_path_str {
            connected.insert(center.clone());
        }
        candidate_ids.retain(|id| connected.contains(id));
    }

    let mut filtered_nodes: Vec<_> = candidate_ids
        .iter()
        .filter_map(|id| note_by_id.get(id).copied())
        .collect();
    filtered_nodes.sort_by(|a, b| a.title.cmp(&b.title));

    let center_title = active_path_str
        .as_ref()
        .and_then(|id| note_by_id.get(id))
        .map(|n| n.title.clone());

    let header_title = match (effective_scope, center_title) {
        (GraphScope::Local, Some(t)) => format!("Graph of {t}"),
        _ => "Knowledge Graph".to_string(),
    };

    let payload_json_preview = (
        active_path_str.clone(),
        effective_scope,
        display_mode(),
        filter_query(),
        show_attachments(),
        show_orphans(),
        local_depth(),
        show_arrows(),
        show_labels(),
        node_size(),
        link_thickness(),
        center_force(),
        repel_force(),
        link_distance(),
        gpu,
        dark,
    );
    let _ = payload_json_preview;

    use_effect(move || {
        // Read all reactive signals inside use_effect so clicking any node or changing
        // any note/filter/setting immediately updates the graph canvas.
        if display_mode() != GraphDisplayMode::Canvas {
            return;
        }
        let active_p = (state.active_note_path)()
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        let eff_scope = if active_p.is_some() {
            scope()
        } else {
            GraphScope::Global
        };
        let db_val = (state.db)();
        let (notes_list, edges_list) = match db_val {
            Some(ref database) => (
                database.list_notes().unwrap_or_default(),
                database.all_resolved_edges().unwrap_or_default(),
            ),
            None => (Vec::new(), Vec::new()),
        };
        if notes_list.is_empty() {
            return;
        }

        let q_l = filter_query().trim().to_ascii_lowercase();
        let inc_att = show_attachments();
        let inc_orp = show_orphans();
        let depth_lim = local_depth();

        let mut by_id: HashMap<String, _> = HashMap::with_capacity(notes_list.len());
        for n in &notes_list {
            by_id.insert(n.file_path.to_string_lossy().replace('\\', "/"), n);
        }

        let mut adj_map: HashMap<String, Vec<String>> = HashMap::new();
        for e in &edges_list {
            let s = e.source_path.to_string_lossy().replace('\\', "/");
            let t = e.target_path.to_string_lossy().replace('\\', "/");
            adj_map.entry(s.clone()).or_default().push(t.clone());
            adj_map.entry(t).or_default().push(s);
        }

        let mut d_map: HashMap<String, usize> = HashMap::new();
        let allowed: HashSet<String> = if eff_scope == GraphScope::Local {
            if let Some(ref cid) = active_p {
                let mut vis = HashSet::new();
                let mut q = VecDeque::new();
                vis.insert(cid.clone());
                d_map.insert(cid.clone(), 0);
                q.push_back((cid.clone(), 0usize));
                while let Some((curr, d)) = q.pop_front() {
                    if d >= depth_lim {
                        continue;
                    }
                    if let Some(nbs) = adj_map.get(&curr) {
                        for nb in nbs {
                            if vis.insert(nb.clone()) {
                                d_map.insert(nb.clone(), d + 1);
                                q.push_back((nb.clone(), d + 1));
                            }
                        }
                    }
                }
                vis
            } else {
                by_id.keys().cloned().collect()
            }
        } else {
            by_id.keys().cloned().collect()
        };

        let mut cands: HashSet<String> = allowed
            .into_iter()
            .filter(|id| {
                let Some(n) = by_id.get(id) else {
                    return false;
                };
                if Some(id) == active_p.as_ref() {
                    return true;
                }
                if !inc_att && matches!(n.doc_kind.as_str(), "PDF" | "IMG" | "AUD" | "VID") {
                    return false;
                }
                if !q_l.is_empty() && !n.title.to_ascii_lowercase().contains(&q_l) {
                    return false;
                }
                true
            })
            .collect();

        let f_edges: Vec<(String, String)> = edges_list
            .iter()
            .filter_map(|e| {
                let s = e.source_path.to_string_lossy().replace('\\', "/");
                let t = e.target_path.to_string_lossy().replace('\\', "/");
                let keep_main = eff_scope != GraphScope::Local
                    || d_map.get(&s) != d_map.get(&t);
                if cands.contains(&s) && cands.contains(&t) && keep_main {
                    Some((s, t))
                } else {
                    None
                }
            })
            .collect();

        if !inc_orp {
            let mut conn = HashSet::new();
            for (s, t) in &f_edges {
                conn.insert(s.clone());
                conn.insert(t.clone());
            }
            if let Some(ref c) = active_p {
                conn.insert(c.clone());
            }
            cands.retain(|id| conn.contains(id));
        }

        let mut f_nodes: Vec<_> = cands.iter().filter_map(|id| by_id.get(id).copied()).collect();
        f_nodes.sort_by(|a, b| a.title.cmp(&b.title));
        if f_nodes.is_empty() {
            return;
        }

        let payload = GraphPayload {
            nodes: f_nodes
                .iter()
                .map(|n| {
                    let id = n.file_path.to_string_lossy().replace('\\', "/");
                    let is_center = active_p.as_deref() == Some(id.as_str());
                    GraphNodePayload {
                        id: id.clone(),
                        title: n.title.clone(),
                        path: id,
                        kind: n.doc_kind.clone(),
                        is_center,
                    }
                })
                .collect(),
            edges: f_edges
                .into_iter()
                .map(|(source, target)| GraphEdgePayload { source, target })
                .collect(),
            gpu: (state.hardware_acceleration)(),
            dark: (state.dark_mode)(),
            settings: GraphSettingsPayload {
                arrows: show_arrows(),
                show_labels: show_labels(),
                node_size: node_size(),
                link_thickness: link_thickness(),
                center_force: center_force(),
                repel_force: repel_force(),
                link_distance: link_distance(),
                is_local: eff_scope == GraphScope::Local,
            },
        };
        let Ok(json) = serde_json::to_string(&payload) else {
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
                div { class: "flex items-center gap-2 font-medium text-foreground truncate",
                    NetworkIcon { size: 15, class: "text-primary shrink-0" }
                    span { class: "truncate", "{header_title}" }
                    span { class: "text-muted-foreground font-normal shrink-0",
                        "· {filtered_nodes.len()} nodes · {filtered_edges.len()} links"
                    }
                }
                div { class: "flex items-center gap-1 shrink-0",
                    if (state.vault)().is_some() {
                        if active_path_str.is_some() {
                            Button {
                                variant: if effective_scope == GraphScope::Local { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                size: ButtonSize::Sm,
                                class: "h-6 px-2 text-xs",
                                onclick: move |_| {
                                    scope.set(GraphScope::Local);
                                    display_mode.set(GraphDisplayMode::Canvas);
                                },
                                "Local"
                            }
                        }
                        Button {
                            variant: if effective_scope == GraphScope::Global && display_mode() == GraphDisplayMode::Canvas { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            onclick: move |_| {
                                scope.set(GraphScope::Global);
                                display_mode.set(GraphDisplayMode::Canvas);
                            },
                            "Global"
                        }
                        Button {
                            variant: if display_mode() == GraphDisplayMode::List { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Sm,
                            class: "h-6 px-2 text-xs",
                            onclick: move |_| display_mode.set(GraphDisplayMode::List),
                            "List"
                        }
                    }
                    if split_mode {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 w-6 p-0 ml-1",
                            title: "Expand graph to full view",
                            onclick: move |_| {
                                state.graph_split_open.set(false);
                                state.active_page.set(ActivePage::Graph);
                            },
                            MaximizeIcon { size: 13 }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "h-6 w-6 p-0",
                            title: "Close graph pane",
                            onclick: move |_| state.graph_split_open.set(false),
                            CloseIcon { size: 13 }
                        }
                    } else {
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

                    // Obsidian-style floating collapsible graph controls in top-right
                    if panel_open() {
                        div { class: "absolute top-3 right-3 w-64 rounded-xl border border-border bg-card/95 backdrop-blur-sm shadow-lg text-xs select-none overflow-hidden",
                            div { class: "h-8 px-3 border-b border-border/60 flex items-center justify-between text-muted-foreground",
                                span { class: "text-[11px] font-medium text-foreground", "Graph settings" }
                                div { class: "flex items-center gap-1",
                                    button {
                                        r#type: "button",
                                        title: "Reset graph settings",
                                        class: "p-1 rounded hover:bg-accent text-muted-foreground hover:text-foreground cursor-pointer",
                                        onclick: move |_| {
                                            filter_query.set(String::new());
                                            show_attachments.set(false);
                                            show_orphans.set(true);
                                            local_depth.set(1);
                                            show_arrows.set(false);
                                            show_labels.set(true);
                                            node_size.set(6.0);
                                            link_thickness.set(1.0);
                                            center_force.set(0.002);
                                            repel_force.set(950.0);
                                            link_distance.set(145.0);
                                        },
                                        RestoreIcon { size: 13 }
                                    }
                                    button {
                                        r#type: "button",
                                        title: "Close graph settings",
                                        class: "p-1 rounded hover:bg-accent text-muted-foreground hover:text-foreground cursor-pointer",
                                        onclick: move |_| panel_open.set(false),
                                        CloseIcon { size: 13 }
                                    }
                                }
                            }

                            div { class: "divide-y divide-border/50 max-h-[70vh] overflow-y-auto",
                                // Filters
                                div {
                                    button {
                                        r#type: "button",
                                        class: "w-full px-3 py-2 flex items-center gap-1.5 font-medium text-foreground hover:bg-accent/40 cursor-pointer",
                                        onclick: move |_| sec_filters.set(!sec_filters()),
                                        if sec_filters() { ChevronDownIcon { size: 13 } } else { ChevronRightIcon { size: 13 } }
                                        "Filters"
                                    }
                                    if sec_filters() {
                                        div { class: "px-3 pb-3 space-y-2.5 text-[11px]",
                                            input {
                                                r#type: "text",
                                                value: "{filter_query()}",
                                                placeholder: "Search files...",
                                                class: "w-full h-7 rounded-md border border-border bg-background px-2 text-xs text-foreground outline-none focus:ring-1 focus:ring-primary",
                                                oninput: move |e| filter_query.set(e.value()),
                                            }
                                            if effective_scope == GraphScope::Local {
                                                label { class: "flex items-center justify-between text-muted-foreground",
                                                    "Depth"
                                                    div { class: "flex items-center gap-1",
                                                        button {
                                                            r#type: "button",
                                                            class: if local_depth() == 1 { "px-2 py-0.5 rounded bg-primary text-primary-foreground" } else { "px-2 py-0.5 rounded bg-muted text-foreground" },
                                                            onclick: move |_| local_depth.set(1),
                                                            "1"
                                                        }
                                                        button {
                                                            r#type: "button",
                                                            class: if local_depth() == 2 { "px-2 py-0.5 rounded bg-primary text-primary-foreground" } else { "px-2 py-0.5 rounded bg-muted text-foreground" },
                                                            onclick: move |_| local_depth.set(2),
                                                            "2"
                                                        }
                                                    }
                                                }
                                            }
                                            label { class: "flex items-center justify-between text-muted-foreground cursor-pointer",
                                                "Attachments"
                                                input {
                                                    r#type: "checkbox",
                                                    checked: show_attachments(),
                                                    onchange: move |e| show_attachments.set(e.checked()),
                                                }
                                            }
                                            label { class: "flex items-center justify-between text-muted-foreground cursor-pointer",
                                                "Orphans"
                                                input {
                                                    r#type: "checkbox",
                                                    checked: show_orphans(),
                                                    onchange: move |e| show_orphans.set(e.checked()),
                                                }
                                            }
                                        }
                                    }
                                }

                                // Display
                                div {
                                    button {
                                        r#type: "button",
                                        class: "w-full px-3 py-2 flex items-center gap-1.5 font-medium text-foreground hover:bg-accent/40 cursor-pointer",
                                        onclick: move |_| sec_display.set(!sec_display()),
                                        if sec_display() { ChevronDownIcon { size: 13 } } else { ChevronRightIcon { size: 13 } }
                                        "Display"
                                    }
                                    if sec_display() {
                                        div { class: "px-3 pb-3 space-y-2.5 text-[11px]",
                                            label { class: "flex items-center justify-between text-muted-foreground cursor-pointer",
                                                "Arrows"
                                                input {
                                                    r#type: "checkbox",
                                                    checked: show_arrows(),
                                                    onchange: move |e| show_arrows.set(e.checked()),
                                                }
                                            }
                                            label { class: "flex items-center justify-between text-muted-foreground cursor-pointer",
                                                "Show labels"
                                                input {
                                                    r#type: "checkbox",
                                                    checked: show_labels(),
                                                    onchange: move |e| show_labels.set(e.checked()),
                                                }
                                            }
                                            label { class: "block space-y-1 text-muted-foreground",
                                                div { class: "flex justify-between",
                                                    span { "Node size" }
                                                    span { "{node_size():.0}" }
                                                }
                                                input {
                                                    r#type: "range",
                                                    min: "3",
                                                    max: "12",
                                                    step: "1",
                                                    value: "{node_size()}",
                                                    class: "w-full accent-primary",
                                                    oninput: move |e| if let Ok(v) = e.value().parse::<f32>() { node_size.set(v); },
                                                }
                                            }
                                            label { class: "block space-y-1 text-muted-foreground",
                                                div { class: "flex justify-between",
                                                    span { "Link thickness" }
                                                    span { "{link_thickness():.1}" }
                                                }
                                                input {
                                                    r#type: "range",
                                                    min: "0.5",
                                                    max: "3.0",
                                                    step: "0.5",
                                                    value: "{link_thickness()}",
                                                    class: "w-full accent-primary",
                                                    oninput: move |e| if let Ok(v) = e.value().parse::<f32>() { link_thickness.set(v); },
                                                }
                                            }
                                        }
                                    }
                                }

                                // Forces
                                div {
                                    button {
                                        r#type: "button",
                                        class: "w-full px-3 py-2 flex items-center gap-1.5 font-medium text-foreground hover:bg-accent/40 cursor-pointer",
                                        onclick: move |_| sec_forces.set(!sec_forces()),
                                        if sec_forces() { ChevronDownIcon { size: 13 } } else { ChevronRightIcon { size: 13 } }
                                        "Forces"
                                    }
                                    if sec_forces() {
                                        div { class: "px-3 pb-3 space-y-2.5 text-[11px]",
                                            label { class: "block space-y-1 text-muted-foreground",
                                                div { class: "flex justify-between",
                                                    span { "Repel force" }
                                                    span { "{repel_force():.0}" }
                                                }
                                                input {
                                                    r#type: "range",
                                                    min: "300",
                                                    max: "2000",
                                                    step: "50",
                                                    value: "{repel_force()}",
                                                    class: "w-full accent-primary",
                                                    oninput: move |e| if let Ok(v) = e.value().parse::<f32>() { repel_force.set(v); },
                                                }
                                            }
                                            label { class: "block space-y-1 text-muted-foreground",
                                                div { class: "flex justify-between",
                                                    span { "Link distance" }
                                                    span { "{link_distance():.0}" }
                                                }
                                                input {
                                                    r#type: "range",
                                                    min: "60",
                                                    max: "260",
                                                    step: "10",
                                                    value: "{link_distance()}",
                                                    class: "w-full accent-primary",
                                                    oninput: move |e| if let Ok(v) = e.value().parse::<f32>() { link_distance.set(v); },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        button {
                            r#type: "button",
                            title: "Open graph settings",
                            class: "absolute top-3 right-3 h-8 w-8 rounded-lg border border-border bg-card/90 backdrop-blur-sm shadow flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-accent cursor-pointer",
                            onclick: move |_| panel_open.set(true),
                            SettingsIcon { size: 15 }
                        }
                    }

                    if filtered_nodes.is_empty() {
                        div { class: "absolute inset-0 flex items-center justify-center pointer-events-none",
                            p { class: "text-xs text-muted-foreground",
                                "No matching nodes in this graph view."
                            }
                        }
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
                                    "Documents ({filtered_nodes.len()})"
                                }
                                div { class: "space-y-0.5",
                                    for note in filtered_nodes {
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
                                    "Connections ({filtered_edges.len()})"
                                }
                                if filtered_edges.is_empty() {
                                    p { class: "px-2 text-xs text-muted-foreground",
                                        "No resolved [[WikiLinks]] yet."
                                    }
                                } else {
                                    div { class: "space-y-1",
                                        for (src_s, tgt_s) in filtered_edges {
                                            {
                                                let src = PathBuf::from(&src_s);
                                                let tgt = PathBuf::from(&tgt_s);
                                                let src_title = note_by_id.get(&src_s).map(|n| n.title.clone()).unwrap_or(src_s.clone());
                                                let tgt_title = note_by_id.get(&tgt_s).map(|n| n.title.clone()).unwrap_or(tgt_s.clone());
                                                rsx! {
                                                    div { class: "flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg bg-muted/35 text-xs",
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-foreground hover:text-primary truncate",
                                                            onclick: move |_| state.open_note(src.clone()),
                                                            "{src_title}"
                                                        }
                                                        span { class: "text-muted-foreground shrink-0", ArrowRightIcon { size: 14 } }
                                                        button {
                                                            r#type: "button",
                                                            class: "font-medium text-primary hover:underline truncate",
                                                            onclick: move |_| state.open_note(tgt.clone()),
                                                            "{tgt_title}"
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
if (window.__orynthiaGraphCleanup) {
    window.__orynthiaGraphCleanup();
    window.__orynthiaGraphCleanup = null;
}
const raw = await dioxus.recv();
const data = JSON.parse(raw);
const canvas = document.getElementById("mindvault-graph-canvas");
if (!canvas) return;
const ctx = canvas.getContext("2d", { desynchronized: !!data.gpu, alpha: true });
if (!ctx) return;

const cfg = data.settings || {};
const dpr = window.devicePixelRatio || 1;
const resize = () => {
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
    wake();
};

const nonCenter = data.nodes.filter(n => !n.is_center);
let nonCenterIdx = 0;
const nodes = data.nodes.map((n) => {
    if (n.is_center && cfg.is_local) {
        return { ...n, x: 0, y: 0, vx: 0, vy: 0 };
    }
    const count = Math.max(1, nonCenter.length);
    const angle = (nonCenterIdx++ / count) * Math.PI * 2 - Math.PI / 2;
    const radius = cfg.is_local ? (cfg.link_distance || 145) : Math.min(220, 50 + count * 6);
    return { ...n, x: Math.cos(angle) * radius, y: Math.sin(angle) * radius, vx: 0, vy: 0 };
});
const byId = new Map(nodes.map(n => [n.id, n]));
const edges = data.edges.map(e => ({ s: byId.get(e.source), t: byId.get(e.target) })).filter(e => e.s && e.t);

const neighbors = new Map(nodes.map(n => [n.id, new Set()]));
for (const e of edges) {
    neighbors.get(e.s.id)?.add(e.t.id);
    neighbors.get(e.t.id)?.add(e.s.id);
}

let camX = 0, camY = 0, zoom = 1;
const initRect = canvas.getBoundingClientRect();
if (initRect.width > 0 && initRect.height > 0 && nodes.length > 1) {
    const maxR = nodes.reduce((m, n) => Math.max(m, Math.hypot(n.x, n.y)), 120);
    const minDim = Math.min(initRect.width, initRect.height);
    zoom = Math.max(0.45, Math.min(1.15, (minDim * 0.38) / maxR));
}
let dragging = false, draggedNode = null, moved = false, dragX = 0, dragY = 0;
let hovered = null;
let settledFrames = 0;
let frameId = 0;

function wake() {
    settledFrames = 0;
    if (!frameId) {
        frameId = requestAnimationFrame(tick);
    }
}

const ro = new ResizeObserver(resize);
ro.observe(canvas);
resize();

const screenToWorld = (sx, sy) => {
    const rect = canvas.getBoundingClientRect();
    return {
        x: (sx - rect.width / 2 - camX) / zoom,
        y: (sy - rect.height / 2 - camY) / zoom,
    };
};

const onMouseDown = (e) => {
    const rect = canvas.getBoundingClientRect();
    const w = screenToWorld(e.clientX - rect.left, e.clientY - rect.top);
    const hitR = ((cfg.node_size || 6) + 7) / zoom;
    draggedNode = nodes.find(n => Math.hypot(n.x - w.x, n.y - w.y) <= hitR) || null;
    dragging = true; moved = false;
    dragX = e.clientX; dragY = e.clientY;
    canvas.style.cursor = "grabbing";
    wake();
};
const onMouseMove = (e) => {
    const rect = canvas.getBoundingClientRect();
    const w = screenToWorld(e.clientX - rect.left, e.clientY - rect.top);
    if (dragging) {
        const dx = e.clientX - dragX;
        const dy = e.clientY - dragY;
        if (Math.abs(dx) > 2 || Math.abs(dy) > 2) moved = true;
        if (draggedNode) {
            draggedNode.x = w.x;
            draggedNode.y = w.y;
            draggedNode.vx = 0;
            draggedNode.vy = 0;
        } else {
            camX += dx; camY += dy;
        }
        dragX = e.clientX; dragY = e.clientY;
        wake();
        return;
    }
    const prev = hovered;
    const hitR = ((cfg.node_size || 6) + 7) / zoom;
    hovered = nodes.find(n => Math.hypot(n.x - w.x, n.y - w.y) <= hitR) || null;
    canvas.style.cursor = hovered ? "pointer" : "grab";
    if (hovered !== prev) wake();
};
const onMouseUp = () => {
    dragging = false;
    draggedNode = null;
    canvas.style.cursor = hovered ? "pointer" : "grab";
};
const onClick = () => {
    if (!moved && hovered) {
        dioxus.send(hovered.path);
    }
};
const onWheel = (e) => {
    e.preventDefault();
    const rect = canvas.getBoundingClientRect();
    const mx = e.clientX - rect.left - rect.width / 2;
    const my = e.clientY - rect.top - rect.height / 2;
    const factor = e.deltaY < 0 ? 1.12 : 1 / 1.12;
    const nextZoom = zoom * factor;
    if (nextZoom > 1e-6 && nextZoom < 1e6) {
        const ratio = nextZoom / zoom;
        camX = mx - (mx - camX) * ratio;
        camY = my - (my - camY) * ratio;
        zoom = nextZoom;
    }
    wake();
};

canvas.addEventListener("mousedown", onMouseDown);
window.addEventListener("mousemove", onMouseMove);
window.addEventListener("mouseup", onMouseUp);
canvas.addEventListener("click", onClick);
canvas.addEventListener("wheel", onWheel, { passive: false });

window.__orynthiaGraphCleanup = () => {
    if (frameId) cancelAnimationFrame(frameId);
    frameId = 0;
    ro.disconnect();
    canvas.removeEventListener("mousedown", onMouseDown);
    window.removeEventListener("mousemove", onMouseMove);
    window.removeEventListener("mouseup", onMouseUp);
    canvas.removeEventListener("click", onClick);
    canvas.removeEventListener("wheel", onWheel);
};

const accent = data.dark ? "#8b5cf6" : "#7c5cff";
const nodeFill = data.dark ? "#a1a1aa" : "#52525b";
const dimNodeFill = data.dark ? "rgba(161,161,170,0.22)" : "rgba(82,82,91,0.22)";
const edgeColor = data.dark ? "rgba(161,161,170,0.24)" : "rgba(82,82,91,0.22)";
const dimEdgeColor = data.dark ? "rgba(161,161,170,0.07)" : "rgba(82,82,91,0.07)";
const labelColor = data.dark ? "#e4e4e7" : "#18181b";
const dimLabelColor = data.dark ? "rgba(228,228,231,0.28)" : "rgba(24,24,27,0.28)";

const repel = cfg.repel_force || 950;
const linkDist = cfg.link_distance || 145;
const centerF = cfg.center_force || 0.002;
const baseR = cfg.node_size || 6;
const edgeW = cfg.link_thickness || 1.0;

function tick() {
    frameId = 0;
    if (!canvas.isConnected) {
        ro.disconnect();
        return;
    }

    let energy = 0;
    for (let i = 0; i < nodes.length; i++) {
        const a = nodes[i];
        if (a.is_center && cfg.is_local) {
            a.x = 0; a.y = 0; a.vx = 0; a.vy = 0;
            continue;
        }
        a.vx += -a.x * centerF;
        a.vy += -a.y * centerF;
        for (let j = i + 1; j < nodes.length; j++) {
            const b = nodes[j];
            const dx = a.x - b.x, dy = a.y - b.y;
            const d2 = dx * dx + dy * dy + 1;
            const f = repel / d2;
            a.vx += dx * f; a.vy += dy * f;
            if (!(b.is_center && cfg.is_local)) {
                b.vx -= dx * f; b.vy -= dy * f;
            }
        }
    }
    for (const e of edges) {
        const dx = e.t.x - e.s.x, dy = e.t.y - e.s.y;
        const d = Math.hypot(dx, dy) || 1;
        const f = (d - linkDist) * 0.02;
        const fx = (dx / d) * f, fy = (dy / d) * f;
        if (!(e.s.is_center && cfg.is_local)) { e.s.vx += fx; e.s.vy += fy; }
        if (!(e.t.is_center && cfg.is_local)) { e.t.vx -= fx; e.t.vy -= fy; }
    }
    for (const n of nodes) {
        if (n === draggedNode) { n.vx = 0; n.vy = 0; continue; }
        n.vx *= 0.82; n.vy *= 0.82;
        n.x += n.vx; n.y += n.vy;
        energy += Math.abs(n.vx) + Math.abs(n.vy);
    }

    const w = canvas.width / dpr;
    const h = canvas.height / dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.translate(w / 2 + camX, h / 2 + camY);
    ctx.scale(zoom, zoom);

    ctx.lineWidth = edgeW / zoom;
    for (const e of edges) {
        const isHi = hovered && (e.s === hovered || e.t === hovered);
        ctx.strokeStyle = hovered ? (isHi ? accent : dimEdgeColor) : edgeColor;
        ctx.beginPath();
        ctx.moveTo(e.s.x, e.s.y);
        ctx.lineTo(e.t.x, e.t.y);
        ctx.stroke();

        if (cfg.arrows) {
            const dx = e.t.x - e.s.x, dy = e.t.y - e.s.y;
            const len = Math.hypot(dx, dy) || 1;
            const ux = dx / len, uy = dy / len;
            const rT = e.t.is_center ? baseR * 1.65 : baseR;
            const ax = e.t.x - ux * (rT + 3);
            const ay = e.t.y - uy * (rT + 3);
            const arrowLen = 6 / zoom;
            ctx.beginPath();
            ctx.moveTo(ax, ay);
            ctx.lineTo(ax - ux * arrowLen - uy * arrowLen * 0.5, ay - uy * arrowLen + ux * arrowLen * 0.5);
            ctx.moveTo(ax, ay);
            ctx.lineTo(ax - ux * arrowLen + uy * arrowLen * 0.5, ay - uy * arrowLen - ux * arrowLen * 0.5);
            ctx.stroke();
        }
    }

    const showLabels = cfg.show_labels !== false && zoom > 0.08;
    const fontPx = Math.max(2, Math.min(48, 11 / Math.sqrt(zoom))).toFixed(2);
    ctx.font = `${fontPx}px Segoe UI, sans-serif`;
    ctx.textAlign = "center";
    for (const n of nodes) {
        const isHover = n === hovered;
        const isNb = hovered && neighbors.get(hovered.id)?.has(n.id);
        const r = n.is_center ? baseR * 1.65 : (isHover ? baseR * 1.25 : baseR);
        if (n.is_center) {
            ctx.fillStyle = data.dark ? "rgba(139, 92, 246, 0.22)" : "rgba(124, 92, 255, 0.16)";
            ctx.beginPath();
            ctx.arc(n.x, n.y, r * 1.75, 0, Math.PI * 2);
            ctx.fill();
        }
        ctx.fillStyle = (n.is_center || isHover)
            ? accent
            : (hovered ? (isNb ? nodeFill : dimNodeFill) : nodeFill);
        ctx.beginPath();
        ctx.arc(n.x, n.y, r, 0, Math.PI * 2);
        ctx.fill();

        if (showLabels) {
            ctx.fillStyle = isHover
                ? accent
                : (hovered ? (isNb ? labelColor : dimLabelColor) : labelColor);
            ctx.fillText(n.title, n.x, n.y + r + 13);
        }
    }

    if (energy > 0.05 || dragging) {
        settledFrames = 0;
        frameId = requestAnimationFrame(tick);
    } else if (settledFrames < 10) {
        settledFrames++;
        frameId = requestAnimationFrame(tick);
    }
}
wake();
"##;
