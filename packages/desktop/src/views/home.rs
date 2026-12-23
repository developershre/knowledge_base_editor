use dioxus::prelude::*;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use ui::components::ui::kbd::Kbd;
use ui::components::ui::separator::Separator;
use ui::icons::{
    CommandIcon, FilePlusIcon, FolderOpenIcon, MindVaultLogo, NetworkIcon, SaveIcon, SearchIcon,
};

use crate::components::{DocumentView, LeftSidebar, RightSidebar};
use crate::state::{ActivePage, EditorMode, LeftPanel, WorkspaceState};
use crate::views::{GraphView, SettingsView};

/// Primary MindVault workspace view with collapsible sidebars and central document editor/preview.
#[component]
pub fn Home() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let page = (state.active_page)();
    let mode = (state.editor_mode)();
    let vault = (state.vault)();
    let active_note = (state.active_note_path)();
    let doc_kind = (state.active_doc_kind)();
    let editable = (state.active_doc_editable)();
    let dirty = (state.is_dirty)();

    let vault_name = vault
        .as_ref()
        .map(|v| v.name.clone())
        .unwrap_or_else(|| "Workspace".to_string());

    let note_label = active_note
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Welcome".to_string());

    rsx! {
        div { class: "flex-1 flex min-h-0 overflow-hidden",
            if (state.left_sidebar_open)() {
                LeftSidebar {}
            }

            // Center Workspace
            section { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
                match page {
                    ActivePage::Graph => rsx! { GraphView {} },
                    ActivePage::Settings => rsx! { SettingsView {} },
                    ActivePage::Workspace => rsx! {
                        // Editor header / breadcrumb + mode switcher
                        div { class: "h-9 shrink-0 px-3 border-b border-border flex items-center justify-between text-xs select-none",
                            div { class: "flex items-center gap-2 text-muted-foreground min-w-0",
                                span { class: "truncate", "{vault_name}" }
                                span { "/" }
                                span { class: "text-foreground font-medium truncate", "{note_label}" }
                                if active_note.is_some() {
                                    Badge { variant: BadgeVariant::Outline, class: "text-[10px] px-1.5 py-0",
                                        "{doc_kind.badge_label()}"
                                    }
                                }
                                if dirty {
                                    Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0",
                                        "Unsaved"
                                    }
                                }
                            }
                            div { class: "flex items-center gap-1 shrink-0",
                                if active_note.is_some() && editable {
                                    Button {
                                        variant: if dirty { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-6 px-2 text-xs gap-1 mr-1",
                                        onclick: move |_| state.save_active_note(),
                                        SaveIcon { size: 12 }
                                        "Save"
                                    }
                                }
                                Button {
                                    variant: if mode == EditorMode::Hybrid { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                    size: ButtonSize::Sm,
                                    class: "h-6 px-2 text-xs",
                                    onclick: move |_| state.editor_mode.set(EditorMode::Hybrid),
                                    "Preview"
                                }
                                if editable {
                                    Button {
                                        variant: if mode == EditorMode::Split { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-6 px-2 text-xs",
                                        onclick: move |_| state.editor_mode.set(EditorMode::Split),
                                        "Split"
                                    }
                                    Button {
                                        variant: if mode == EditorMode::Source { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        class: "h-6 px-2 text-xs",
                                        onclick: move |_| state.editor_mode.set(EditorMode::Source),
                                        "Source"
                                    }
                                }
                            }
                        }

                        if active_note.is_some() {
                            DocumentView {}
                        } else {
                            // Central Welcome Card when no document is open
                            div { class: "flex-1 flex items-center justify-center p-6 min-h-0 overflow-hidden",
                                Card { class: "w-full max-w-md border-border/80 shadow-sm",
                                    CardHeader { class: "items-center text-center pb-3",
                                        div { class: "h-11 w-11 rounded-lg bg-primary/10 text-primary flex items-center justify-center mb-2",
                                            MindVaultLogo { size: 24 }
                                        }
                                        CardTitle { class: "text-lg font-semibold tracking-tight",
                                            "MindVault Editor"
                                        }
                                        CardDescription { class: "text-xs",
                                            if vault.is_some() {
                                                "Select a document (Markdown, YAML, TXT, PDF) from Explorer or create a new note."
                                            } else {
                                                "Local-first knowledge base. Open a folder to preview and edit documents."
                                            }
                                        }
                                    }
                                    CardContent { class: "space-y-4",
                                        div { class: "grid grid-cols-2 gap-2",
                                            Button {
                                                class: "w-full justify-start gap-2 text-xs",
                                                onclick: move |_| state.new_note_dialog_open.set(true),
                                                FilePlusIcon { size: 14 }
                                                "New Note"
                                            }
                                            Button {
                                                variant: ButtonVariant::Secondary,
                                                class: "w-full justify-start gap-2 text-xs",
                                                onclick: move |_| state.open_vault_dialog(),
                                                FolderOpenIcon { size: 14 }
                                                "Open Vault"
                                            }
                                        }

                                        Separator {}

                                        div { class: "space-y-2 text-xs text-muted-foreground",
                                            div { class: "flex items-center justify-between",
                                                span { class: "flex items-center gap-2",
                                                    SearchIcon { size: 13 }
                                                    "Quick Switcher"
                                                }
                                                Button {
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    class: "h-auto p-0",
                                                    onclick: move |_| {
                                                        state.left_sidebar_open.set(true);
                                                        state.left_panel.set(LeftPanel::Search);
                                                    },
                                                    Kbd { "Ctrl + O" }
                                                }
                                            }
                                            div { class: "flex items-center justify-between",
                                                span { class: "flex items-center gap-2",
                                                    CommandIcon { size: 13 }
                                                    "New Note"
                                                }
                                                Kbd { "Ctrl + N" }
                                            }
                                            div { class: "flex items-center justify-between",
                                                span { class: "flex items-center gap-2",
                                                    NetworkIcon { size: 13 }
                                                    "Knowledge Graph"
                                                }
                                                Button {
                                                    variant: ButtonVariant::Link,
                                                    size: ButtonSize::Sm,
                                                    class: "h-auto p-0 text-xs",
                                                    onclick: move |_| state.active_page.set(ActivePage::Graph),
                                                    "Open"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }

            if (state.right_sidebar_open)() {
                RightSidebar {}
            }
        }
    }
}
