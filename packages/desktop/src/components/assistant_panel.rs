use dioxus::desktop::use_window;
use dioxus::prelude::*;
use mindvault_core::{
    parse_document_blocks, AssistantScope, BlockKind, ChatMessage, ChatRole, DocumentKind,
    InlineSpan,
};
use ui::components::ui::badge::{Badge, BadgeVariant};
use ui::components::ui::button::{button_class, Button, ButtonSize, ButtonVariant};
use ui::components::ui::card::{CardSize, CardSurface, CardVariant};
use ui::components::ui::scroll_area::{
    ScrollArea, ScrollAreaContent, ScrollAreaOrientation, ScrollAreaViewport,
};
use ui::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger,
};
use ui::components::ui::separator::Separator;
use ui::components::ui::textarea::{Textarea, TextareaSize};
use ui::components::ui::tooltip::{OverlaySide, Tooltip, TooltipContent, TooltipTrigger};
use ui::icons::{
    ArrowDiagonalIcon, BookOpenIcon, ChevronDownIcon, CopyIcon, FilePlusIcon, FolderIcon,
    FolderOpenIcon, NetworkIcon, SendIcon, SettingsIcon, SparklesIcon, SquareCheckIcon, TagIcon,
    TrashIcon,
};

use crate::state::WorkspaceState;
use crate::views::open_settings_window;

/// Reusable shadcn icon-only button wrapped in a shadcn Tooltip.
#[component]
pub fn IconTipButton(
    tooltip: String,
    #[props(default = false)] active: bool,
    #[props(default = false)] disabled: bool,
    #[props(default = false)] dot: bool,
    #[props(default = OverlaySide::Bottom)] side: OverlaySide,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    let variant = if active {
        ButtonVariant::Soft
    } else {
        ButtonVariant::Ghost
    };
    let cls = button_class(
        variant,
        ButtonSize::IconSm,
        ui::components::ui::density::use_density(),
        if active {
            "relative h-7 w-7 text-primary shrink-0"
        } else {
            "relative h-7 w-7 text-muted-foreground hover:text-foreground shrink-0"
        },
    );

    rsx! {
        Tooltip { delay_ms: 250,
            TooltipTrigger {
                disabled,
                class: cls,
                onclick: move |e| onclick.call(e),
                {children}
                if dot {
                    span {
                        style: "position: absolute; top: 4px; right: 4px; width: 6px; height: 6px;",
                        class: "rounded-full bg-primary",
                    }
                }
            }
            TooltipContent {
                side,
                side_offset: 6,
                class: "px-2 py-1 text-[11px] bg-popover text-popover-foreground border border-border shadow-md whitespace-nowrap",
                "{tooltip}"
            }
        }
    }
}

/// Reusable shadcn Select switcher for user-defined AI providers.
#[component]
pub fn ProviderSelect(#[props(default)] class: String) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let providers = (state.ai_providers)();
    let active_provider = state.active_ai_provider();
    let active_id = active_provider
        .as_ref()
        .map(|p| p.id.clone())
        .unwrap_or_default();
    let trigger_label = active_provider
        .as_ref()
        .map(|p| format!("{} · {}", p.display_name(), p.effective_model()))
        .unwrap_or_else(|| "Select provider".to_string());

    rsx! {
        Select {
            value: Some(active_id),
            on_value_change: move |id: String| {
                state.set_active_ai_provider((!id.is_empty()).then_some(id));
            },
            SelectTrigger {
                class: "h-7 px-2 text-xs gap-1.5 {class}",
                span { class: "truncate", "{trigger_label}" }
                ChevronDownIcon { size: 12, class: "text-muted-foreground shrink-0" }
            }
            SelectContent { class: "min-w-48",
                for p in providers {
                    SelectItem {
                        value: p.id.clone(),
                        class: "text-xs",
                        span { class: "truncate", "{p.display_name()} · {p.effective_model()}" }
                    }
                }
            }
        }
    }
}

/// Reusable vault-grounded AI Assistant chat UI built strictly from shadcn components.
#[component]
pub fn AssistantChat(#[props(default = false)] compact: bool) -> Element {
    let mut state = use_context::<WorkspaceState>();
    let window = use_window();
    let win_settings = window.clone();

    let vault = (state.vault)();
    let active_note = (state.active_note_path)();
    let providers = (state.ai_providers)();
    let active_provider = state.active_ai_provider();
    let provider_ready = active_provider.as_ref().is_some_and(|p| p.is_ready());
    let setup_msg = match &active_provider {
        None => Some((
            "Add an AI provider".to_string(),
            "Configure any OpenAI-compatible, Gemini, or Anthropic endpoint in Settings → AI Assistant.".to_string(),
        )),
        Some(p) => p
            .validation_error()
            .map(|msg| (format!("Finish setting up {}", p.display_name()), msg)),
    };
    let scope = (state.assistant_scope)();
    let messages = (state.assistant_messages)();
    let has_messages = !messages.is_empty();
    let loading = (state.assistant_loading)();
    let error = (state.assistant_error)();
    let draft = (state.assistant_draft)();
    let scroll_id = if compact {
        "assistant-scroll-sidebar"
    } else {
        "assistant-scroll-page"
    };

    let msg_count = messages.len();
    use_effect(move || {
        let _ = msg_count;
        let _ = loading;
        let _ = document::eval(&format!(
            "requestAnimationFrame(() => {{ const el = document.getElementById('{scroll_id}'); if (el) el.scrollTop = el.scrollHeight; }});"
        ));
    });

    let quick_prompts: Vec<(&'static str, &'static str, &'static str)> = if active_note.is_some() {
        vec![
            ("summary", "Summary", "Summarize this vault and its main themes."),
            ("note", "Note", "Summarize the current note into concise bullet points."),
            ("links", "Links", "What key connections or recurring ideas appear across my notes?"),
            ("tasks", "Tasks", "List any open questions, TODOs, or next steps mentioned in my notes."),
        ]
    } else {
        vec![
            ("summary", "Summary", "Summarize this vault and its main themes."),
            ("topics", "Topics", "What are the main topics covered in this vault?"),
            ("links", "Links", "What key connections or recurring ideas appear across my notes?"),
            ("tasks", "Tasks", "List any open questions, TODOs, or next steps mentioned in my notes."),
        ]
    };

    let settings_tooltip = match &active_provider {
        Some(p) if p.is_ready() => format!("{} · {} (AI Settings)", p.display_name(), p.effective_model()),
        Some(p) => format!("Finish configuring {}", p.display_name()),
        None => "Add AI provider (Settings)".to_string(),
    };

    let pad_cls = if compact { "p-2.5" } else { "px-5 py-4" };

    rsx! {
        div { class: "flex-1 flex flex-col min-h-0 min-w-0",
            // Toolbar rendered here only in compact sidebar mode (full page places controls in its single top bar)
            if compact {
                div { class: "shrink-0 px-2 py-1.5 flex flex-col gap-1.5",
                    div { class: "flex items-center justify-between gap-1",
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

                        div { class: "flex items-center gap-0.5",
                            if !messages.is_empty() {
                                IconTipButton {
                                    tooltip: "Clear chat".to_string(),
                                    onclick: move |_| state.clear_assistant_chat(),
                                    TrashIcon { size: 14 }
                                }
                            }
                            IconTipButton {
                                tooltip: settings_tooltip.clone(),
                                dot: !provider_ready,
                                onclick: move |_| open_settings_window(&state, &win_settings),
                                SettingsIcon { size: 14 }
                            }
                            IconTipButton {
                                tooltip: "Expand to full view".to_string(),
                                onclick: move |_| state.open_assistant_tab(),
                                ArrowDiagonalIcon { size: 14 }
                            }
                        }
                    }

                    if !providers.is_empty() {
                        ProviderSelect { class: "w-full" }
                    }
                }
                Separator {}

                if let Some((title, desc)) = setup_msg {
                    div { class: "shrink-0 px-2.5 pt-2",
                        Button {
                            variant: ButtonVariant::Soft,
                            size: ButtonSize::Xs,
                            title: "{desc}",
                            class: "w-full justify-between gap-2 border border-primary/30 px-2.5",
                            onclick: move |_| open_settings_window(&state, &window),
                            span { class: "inline-flex items-center gap-1.5 truncate",
                                SettingsIcon { size: 13, class: "text-primary shrink-0" }
                                span { class: "truncate", "{title}" }
                            }
                            span { class: "text-[11px] text-primary shrink-0", "Setup" }
                        }
                    }
                }
            }

            // Full-width chat message stream wrapped in shadcn ScrollArea
            ScrollArea {
                orientation: ScrollAreaOrientation::Vertical,
                class: "flex-1 min-h-0",
                ScrollAreaViewport {
                    id: "{scroll_id}",
                    class: "h-full w-full overflow-y-auto overflow-x-hidden {pad_cls}",
                    ScrollAreaContent { class: "w-full space-y-3",
                    if messages.is_empty() {
                        div {
                            class: if compact {
                                "py-5 flex flex-col items-center text-center gap-3"
                            } else {
                                "py-10 flex flex-col items-center text-center gap-4"
                            },
                            CardSurface {
                                variant: CardVariant::Primary,
                                size: CardSize::Xs,
                                class: "h-9 w-9 p-0 flex items-center justify-center rounded-xl bg-primary/10 border-primary/30 text-primary",
                                SparklesIcon { size: 18 }
                            }
                            h3 { class: "text-sm font-semibold text-foreground",
                                match vault.as_ref() {
                                    Some(v) => format!("Ask {}", v.name),
                                    None => "AI Assistant".to_string(),
                                }
                            }
                            div {
                                class: if compact {
                                    "w-full grid grid-cols-2 gap-1.5 pt-1"
                                } else {
                                    "w-full max-w-md grid grid-cols-2 gap-2 pt-1"
                                },
                                for (kind, label, prompt) in quick_prompts {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        disabled: loading || !provider_ready,
                                        class: "w-full justify-center gap-1.5 text-xs bg-card/40",
                                        onclick: move |_| state.ask_assistant(prompt.to_string()),
                                        match kind {
                                            "summary" | "note" => rsx! { BookOpenIcon { size: 13, class: "text-primary shrink-0" } },
                                            "topics" => rsx! { TagIcon { size: 13, class: "text-primary shrink-0" } },
                                            "links" => rsx! { NetworkIcon { size: 13, class: "text-primary shrink-0" } },
                                            _ => rsx! { SquareCheckIcon { size: 13, class: "text-primary shrink-0" } },
                                        }
                                        span { class: "truncate", "{label}" }
                                    }
                                }
                            }
                        }
                    } else {
                        for msg in messages {
                            AssistantMessageBubble { msg, compact }
                        }
                    }

                    if loading {
                        CardSurface {
                            variant: CardVariant::Muted,
                            size: CardSize::Xs,
                            class: "px-3 py-2 text-xs text-muted-foreground flex items-center gap-2",
                            SparklesIcon { size: 13, class: "text-primary" }
                            span { "Thinking..." }
                        }
                    }

                    if let Some(err) = error {
                        CardSurface {
                            variant: CardVariant::Border,
                            size: CardSize::Xs,
                            class: "border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive whitespace-pre-wrap",
                            "{err}"
                        }
                    }
                    }
                }
            }

            Separator {}

            // Full-width shadcn composer with wider Send Button
            div { class: "shrink-0 {pad_cls}",
                div { class: "w-full flex items-end gap-2",
                    Textarea {
                        size: TextareaSize::Sm,
                        disabled: loading,
                        placeholder: if !provider_ready {
                            "Configure an AI provider in Settings..."
                        } else if vault.is_none() {
                            "Ask anything (open a vault for note context)..."
                        } else {
                            "Ask anything..."
                        },
                        rows: 1,
                        style: if compact {
                            "min-height: 36px; max-height: 110px;"
                        } else {
                            "min-height: 40px; max-height: 160px;"
                        },
                        class: "flex-1 min-w-0 resize-none py-2 leading-relaxed",
                        value: draft.clone(),
                        on_value_change: move |val| state.assistant_draft.set(val),
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key() == Key::Escape && (state.assistant_loading)() {
                                e.prevent_default();
                                state.stop_assistant();
                            } else if e.key() == Key::Enter && !e.modifiers().shift() {
                                e.prevent_default();
                                let q = (state.assistant_draft)();
                                state.ask_assistant(q);
                            }
                        },
                    }
                    if has_messages {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            title: "Clear chat",
                            style: if compact {
                                "height: 36px; width: 36px;"
                            } else {
                                "height: 40px; width: 40px;"
                            },
                            class: "shrink-0 p-0 text-muted-foreground hover:text-destructive",
                            onclick: move |_| state.clear_assistant_chat(),
                            TrashIcon { size: 15 }
                        }
                    }
                    if loading {
                        Button {
                            variant: ButtonVariant::Destructive,
                            size: ButtonSize::Sm,
                            title: "Stop generating",
                            style: if compact {
                                "min-width: 44px; height: 36px;"
                            } else {
                                "min-width: 56px; height: 40px;"
                            },
                            class: "shrink-0 px-3",
                            onclick: move |_| state.stop_assistant(),
                            svg {
                                style: "width: 13px; height: 13px;",
                                view_box: "0 0 16 16",
                                fill: "currentColor",
                                rect { x: "3", y: "3", width: "10", height: "10", rx: "2" }
                            }
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            disabled: draft.trim().is_empty() || !provider_ready,
                            style: if compact {
                                "min-width: 44px; height: 36px;"
                            } else {
                                "min-width: 56px; height: 40px;"
                            },
                            class: "shrink-0 px-3",
                            onclick: move |_| {
                                let q = (state.assistant_draft)();
                                state.ask_assistant(q);
                            },
                            SendIcon { size: 15 }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AssistantMessageBubble(msg: ChatMessage, compact: bool) -> Element {
    let mut state = use_context::<WorkspaceState>();

    if msg.role == ChatRole::User {
        return rsx! {
            div { class: "flex justify-end",
                CardSurface {
                    variant: CardVariant::Primary,
                    size: CardSize::Xs,
                    class: if compact {
                        "max-w-[92%] border-primary/30 bg-primary/10 px-2.5 py-1.5 text-xs text-foreground whitespace-pre-wrap leading-relaxed"
                    } else {
                        "max-w-[80%] border-primary/30 bg-primary/10 px-3.5 py-2.5 text-sm text-foreground whitespace-pre-wrap leading-relaxed"
                    },
                    "{msg.content}"
                }
            }
        };
    }

    let blocks = parse_document_blocks(DocumentKind::Markdown, &msg.content);
    let copy_text = msg.content.clone();
    let save_text = msg.content.clone();

    rsx! {
        CardSurface {
            variant: CardVariant::Border,
            size: CardSize::Xs,
            class: "bg-card/50 px-3 py-2.5 space-y-2 select-text",
            div { class: if compact { "space-y-1.5 text-xs leading-relaxed text-foreground" } else { "space-y-2 text-sm leading-relaxed text-foreground" },
                for block in blocks {
                    match block.kind {
                        BlockKind::Heading { level, text } => {
                            let cls = if level <= 2 {
                                "font-semibold text-foreground pt-1"
                            } else {
                                "font-medium text-foreground pt-0.5"
                            };
                            rsx! { div { class: "{cls}", "{text}" } }
                        }
                        BlockKind::Paragraph { spans } => rsx! {
                            p { class: "whitespace-pre-wrap",
                                AssistantInlineSpans { spans }
                            }
                        },
                        BlockKind::List { ordered, items } => {
                            if ordered {
                                rsx! {
                                    ol { class: "list-decimal pl-5 space-y-0.5",
                                        for item in items {
                                            li {
                                                AssistantInlineSpans { spans: item.spans }
                                            }
                                        }
                                    }
                                }
                            } else {
                                rsx! {
                                    ul { class: "list-disc pl-5 space-y-0.5",
                                        for item in items {
                                            li {
                                                AssistantInlineSpans { spans: item.spans }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                        BlockKind::Blockquote { text } => rsx! {
                            blockquote { class: "border-l-2 border-primary/50 pl-3 text-muted-foreground italic whitespace-pre-wrap",
                                "{text}"
                            }
                        },
                        BlockKind::CodeBlock { code, .. } => rsx! {
                            pre { class: "rounded-md bg-muted/70 border border-border/60 p-2.5 overflow-x-auto text-[11px] font-mono",
                                "{code}"
                            }
                        },
                        BlockKind::HorizontalRule => rsx! {
                            Separator {}
                        },
                        _ => {
                            let raw = block.raw;
                            if raw.trim().is_empty() {
                                rsx! {}
                            } else {
                                rsx! { p { class: "whitespace-pre-wrap", "{raw}" } }
                            }
                        }
                    }
                }
            }

            if !msg.citations.is_empty() {
                Separator {}
                div { class: "flex items-center flex-wrap gap-1",
                    for cite in msg.citations {
                        {
                            let path = cite.rel_path.clone();
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Xs,
                                    class: "h-6 px-2 text-[11px] text-primary max-w-44",
                                    title: "{path.display()}",
                                    onclick: move |_| state.open_note(path.clone()),
                                    span { class: "truncate", "[[{cite.title}]]" }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "flex items-center justify-between gap-2 text-[10px] text-muted-foreground",
                span { class: "truncate",
                    match (&msg.provider_label, &msg.model_label) {
                        (Some(p), Some(m)) => format!("{p} · {m}"),
                        _ => String::new(),
                    }
                }
                div { class: "flex items-center gap-0.5 shrink-0",
                    IconTipButton {
                        tooltip: "Copy response".to_string(),
                        side: OverlaySide::Top,
                        onclick: move |_| {
                            WorkspaceState::copy_to_clipboard(&copy_text);
                            state.notify("Copied assistant response");
                        },
                        CopyIcon { size: 12 }
                    }
                    IconTipButton {
                        tooltip: "Save as note".to_string(),
                        side: OverlaySide::Top,
                        onclick: move |_| state.save_assistant_reply_as_note(save_text.clone()),
                        FilePlusIcon { size: 12 }
                    }
                }
            }
        }
    }
}

#[component]
fn AssistantInlineSpans(spans: Vec<InlineSpan>) -> Element {
    let mut state = use_context::<WorkspaceState>();

    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => rsx! { "{t}" },
                InlineSpan::Bold(t) => rsx! { strong { class: "font-semibold text-foreground", "{t}" } },
                InlineSpan::Italic(t) => rsx! { em { class: "italic", "{t}" } },
                InlineSpan::Strikethrough(t) => rsx! { span { class: "line-through opacity-75", "{t}" } },
                InlineSpan::Highlight(t) => rsx! { mark { class: "rounded px-0.5 bg-primary/20 text-foreground", "{t}" } },
                InlineSpan::Code(t) => rsx! {
                    Badge { variant: BadgeVariant::Secondary, class: "px-1 py-0 text-[11px] font-mono font-normal",
                        "{t}"
                    }
                },
                InlineSpan::Math(expr) => rsx! {
                    span { class: "font-serif italic px-1 rounded bg-muted/40 text-primary/95", "{expr}" }
                },
                InlineSpan::Superscript(t) => rsx! { sup { "{t}" } },
                InlineSpan::Subscript(t) => rsx! { sub { "{t}" } },
                InlineSpan::Kbd(t) => rsx! {
                    kbd { class: "rounded border border-border bg-muted px-1 py-0.5 text-[10px] font-mono", "{t}" }
                },
                InlineSpan::FootnoteRef(id) => rsx! {
                    sup { class: "text-[10px] text-primary font-mono", "[{id}]" }
                },
                InlineSpan::Html(html) => rsx! {
                    span { dangerous_inner_html: "{html}" }
                },
                InlineSpan::WikiLink(target) => {
                    let link_target = target.clone();
                    let label = target.split('|').next_back().unwrap_or(&target).to_string();
                    rsx! {
                        Button {
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Xs,
                            class: "h-auto p-0 text-primary font-medium align-baseline",
                            onclick: move |_| state.open_wikilink(&link_target),
                            "{label}"
                        }
                    }
                }
                InlineSpan::Embed(target) => rsx! { span { class: "text-muted-foreground font-mono text-[11px]", "![[{target}]]" } },
                InlineSpan::Tag(tag) => rsx! {
                    Badge { variant: BadgeVariant::Secondary, class: "px-1 py-0 text-[11px] font-mono text-primary font-normal",
                        "#{tag}"
                    }
                },
                InlineSpan::Link { label, .. } => rsx! { span { class: "text-primary underline", "{label}" } },
            }
        }
    }
}
