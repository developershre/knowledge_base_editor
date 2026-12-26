use dioxus::prelude::*;
use mindvault_core::db_builder::{
    DbColumn, DbEngine, DbSchemaDocument, DbTable, ERD_PALETTE, FieldType, SchemaDiagnostic,
};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::separator::Separator;
use ui::icons::{CodeIcon, CopyIcon, GridIcon, LinkIcon, NetworkIcon, PlusIcon, SaveIcon, TrashIcon};

use crate::state::WorkspaceState;

const TABLE_CARD_W: f64 = 280.0;
const TABLE_HEADER_H: f64 = 38.0;
const TABLE_ROW_H: f64 = 28.0;

/// Professional Bidirectional Code-and-Diagram ERD Studio for SQL, PostgreSQL, and MongoDB (Mongoose).
#[component]
pub fn DbBuilderView() -> Element {
    let mut state = use_context::<WorkspaceState>();

    // Source-of-truth code buffer edited by the user
    let mut loaded_db_path = use_signal(|| Option::<std::path::PathBuf>::None);
    let mut code_text = use_signal(|| (state.db_schema)().generate_code());
    let mut diagnostics = use_signal(Vec::<SchemaDiagnostic>::new);
    let mut selected_table_idx = use_signal(|| Option::<usize>::None);
    let mut show_code_panel = use_signal(|| false);
    let mut code_pane_width = use_signal(|| 440.0_f64);
    let mut resizing_code = use_signal(|| Option::<(f64, f64)>::None);

    let active_path = (state.active_note_path)();
    let active_kind = (state.active_doc_kind)();
    let is_db_file = active_path.is_some()
        && active_kind == mindvault_core::DocumentKind::Database;

    if is_db_file && loaded_db_path() != active_path {
        loaded_db_path.set(active_path.clone());
        let raw = (state.active_note_content)();
        let doc = if raw.trim().is_empty() {
            DbSchemaDocument::starter_blog()
        } else {
            DbSchemaDocument::from_json(&raw)
        };
        let gen_code = doc.generate_code();
        state.db_schema.set(doc);
        code_text.set(gen_code);
        diagnostics.set(Vec::new());
        selected_table_idx.set(None);
    } else if !is_db_file && loaded_db_path().is_some() {
        loaded_db_path.set(None);
    }

    // Keep `.dbschema` file content in sync whenever `state.db_schema` is edited
    use_effect(move || {
        let s = (state.db_schema)();
        let ap = (state.active_note_path)();
        let ak = (state.active_doc_kind)();
        if ap.is_some() && ak == mindvault_core::DocumentKind::Database && (loaded_db_path)() == ap {
            let next_json = s.to_json();
            if (state.active_note_content)() != next_json {
                state.active_note_content.set(next_json);
                state.is_dirty.set(true);
            }
        }
    });

    // Infinite ERD Canvas Pan / Zoom / Drag state
    let mut pan_x = use_signal(|| 24.0_f64);
    let mut pan_y = use_signal(|| 24.0_f64);
    let mut zoom = use_signal(|| 1.0_f64);
    let mut panning = use_signal(|| false);
    let mut pan_start = use_signal(|| (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64));
    let mut dragging_table = use_signal(|| Option::<(usize, f64, f64, f64, f64)>::None);

    let schema = (state.db_schema)();
    let dark = (state.dark_mode)();
    let cur_code = (code_text)();
    let cur_diags = (diagnostics)();
    let cur_sel = (selected_table_idx)();
    let cur_zoom = (zoom)();
    let cur_px = (pan_x)();
    let cur_py = (pan_y)();
    let cur_code_w = (code_pane_width)();

    let table_count = schema.tables.len();
    let table_names: Vec<String> = schema.tables.iter().map(|t| t.name.clone()).collect();
    let item_noun = if schema.engine == DbEngine::MongoDb {
        "Model"
    } else {
        "Table"
    };

    // Count relations & precompute SVG relationship paths
    struct RelLine {
        d: String,
        sx: f64,
        sy: f64,
        ex: f64,
        ey: f64,
        src_dir: f64,
        dst_dir: f64,
        color: String,
        highlighted: bool,
    }
    let mut rel_lines: Vec<RelLine> = Vec::new();
    for (src_idx, src_t) in schema.tables.iter().enumerate() {
        for (src_col_idx, col) in src_t.columns.iter().enumerate() {
            let Some(ref target_t_name) = col.ref_table else {
                continue;
            };
            let Some((dst_idx, dst_t)) = schema
                .tables
                .iter()
                .enumerate()
                .find(|(_, t)| t.name.eq_ignore_ascii_case(target_t_name))
            else {
                continue;
            };
            let dst_col_idx = col
                .ref_column
                .as_ref()
                .and_then(|rc| {
                    dst_t
                        .columns
                        .iter()
                        .position(|c| c.name.eq_ignore_ascii_case(rc))
                })
                .unwrap_or(0);

            let sy = src_t.y
                + TABLE_HEADER_H
                + (src_col_idx as f64) * TABLE_ROW_H
                + TABLE_ROW_H * 0.5;
            let ey = dst_t.y
                + TABLE_HEADER_H
                + (dst_col_idx as f64) * TABLE_ROW_H
                + TABLE_ROW_H * 0.5;

            let src_center = src_t.x + TABLE_CARD_W * 0.5;
            let dst_center = dst_t.x + TABLE_CARD_W * 0.5;
            let (sx, ex, c1x, c2x, src_dir, dst_dir) = if dst_center >= src_center {
                let sx = src_t.x + TABLE_CARD_W;
                let ex = dst_t.x;
                let dx = ((ex - sx).abs() * 0.5).max(52.0);
                (sx, ex, sx + dx, ex - dx, 1.0, -1.0)
            } else {
                let sx = src_t.x;
                let ex = dst_t.x + TABLE_CARD_W;
                let dx = ((ex - sx).abs() * 0.5).max(52.0);
                (sx, ex, sx - dx, ex + dx, -1.0, 1.0)
            };
            let d = format!(
                "M {sx:.1} {sy:.1} C {c1x:.1} {sy:.1}, {c2x:.1} {ey:.1}, {ex:.1} {ey:.1}"
            );
            let highlighted = cur_sel == Some(src_idx) || cur_sel == Some(dst_idx);
            rel_lines.push(RelLine {
                d,
                sx,
                sy,
                ex,
                ey,
                src_dir,
                dst_dir,
                color: src_t.color.clone(),
                highlighted,
            });
        }
    }
    let rel_count = rel_lines.len();
    let has_selection = cur_sel.is_some();

    let grid_bg = if dark {
        "radial-gradient(circle, rgba(255,255,255,0.09) 1px, transparent 1px)"
    } else {
        "radial-gradient(circle, rgba(15,23,42,0.11) 1px, transparent 1px)"
    };
    let grid_step = (22.0 * cur_zoom).max(8.0);
    let line_count = cur_code.lines().count().max(1);

    let code_for_copy = cur_code.clone();
    let code_for_save = cur_code.clone();
    let code_for_note = cur_code.clone();

    rsx! {
        div {
            class: "flex-1 flex flex-col min-h-0 bg-background text-foreground",
            onmousemove: move |e| {
                if let Some((mx0, w0)) = (resizing_code)() {
                    let dx = e.client_coordinates().x - mx0;
                    code_pane_width.set((w0 + dx).clamp(280.0, 720.0));
                }
            },
            onmouseup: move |_| {
                resizing_code.set(None);
            },

            // Top Professional Toolbar (aligned with h-10 shadcn header pattern)
            div { class: "h-10 shrink-0 px-4 bg-background flex items-center justify-between gap-3",
                div { class: "flex items-center gap-3 min-w-0",
                    div { class: "flex items-center gap-1.5",
                        span { class: "h-2 w-2 rounded-full bg-primary" }
                        span { class: "text-xs font-semibold tracking-wide text-foreground",
                            "ERD Studio"
                        }
                    }
                    input {
                        r#type: "text",
                        value: "{schema.name}",
                        placeholder: "database_name",
                        class: "h-7 w-40 rounded-md border border-border bg-background px-2.5 text-xs font-mono text-foreground focus:outline-none focus:border-primary",
                        oninput: move |e| {
                            let mut s = (state.db_schema)();
                            s.name = e.value();
                            let next_code = s.generate_code();
                            state.db_schema.set(s);
                            code_text.set(next_code);
                            diagnostics.set(Vec::new());
                        },
                    }
                    // Engine Switcher (converts schema to target dialect)
                    div { class: "inline-flex items-center rounded-md border border-border bg-background p-0.5 gap-0.5",
                        for eng in DbEngine::ALL {
                            button {
                                r#type: "button",
                                class: if schema.engine == eng {
                                    "px-2.5 py-1 rounded text-xs font-medium bg-primary text-primary-foreground cursor-pointer transition-colors"
                                } else {
                                    "px-2.5 py-1 rounded text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-accent cursor-pointer transition-colors"
                                },
                                onclick: move |_| {
                                    let mut s = (state.db_schema)();
                                    s.engine = eng;
                                    let next_code = s.generate_code();
                                    state.db_schema.set(s);
                                    code_text.set(next_code);
                                    diagnostics.set(Vec::new());
                                },
                                "{eng.label()}"
                            }
                        }
                    }
                    // Schema Templates Selector
                    select {
                        class: "h-7 rounded-md border border-border bg-background px-2 text-xs text-foreground focus:outline-none focus:border-primary cursor-pointer",
                        onchange: move |e| {
                            let eng = (state.db_schema)().engine;
                            let next = match e.value().as_str() {
                                "blog" => {
                                    let mut d = DbSchemaDocument::starter_blog();
                                    d.engine = eng;
                                    d
                                }
                                "ecommerce" => DbSchemaDocument::starter_ecommerce(eng),
                                "auth" => DbSchemaDocument::starter_auth(eng),
                                "blank" => DbSchemaDocument {
                                    name: "new_schema".to_string(),
                                    engine: eng,
                                    tables: Vec::new(),
                                },
                                _ => return,
                            };
                            let next_code = next.generate_code();
                            state.db_schema.set(next);
                            code_text.set(next_code);
                            diagnostics.set(Vec::new());
                            selected_table_idx.set(None);
                            pan_x.set(24.0);
                            pan_y.set(24.0);
                            zoom.set(1.0);
                        },
                        option { value: "", selected: true, disabled: true, "Templates…" }
                        option { value: "blog", "Blog Platform" }
                        option { value: "ecommerce", "E-Commerce Core" }
                        option { value: "auth", "Auth & RBAC" }
                        option { value: "blank", "Blank Schema" }
                    }
                }

                div { class: "flex items-center gap-2 shrink-0",
                    Button {
                        variant: if show_code_panel() { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        class: "h-7 text-xs gap-1.5",
                        onclick: move |_| show_code_panel.set(!show_code_panel()),
                        CodeIcon { size: 12 }
                        if show_code_panel() { "Hide Code" } else { "Show Code" }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "h-7 text-xs gap-1.5",
                        onclick: move |_| {
                            state.db_schema.write().auto_layout();
                            pan_x.set(24.0);
                            pan_y.set(24.0);
                            zoom.set(1.0);
                        },
                        GridIcon { size: 12 }
                        "Auto Layout"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "h-7 text-xs gap-1.5",
                        onclick: move |_| {
                            WorkspaceState::copy_to_clipboard(&code_for_copy);
                            state.notify("Copied schema code to clipboard");
                        },
                        CopyIcon { size: 12 }
                        "Copy"
                    }
                    if !is_db_file && (state.active_note_path)().is_some() && (state.active_doc_editable)() {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "h-7 text-xs gap-1",
                            title: "Embed live schema preview into active note",
                            onclick: move |_| {
                                let frag = cur_sel
                                    .and_then(|idx| (state.db_schema)().tables.get(idx).map(|t| format!("#{}", t.name)))
                                    .unwrap_or_default();
                                state.push_note_undo();
                                let mut cur = (state.active_note_content)();
                                if !cur.is_empty() && !cur.ends_with('\n') {
                                    cur.push('\n');
                                }
                                cur.push_str(&format!("\n![[Schema{frag}]]\n"));
                                state.active_note_content.set(cur);
                                state.is_dirty.set(true);
                                state.notify(format!("Linked ![[Schema{frag}]] in active note"));
                            },
                            LinkIcon { size: 12 }
                            "Link Note"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "h-7 text-xs",
                            title: "Insert raw schema code block into active note",
                            onclick: move |_| {
                                let lang = if schema.engine == DbEngine::MongoDb { "js" } else { "sql" };
                                state.push_note_undo();
                                let mut cur = (state.active_note_content)();
                                if !cur.is_empty() && !cur.ends_with('\n') {
                                    cur.push('\n');
                                }
                                cur.push_str(&format!("\n```{lang}\n{code_for_note}```\n"));
                                state.active_note_content.set(cur);
                                state.is_dirty.set(true);
                                state.notify("Inserted schema into active note");
                            },
                            "Insert Code"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "h-7 text-xs gap-1",
                        title: "Add this schema to Canvas",
                        onclick: move |_| {
                            let s = (state.db_schema)();
                            let eng = match s.engine {
                                DbEngine::Sql => "sql",
                                DbEngine::Postgres => "postgres",
                                DbEngine::MongoDb => "mongodb",
                            }.to_string();
                            state.add_node_to_active_canvas(
                                mindvault_core::canvas::CanvasNodeKind::Schema {
                                    title: s.name.clone(),
                                    engine: eng,
                                    code: s.generate_code(),
                                },
                                280.0,
                                170.0,
                            );
                        },
                        NetworkIcon { size: 12 }
                        "To Canvas"
                    }
                    Button {
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        class: "h-7 text-xs gap-1.5",
                        onclick: move |_| {
                            if is_db_file {
                                state.save_active_note();
                                return;
                            }
                            let Some(info) = (state.vault)() else {
                                state.notify("Open a vault first to save schema file");
                                return;
                            };
                            let s = (state.db_schema)();
                            let ext = s.engine.file_ext();
                            let safe_name: String = s
                                .name
                                .trim()
                                .chars()
                                .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
                                .collect();
                            let fname = if safe_name.is_empty() {
                                format!("schema.{ext}")
                            } else {
                                format!("{safe_name}.{ext}")
                            };
                            let full = info.root_path.join(&fname);
                            if std::fs::write(&full, &code_for_save).is_ok() {
                                state.refresh_tree();
                                state.notify(format!("Saved {fname} to vault"));
                            } else {
                                state.notify("Failed to save schema file");
                            }
                        },
                        SaveIcon { size: 12 }
                        "Save"
                    }
                }
            }
            Separator {}

            // Main Split Workspace: Left Schema Code Editor + Right Visual ERD Canvas
            div { class: "flex-1 flex min-h-0 overflow-hidden",
                if show_code_panel() {
                    div {
                        class: "shrink-0 border-r border-border bg-card/40 flex flex-col min-h-0",
                        style: "width: {cur_code_w}px;",

                        // Code Editor Sub-Header
                        div { class: "h-9 shrink-0 px-3 border-b border-border/70 bg-muted/20 flex items-center justify-between gap-2",
                            span { class: "text-[11px] font-mono font-medium text-muted-foreground truncate",
                                "{schema.engine.dialect_hint()}"
                            }
                            div { class: "flex items-center gap-1.5 shrink-0",
                                button {
                                    r#type: "button",
                                    class: "rounded border border-border bg-background px-2 py-0.5 text-[11px] font-medium hover:bg-accent cursor-pointer",
                                    onclick: move |_| {
                                        let formatted = (state.db_schema)().generate_code();
                                        code_text.set(formatted);
                                        diagnostics.set(Vec::new());
                                    },
                                    "Format"
                                }
                            }
                        }

                        // Code Editor with Line-Number Gutter
                        div { class: "flex-1 flex min-h-0 overflow-hidden bg-background/80",
                            div {
                                class: "w-11 shrink-0 py-3 pr-2 text-right font-mono text-[12px] leading-[20px] text-muted-foreground/50 select-none bg-muted/15 border-r border-border/50 overflow-hidden",
                                for ln in 1..=line_count {
                                    div { "{ln}" }
                                }
                            }
                            textarea {
                                class: "flex-1 w-full h-full resize-none bg-transparent py-3 px-3 font-mono text-[12px] leading-[20px] text-foreground focus:outline-none overflow-auto whitespace-pre",
                                spellcheck: "false",
                                value: "{cur_code}",
                                placeholder: "Write CREATE TABLE ..., Mongoose Schema, or double-click the canvas to add tables...",
                                oninput: move |e| {
                                    let val = e.value();
                                    let parsed = (state.db_schema)().parse_from_code(&val);
                                    code_text.set(val);
                                    state.db_schema.set(parsed.document);
                                    diagnostics.set(parsed.diagnostics);
                                },
                            }
                        }

                        // Live Parse Diagnostics Footer
                        div { class: "shrink-0 border-t border-border/70 bg-muted/20 px-3 py-1.5 text-[11px] font-mono",
                            if cur_diags.is_empty() {
                                div { class: "flex items-center justify-between text-emerald-500",
                                    span { "✓ Bidirectional sync" }
                                    span { class: "text-muted-foreground", "{table_count} {item_noun}s · {rel_count} FKs" }
                                }
                            } else {
                                div { class: "space-y-0.5 max-h-20 overflow-y-auto",
                                    for d in &cur_diags {
                                        div {
                                            class: if d.is_error { "text-rose-400 truncate" } else { "text-amber-400 truncate" },
                                            "Line {d.line}: {d.message}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Resizable Split Handle
                    div {
                        class: "w-1 shrink-0 cursor-col-resize bg-transparent hover:bg-primary/50 transition-colors",
                        onmousedown: move |e| {
                            resizing_code.set(Some((e.client_coordinates().x, (code_pane_width)())));
                        },
                    }
                }

                // Right/Center: Interactive Bidirectional Visual ERD Canvas
                div {
                    class: "flex-1 relative min-w-0 min-h-0 overflow-hidden select-none cursor-grab active:cursor-grabbing",
                    style: "background-image: {grid_bg}; background-size: {grid_step}px {grid_step}px; background-position: {cur_px}px {cur_py}px;",
                    onmousedown: move |e| {
                        let c = e.client_coordinates();
                        selected_table_idx.set(None);
                        panning.set(true);
                        pan_start.set((c.x, c.y, (pan_x)(), (pan_y)()));
                    },
                    onmousemove: move |e| {
                        let c = e.client_coordinates();
                        if let Some((t_idx, mx0, my0, tx0, ty0)) = (dragging_table)() {
                            let dx = (c.x - mx0) / cur_zoom;
                            let dy = (c.y - my0) / cur_zoom;
                            if let Some(t) = state.db_schema.write().tables.get_mut(t_idx) {
                                t.x = (tx0 + dx).round();
                                t.y = (ty0 + dy).round();
                            }
                        } else if (panning)() {
                            let (mx0, my0, px0, py0) = (pan_start)();
                            pan_x.set(px0 + (c.x - mx0));
                            pan_y.set(py0 + (c.y - my0));
                        }
                    },
                    onmouseup: move |_| {
                        dragging_table.set(None);
                        panning.set(false);
                    },
                    onmouseleave: move |_| {
                        dragging_table.set(None);
                        panning.set(false);
                    },
                    onwheel: move |e| {
                        let delta = e.delta().strip_units().y;
                        let factor = if delta < 0.0 { 1.08 } else { 0.92 };
                        zoom.set((cur_zoom * factor).clamp(0.35, 2.0));
                    },

                    // Top-Left Canvas Action Pill (+ Create Table/Model directly on Diagram -> updates Code)
                    div {
                        class: "absolute top-3 left-3 z-10 flex items-center gap-2",
                        onmousedown: move |e| e.stop_propagation(),
                        button {
                            r#type: "button",
                            class: "inline-flex items-center gap-1.5 rounded-lg border border-border bg-card/95 backdrop-blur px-3 py-1.5 text-xs font-medium text-foreground shadow-sm hover:bg-accent cursor-pointer",
                            onclick: move |_| {
                                let mut s = (state.db_schema)();
                                let n = s.tables.len() + 1;
                                let name = if s.engine == DbEngine::MongoDb {
                                    format!("model_{n}")
                                } else {
                                    format!("table_{n}")
                                };
                                let id_col = if s.engine == DbEngine::MongoDb {
                                    DbColumn {
                                        primary_key: true,
                                        nullable: false,
                                        ..DbColumn::new("_id", FieldType::ObjectId)
                                    }
                                } else {
                                    DbColumn {
                                        primary_key: true,
                                        nullable: false,
                                        ..DbColumn::new("id", FieldType::Id)
                                    }
                                };
                                s.tables.push(DbTable {
                                    id: format!("tbl_{n}"),
                                    name,
                                    x: 100.0 + ((n % 3) as f64) * 320.0,
                                    y: 90.0 + ((n / 3) as f64) * 240.0,
                                    color: ERD_PALETTE[n % ERD_PALETTE.len()].to_string(),
                                    columns: vec![
                                        id_col,
                                        DbColumn {
                                            nullable: false,
                                            ..DbColumn::new("name", FieldType::Text)
                                        },
                                    ],
                                });
                                let new_idx = s.tables.len() - 1;
                                let next_code = s.generate_code();
                                state.db_schema.set(s);
                                code_text.set(next_code);
                                diagnostics.set(Vec::new());
                                selected_table_idx.set(Some(new_idx));
                            },
                            PlusIcon { size: 12 }
                            "New {item_noun}"
                        }
                        if cur_sel.is_some() {
                            span { class: "rounded-lg border border-primary/40 bg-primary/10 px-2.5 py-1 text-[11px] text-primary",
                                "Editing card — changes sync to code"
                            }
                        }
                    }

                    // Top-Right Canvas Stats HUD
                    div {
                        class: "absolute top-3 right-3 z-10 flex items-center gap-2 rounded-lg border border-border bg-card/90 backdrop-blur px-3 py-1.5 text-[11px] shadow-sm",
                        onmousedown: move |e| e.stop_propagation(),
                        span { class: "font-semibold text-foreground", "{schema.engine.label()}" }
                        span { class: "text-border", "•" }
                        span { class: "font-mono text-muted-foreground", "{table_count} {item_noun}s" }
                        span { class: "text-border", "•" }
                        span { class: "font-mono text-muted-foreground", "{rel_count} FKs" }
                    }

                    // Empty Canvas Hint
                    if schema.tables.is_empty() {
                        div { class: "absolute inset-0 flex items-center justify-center pointer-events-none",
                            div { class: "rounded-xl border border-dashed border-border bg-card/70 px-6 py-5 text-center max-w-sm",
                                p { class: "text-sm font-medium text-foreground mb-1", "No {item_noun}s yet" }
                                p { class: "text-xs text-muted-foreground",
                                    "Write schema code on the left or click '+ New {item_noun}' above to start."
                                }
                            }
                        }
                    }

                    // Transformed World Layer
                    div {
                        class: "absolute inset-0 origin-top-left pointer-events-none",
                        style: "transform: translate({cur_px}px, {cur_py}px) scale({cur_zoom});",

                        // SVG Relationship Lines with Crow's-Foot & 1-Tick Markers
                        svg {
                            class: "overflow-visible pointer-events-none absolute top-0 left-0",
                            width: "1",
                            height: "1",
                            for rel in rel_lines {
                                {
                                    let stroke_w = if rel.highlighted { "2.5" } else { "1.75" };
                                    let opacity = if !has_selection || rel.highlighted { "0.88" } else { "0.25" };
                                    let cx = rel.sx + rel.src_dir * 9.0;
                                    let cy_top = rel.sy - 5.0;
                                    let cy_bot = rel.sy + 5.0;
                                    let tx = rel.ex + rel.dst_dir * 7.0;
                                    let ty_top = rel.ey - 5.0;
                                    let ty_bot = rel.ey + 5.0;
                                    rsx! {
                                        g { opacity: "{opacity}",
                                            path {
                                                d: "{rel.d}",
                                                fill: "none",
                                                stroke: "{rel.color}",
                                                stroke_width: "{stroke_w}",
                                            }
                                            line { x1: "{rel.sx}", y1: "{rel.sy}", x2: "{cx}", y2: "{cy_top}", stroke: "{rel.color}", stroke_width: "{stroke_w}" }
                                            line { x1: "{rel.sx}", y1: "{rel.sy}", x2: "{cx}", y2: "{cy_bot}", stroke: "{rel.color}", stroke_width: "{stroke_w}" }
                                            line { x1: "{tx}", y1: "{ty_top}", x2: "{tx}", y2: "{ty_bot}", stroke: "{rel.color}", stroke_width: "{stroke_w}" }
                                            circle { cx: "{rel.ex}", cy: "{rel.ey}", r: "3.5", fill: "{rel.color}" }
                                        }
                                    }
                                }
                            }
                        }

                        // Draggable & Directly Editable Table / Model Cards
                        for (t_idx, tbl) in schema.tables.iter().enumerate() {
                            {
                                let is_sel = cur_sel == Some(t_idx);
                                let tx = tbl.x;
                                let ty = tbl.y;
                                let hdr_col = tbl.color.clone();
                                let other_tables: Vec<String> = table_names
                                    .iter()
                                    .filter(|n| *n != &tbl.name)
                                    .cloned()
                                    .collect();
                                rsx! {
                                    div {
                                        key: "erd-card-{t_idx}",
                                        style: "left: {tx}px; top: {ty}px; width: {TABLE_CARD_W}px;",
                                        class: if is_sel {
                                            "pointer-events-auto absolute rounded-lg border-2 border-primary bg-card shadow-2xl overflow-hidden cursor-default"
                                        } else {
                                            "pointer-events-auto absolute rounded-lg border border-border bg-card shadow-lg overflow-hidden cursor-default hover:border-border/80"
                                        },
                                        onmousedown: move |e| {
                                            e.stop_propagation();
                                            selected_table_idx.set(Some(t_idx));
                                            let c = e.client_coordinates();
                                            dragging_table.set(Some((t_idx, c.x, c.y, tx, ty)));
                                        },
                                        // Colored Header Bar
                                        div {
                                            style: "height: {TABLE_HEADER_H}px; border-top: 3.5px solid {hdr_col};",
                                            class: "px-2.5 bg-muted/60 border-b border-border flex items-center justify-between gap-1.5 cursor-move",
                                            if is_sel {
                                                input {
                                                    r#type: "text",
                                                    value: "{tbl.name}",
                                                    class: "h-6 flex-1 min-w-0 rounded border border-border/80 bg-background px-1.5 font-mono text-xs font-semibold text-foreground focus:outline-none focus:border-primary",
                                                    onmousedown: move |e| e.stop_propagation(),
                                                    oninput: move |e| {
                                                        let mut s = (state.db_schema)();
                                                        if let Some(t) = s.tables.get_mut(t_idx) {
                                                            t.name = e.value();
                                                        }
                                                        let next_code = s.generate_code();
                                                        state.db_schema.set(s);
                                                        code_text.set(next_code);
                                                        diagnostics.set(Vec::new());
                                                    },
                                                }
                                                div {
                                                    class: "flex items-center gap-1 shrink-0",
                                                    onmousedown: move |e| e.stop_propagation(),
                                                    for hex in ERD_PALETTE {
                                                        button {
                                                            r#type: "button",
                                                            class: "h-2.5 w-2.5 rounded-full hover:scale-125 transition-transform cursor-pointer",
                                                            style: "background-color: {hex};",
                                                            onclick: move |_| {
                                                                if let Some(t) = state.db_schema.write().tables.get_mut(t_idx) {
                                                                    t.color = hex.to_string();
                                                                }
                                                            },
                                                        }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        title: "Add column",
                                                        class: "ml-0.5 h-5 w-5 rounded inline-flex items-center justify-center hover:bg-accent text-foreground cursor-pointer",
                                                        onclick: move |_| {
                                                            let mut s = (state.db_schema)();
                                                            if let Some(t) = s.tables.get_mut(t_idx) {
                                                                let c_num = t.columns.len() + 1;
                                                                t.columns.push(DbColumn::new(format!("field_{c_num}"), FieldType::Text));
                                                            }
                                                            let next_code = s.generate_code();
                                                            state.db_schema.set(s);
                                                            code_text.set(next_code);
                                                            diagnostics.set(Vec::new());
                                                        },
                                                        PlusIcon { size: 11 }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        title: "Delete {item_noun}",
                                                        class: "h-5 w-5 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive hover:bg-destructive/10 cursor-pointer",
                                                        onclick: move |_| {
                                                            let mut s = (state.db_schema)();
                                                            if t_idx < s.tables.len() {
                                                                s.tables.remove(t_idx);
                                                            }
                                                            let next_code = s.generate_code();
                                                            state.db_schema.set(s);
                                                            code_text.set(next_code);
                                                            diagnostics.set(Vec::new());
                                                            selected_table_idx.set(None);
                                                        },
                                                        TrashIcon { size: 11 }
                                                    }
                                                }
                                            } else {
                                                div { class: "flex items-center gap-2 min-w-0",
                                                    span {
                                                        class: "h-2 w-2 rounded-full shrink-0",
                                                        style: "background-color: {hdr_col};",
                                                    }
                                                    span { class: "font-mono text-xs font-semibold text-foreground truncate",
                                                        "{tbl.name}"
                                                    }
                                                }
                                                span { class: "rounded bg-background/80 px-1.5 py-0.5 text-[10px] font-mono text-muted-foreground",
                                                    "{tbl.columns.len()}"
                                                }
                                            }
                                        }

                                        // Columns (inline editable when card is selected)
                                        div { class: "divide-y divide-border/40",
                                            for (c_idx, col) in tbl.columns.iter().enumerate() {
                                                {
                                                    let ty_label = col.display_type(schema.engine).to_string();
                                                    let cur_ref = col.ref_table.clone().unwrap_or_default();
                                                    let ots = other_tables.clone();
                                                    rsx! {
                                                        if is_sel {
                                                            div {
                                                                key: "sel-col-{t_idx}-{c_idx}",
                                                                style: "height: {TABLE_ROW_H}px;",
                                                                class: "px-2 flex items-center justify-between gap-1 text-[11px] bg-background/40",
                                                                onmousedown: move |e| e.stop_propagation(),
                                                                // Clickable PK/UQ/• badge
                                                                button {
                                                                    r#type: "button",
                                                                    title: "Toggle Primary Key",
                                                                    class: if col.primary_key {
                                                                        "rounded bg-amber-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-amber-400 cursor-pointer shrink-0"
                                                                    } else if col.ref_table.is_some() {
                                                                        "rounded bg-sky-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-sky-400 cursor-pointer shrink-0"
                                                                    } else {
                                                                        "rounded bg-muted px-1 py-0.5 text-[9px] font-bold leading-none text-muted-foreground cursor-pointer shrink-0"
                                                                    },
                                                                    onclick: move |_| {
                                                                        let mut s = (state.db_schema)();
                                                                        if let Some(c) = s.tables.get_mut(t_idx).and_then(|t| t.columns.get_mut(c_idx)) {
                                                                            c.primary_key = !c.primary_key;
                                                                            if c.primary_key { c.nullable = false; }
                                                                        }
                                                                        let next_code = s.generate_code();
                                                                        state.db_schema.set(s);
                                                                        code_text.set(next_code);
                                                                    },
                                                                    if col.primary_key { "PK" } else if col.ref_table.is_some() { "FK" } else { "•" }
                                                                }
                                                                // Inline column name
                                                                input {
                                                                    r#type: "text",
                                                                    value: "{col.name}",
                                                                    class: "h-5 w-20 min-w-0 rounded border border-border/60 bg-background px-1 font-mono text-[10px] text-foreground focus:outline-none focus:border-primary",
                                                                    oninput: move |e| {
                                                                        let mut s = (state.db_schema)();
                                                                        if let Some(c) = s.tables.get_mut(t_idx).and_then(|t| t.columns.get_mut(c_idx)) {
                                                                            c.name = e.value();
                                                                        }
                                                                        let next_code = s.generate_code();
                                                                        state.db_schema.set(s);
                                                                        code_text.set(next_code);
                                                                    },
                                                                }
                                                                // Inline type input
                                                                input {
                                                                    r#type: "text",
                                                                    value: "{ty_label}",
                                                                    class: "h-5 w-20 min-w-0 rounded border border-border/60 bg-background px-1 font-mono text-[10px] text-muted-foreground focus:outline-none focus:border-primary",
                                                                    oninput: move |e| {
                                                                        let val = e.value();
                                                                        let mut s = (state.db_schema)();
                                                                        if let Some(c) = s.tables.get_mut(t_idx).and_then(|t| t.columns.get_mut(c_idx)) {
                                                                            c.field_type = FieldType::from_type_str(&val);
                                                                            c.raw_type = Some(val);
                                                                        }
                                                                        let next_code = s.generate_code();
                                                                        state.db_schema.set(s);
                                                                        code_text.set(next_code);
                                                                    },
                                                                }
                                                                // Compact FK target selector
                                                                select {
                                                                    title: "Foreign Key / Ref",
                                                                    class: "h-5 w-12 rounded border border-border/60 bg-background px-0.5 text-[9px] text-foreground focus:outline-none",
                                                                    value: "{cur_ref}",
                                                                    onchange: move |e| {
                                                                        let val = e.value();
                                                                        let mut s = (state.db_schema)();
                                                                        if let Some(c) = s.tables.get_mut(t_idx).and_then(|t| t.columns.get_mut(c_idx)) {
                                                                            if val.is_empty() {
                                                                                c.ref_table = None;
                                                                                c.ref_column = None;
                                                                            } else {
                                                                                c.ref_table = Some(val);
                                                                                c.ref_column = Some(if s.engine == DbEngine::MongoDb { "_id".to_string() } else { "id".to_string() });
                                                                            }
                                                                        }
                                                                        let next_code = s.generate_code();
                                                                        state.db_schema.set(s);
                                                                        code_text.set(next_code);
                                                                    },
                                                                    option { value: "", "FK" }
                                                                    for ot in ots {
                                                                        option { value: "{ot}", selected: cur_ref == ot, "→ {ot}" }
                                                                    }
                                                                }
                                                                // Delete column
                                                                button {
                                                                    r#type: "button",
                                                                    title: "Remove column",
                                                                    class: "h-5 w-4 rounded inline-flex items-center justify-center text-muted-foreground hover:text-destructive cursor-pointer shrink-0",
                                                                    onclick: move |_| {
                                                                        let mut s = (state.db_schema)();
                                                                        if let Some(t) = s.tables.get_mut(t_idx) {
                                                                            if c_idx < t.columns.len() {
                                                                                t.columns.remove(c_idx);
                                                                            }
                                                                        }
                                                                        let next_code = s.generate_code();
                                                                        state.db_schema.set(s);
                                                                        code_text.set(next_code);
                                                                    },
                                                                    "×"
                                                                }
                                                            }
                                                        } else {
                                                            div {
                                                                key: "ro-col-{t_idx}-{c_idx}",
                                                                style: "height: {TABLE_ROW_H}px;",
                                                                class: "px-2.5 flex items-center justify-between gap-2 text-[11px] hover:bg-muted/30",
                                                                div { class: "flex items-center gap-1.5 min-w-0",
                                                                    if col.primary_key {
                                                                        span { class: "rounded bg-amber-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-amber-400", "PK" }
                                                                    } else if col.ref_table.is_some() {
                                                                        span { class: "rounded bg-sky-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-sky-400", "FK" }
                                                                    } else if col.unique {
                                                                        span { class: "rounded bg-emerald-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-emerald-400", "UQ" }
                                                                    } else if col.indexed {
                                                                        span { class: "rounded bg-violet-500/20 px-1 py-0.5 text-[9px] font-bold leading-none text-violet-400", "IX" }
                                                                    } else {
                                                                        span { class: "w-3 text-center text-muted-foreground/40", "•" }
                                                                    }
                                                                    span { class: "font-mono truncate text-foreground", "{col.name}" }
                                                                    if !col.nullable && !col.primary_key {
                                                                        span { class: "text-rose-400 text-[10px] font-bold", "*" }
                                                                    }
                                                                }
                                                                span { class: "rounded bg-muted/60 px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground shrink-0 max-w-[118px] truncate",
                                                                    "{ty_label}"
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

                    // Bottom-Left Zoom Controls Pill
                    div {
                        class: "absolute bottom-3 left-3 z-10 flex items-center gap-1 rounded-lg border border-border bg-card/90 backdrop-blur px-2 py-1 text-[11px] shadow-md",
                        onmousedown: move |e| e.stop_propagation(),
                        button {
                            r#type: "button",
                            class: "px-1.5 py-0.5 rounded hover:bg-accent cursor-pointer",
                            onclick: move |_| zoom.set((cur_zoom - 0.1).max(0.35)),
                            "−"
                        }
                        span { class: "px-1 font-mono text-muted-foreground", "{(cur_zoom * 100.0).round() as i32}%" }
                        button {
                            r#type: "button",
                            class: "px-1.5 py-0.5 rounded hover:bg-accent cursor-pointer",
                            onclick: move |_| zoom.set((cur_zoom + 0.1).min(2.0)),
                            "+"
                        }
                        button {
                            r#type: "button",
                            class: "px-1.5 py-0.5 rounded hover:bg-accent text-muted-foreground hover:text-foreground cursor-pointer",
                            onclick: move |_| {
                                pan_x.set(24.0);
                                pan_y.set(24.0);
                                zoom.set(1.0);
                            },
                            "Reset"
                        }
                    }
                }
            }
        }
    }
}
