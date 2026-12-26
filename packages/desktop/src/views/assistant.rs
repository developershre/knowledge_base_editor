use dioxus::desktop::use_window;
use dioxus::prelude::*;
use mindvault_core::AssistantScope;
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::separator::Separator;
use ui::icons::{
    ArrowLeftIcon, BookOpenIcon, FolderIcon, FolderOpenIcon, SettingsIcon, SparklesIcon, TrashIcon,
};

use crate::components::assistant_panel::{IconTipButton, ProviderSelect};
use crate::components::AssistantChat;
use crate::state::{ActivePage, WorkspaceState};
use crate::views::open_settings_window;

/// Dedicated full-page AI Knowledge Assistant view built strictly with shadcn components.
#[component]
pub fn AssistantView() -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let vault = (state.vault)();
    let stats = (state.vault_stats)();
    let active_note = (state.active_note_path)();
    let scope = (state.assistant_scope)();
    let providers = (state.ai_providers)();
    let active_provider = state.active_ai_provider();
    let messages_empty = (state.assistant_messages)().is_empty();
    let setup_msg = match &active_provider {
        None => Some((
            "Add an AI provider".to_string(),
            "Configure any OpenAI-compatible, Gemini, or Anthropic endpoint in Settings → AI Assistant.".to_string(),
        )),
        Some(p) => p
            .validation_error()
            .map(|msg| (format!("Finish setting up {}", p.display_name()), msg)),
    };

    rsx! {
        div { class: "flex-1 flex flex-col min-w-0 min-h-0 overflow-hidden bg-background",
            // Single unified header bar
            div { class: "h-10 shrink-0 px-4 flex items-center justify-between gap-3 select-none",
                div { class: "flex items-center gap-2 min-w-0",
                    IconTipButton {
                        tooltip: "Back to Workspace".to_string(),
                        onclick: move |_| state.active_page.set(ActivePage::Workspace),
                        ArrowLeftIcon { size: 15 }
                    }
                    SparklesIcon { size: 15, class: "text-primary" }
                    span { class: "text-sm font-semibold text-foreground truncate",
                        match vault.as_ref() {
                            Some(v) => v.name.clone(),
                            None => "AI Assistant".to_string(),
                        }
                    }
                    if vault.is_some() {
                        Badge { variant: BadgeVariant::Secondary, class: "text-[10px] px-1.5 py-0 font-normal",
                            "{stats.notes_count} notes"
                        }
                    }
                    Badge { variant: BadgeVariant::Outline, class: "text-[10px] px-1.5 py-0 font-normal text-muted-foreground",
                        match scope {
                            AssistantScope::EntireVault => "Scope: Vault",
                            AssistantScope::ActiveNote => "Scope: Note",
                            AssistantScope::ActiveFolder => "Scope: Folder",
                        }
                    }
                }

                // Scope icons, inline setup/provider switcher, and clear action
                div { class: "flex items-center gap-1.5 shrink-0",
                    div { class: "flex items-center gap-0.5",
                        IconTipButton {
                            tooltip: "Scope: Entire vault".to_string(),
                            active: scope == AssistantScope::EntireVault,
                            onclick: move |_| state.assistant_scope.set(AssistantScope::EntireVault),
                            FolderOpenIcon { size: 14 }
                        }
                        IconTipButton {
                            tooltip: if active_note.is_some() {
                                "Scope: Current note".to_string()
                            } else {
                                "Open a note to use note scope".to_string()
                            },
                            active: scope == AssistantScope::ActiveNote,
                            disabled: active_note.is_none(),
                            onclick: move |_| state.assistant_scope.set(AssistantScope::ActiveNote),
                            BookOpenIcon { size: 14 }
                        }
                        IconTipButton {
                            tooltip: if active_note.is_some() {
                                "Scope: Current folder".to_string()
                            } else {
                                "Open a note to use folder scope".to_string()
                            },
                            active: scope == AssistantScope::ActiveFolder,
                            disabled: active_note.is_none(),
                            onclick: move |_| state.assistant_scope.set(AssistantScope::ActiveFolder),
                            FolderIcon { size: 14 }
                        }
                    }

                    if let Some((title, desc)) = setup_msg {
                        Button {
                            variant: ButtonVariant::Soft,
                            size: ButtonSize::Xs,
                            title: "{desc}",
                            class: "gap-2 border border-primary/30 px-2.5 shrink-0",
                            onclick: move |_| open_settings_window(&state, &window),
                            SettingsIcon { size: 12, class: "text-primary shrink-0" }
                            span { class: "whitespace-nowrap", "{title}" }
                            span { class: "text-[11px] text-primary whitespace-nowrap", "Setup" }
                        }
                    } else if !providers.is_empty() {
                        ProviderSelect { class: "max-w-56" }
                    }

                    if !messages_empty {
                        IconTipButton {
                            tooltip: "Clear chat".to_string(),
                            onclick: move |_| state.clear_assistant_chat(),
                            TrashIcon { size: 14 }
                        }
                    }
                }
            }
            Separator {}

            AssistantChat { compact: false }
        }
    }
}
