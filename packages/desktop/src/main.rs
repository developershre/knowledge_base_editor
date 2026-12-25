use dioxus::desktop::{use_window, Config, DesktopContext, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

use components::{DesktopTitlebar, StatusBar};
use state::{
    open_app_settings_db, EditorMode, LeftPanel, SettingsEvent, WorkspaceState,
    MAX_LEFT_SIDEBAR_WIDTH, MIN_LEFT_SIDEBAR_WIDTH,
};
use ui::components::ui::button::{Button, ButtonVariant};
use ui::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};
use ui::components::ui::input::Input;
use ui::components::ui::label::Label;
use views::{open_settings_window, Home, WelcomeView};

mod components;
mod editor;
mod state;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    Home {},
}

pub(crate) const MAIN_CSS: Asset = asset!("/assets/main.css");
pub(crate) const APP_LOGO: Asset = asset!("/assets/logo.png");

pub(crate) fn load_app_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let img = image::load_from_memory(include_bytes!("../assets/logo.png"))
        .ok()?
        .into_rgba8();
    let (width, height) = img.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(img.into_raw(), width, height).ok()
}

pub(crate) fn windows_gpu_args(hw_accel: bool) -> &'static str {
    if hw_accel {
        "--enable-gpu-rasterization --ignore-gpu-blocklist"
    } else {
        "--disable-gpu --disable-gpu-compositing"
    }
}

fn main() {
    let hw_accel = open_app_settings_db()
        .and_then(|db| db.get_setting("hardware_acceleration").ok().flatten())
        .map(|v| v != "false")
        .unwrap_or(true);

    let window = WindowBuilder::new()
        .with_title("Orynthia")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 800.0));

    let mut cfg = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_disable_context_menu(true)
        .with_windows_browser_args(windows_gpu_args(hw_accel));

    if let Some(icon) = load_app_icon() {
        cfg = cfg.with_icon(icon);
    }

    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

/// Open a vault in its own independent frameless desktop window without closing existing windows.
pub fn open_vault_window(vault_path: std::path::PathBuf, hw_accel: bool, window: &DesktopContext) {
    let title = vault_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|n| format!("{n} - Orynthia"))
        .unwrap_or_else(|| "Orynthia".to_string());

    let wb = WindowBuilder::new()
        .with_title(title)
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 820.0));

    let mut cfg = Config::new()
        .with_window(wb)
        .with_menu(None)
        .with_disable_context_menu(true)
        .with_windows_browser_args(windows_gpu_args(hw_accel));

    if let Some(icon) = load_app_icon() {
        cfg = cfg.with_icon(icon);
    }

    let dom = VirtualDom::new_with_props(
        WorkspaceApp,
        WorkspaceAppProps {
            initial_vault: Some(vault_path),
        },
    );
    window.new_window(dom, cfg);
}

#[component]
fn App() -> Element {
    rsx! {
        WorkspaceApp { initial_vault: None }
    }
}

#[component]
pub fn WorkspaceApp(initial_vault: Option<std::path::PathBuf>) -> Element {
    let mut state = WorkspaceState::new_with_vault(initial_vault);
    // `WorkspaceState::new` re-runs on every render (it builds this component's
    // hooks), so its one-shot work is guarded here rather than inside it.
    let restored = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    if !restored.get() {
        restored.set(true);
        state.restore_session();
    }
    let tx = use_hook(|| {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<SettingsEvent>();
        let mut listener_state = state;
        spawn(async move {
            while let Some(event) = rx.recv().await {
                match event {
                    SettingsEvent::DarkMode(dark) => listener_state.set_dark_mode(dark),
                    SettingsEvent::LeftSidebar(open) => listener_state.left_sidebar_open.set(open),
                    SettingsEvent::RightSidebar(open) => {
                        listener_state.right_sidebar_open.set(open)
                    }
                    SettingsEvent::EditorMode(mode) => listener_state.editor_mode.set(mode),
                    SettingsEvent::EditorFontSize(size) => {
                        listener_state.editor_font_size.set(size);
                        listener_state.save_app_setting("editor_font_size", &size.to_string());
                    }
                    SettingsEvent::EditorLineWidth(w) => {
                        listener_state.editor_line_width.set(w);
                        listener_state.save_app_setting("editor_line_width", &w.to_string());
                    }
                    SettingsEvent::SearchLimit(limit) => {
                        listener_state.search_limit.set(limit);
                        listener_state.save_app_setting("search_limit", &limit.to_string());
                    }
                    SettingsEvent::ShowInlineHint(show) => {
                        listener_state.show_inline_hint.set(show);
                        listener_state.save_app_setting(
                            "show_inline_hint",
                            if show { "true" } else { "false" },
                        );
                    }
                    SettingsEvent::AutoReopenVault(reopen) => {
                        listener_state.auto_reopen_vault.set(reopen);
                        listener_state.save_app_setting(
                            "auto_reopen_vault",
                            if reopen { "true" } else { "false" },
                        );
                    }
                    SettingsEvent::HardwareAcceleration(enabled) => {
                        listener_state.hardware_acceleration.set(enabled);
                        listener_state.save_app_setting(
                            "hardware_acceleration",
                            if enabled { "true" } else { "false" },
                        );
                        listener_state.notify("Restart Orynthia to apply GPU rendering change");
                    }
                    SettingsEvent::RebuildIndex => listener_state.rebuild_database_index(),
                    SettingsEvent::OptimizeDb => listener_state.optimize_databases(),
                }
            }
        });
        tx
    });
    state.settings_tx.set(Some(tx));
    let autosave_gen = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0u64)));
    use_effect(move || {
        let dirty = (state.is_dirty)();
        let _content = (state.active_note_content)();
        if !dirty {
            return;
        }
        let ticket = autosave_gen.get().wrapping_add(1);
        autosave_gen.set(ticket);
        let gen_ref = autosave_gen.clone();
        let mut save_state = state;
        spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
            if gen_ref.get() == ticket
                && (save_state.is_dirty)()
                && (save_state.active_doc_editable)()
                && (save_state.active_note_path)().is_some()
            {
                save_state.save_active_note();
            }
        });
    });
    use_context_provider(|| state);
    let window = use_window();
    let win_for_keys = window.clone();

    let dark = (state.dark_mode)();
    let about_open = (state.about_open)();
    let new_note_open = (state.new_note_dialog_open)();
    let new_folder_open = (state.new_folder_dialog_open)();
    let new_canvas_open = (state.new_canvas_dialog_open)();

    let mut note_title_input = use_signal(String::new);
    let mut folder_name_input = use_signal(String::new);
    let mut canvas_title_input = use_signal(String::new);

    rsx! {
        // Global app resources
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        div {
            tabindex: 0,
            class: {
                let theme_cls = if dark { "dark " } else { "" };
                let gpu_cls = if (state.hardware_acceleration)() {
                    "gpu-accelerated "
                } else {
                    "software-render "
                };
                let resize_cls = if (state.resizing_left_sidebar)() || (state.resizing_right_sidebar)() {
                    " select-none cursor-col-resize"
                } else {
                    ""
                };
                format!("{theme_cls}{gpu_cls}h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground outline-none{resize_cls}")
            },
            onmousemove: move |e: MouseEvent| {
                if (state.resizing_left_sidebar)() {
                    let x = e.client_coordinates().x;
                    let clamped = x.clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH);
                    state.left_sidebar_width.set(clamped);
                } else if (state.resizing_right_sidebar)() {
                    let scale = window.scale_factor();
                    let win_w = window.inner_size().width as f64 / scale;
                    let w = (win_w - e.client_coordinates().x)
                        .clamp(MIN_LEFT_SIDEBAR_WIDTH, MAX_LEFT_SIDEBAR_WIDTH);
                    state.right_sidebar_width.set(w);
                }
            },
            onmouseup: move |_| {
                if (state.resizing_left_sidebar)() {
                    state.resizing_left_sidebar.set(false);
                    state.save_app_setting(
                        "left_sidebar_width",
                        &format!("{:.0}", (state.left_sidebar_width)()),
                    );
                }
                if (state.resizing_right_sidebar)() {
                    state.resizing_right_sidebar.set(false);
                    state.save_app_setting(
                        "right_sidebar_width",
                        &format!("{:.0}", (state.right_sidebar_width)()),
                    );
                }
            },
            onmouseleave: move |_| {
                if (state.resizing_left_sidebar)() {
                    state.resizing_left_sidebar.set(false);
                }
                if (state.resizing_right_sidebar)() {
                    state.resizing_right_sidebar.set(false);
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                let ctrl = e.modifiers().ctrl();
                let shift = e.modifiers().shift();
                if !ctrl {
                    return;
                }
                match e.key() {
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("s") => {
                        e.prevent_default();
                        state.save_active_note();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("n") && shift => {
                        e.prevent_default();
                        state.new_folder_dialog_open.set(true);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("n") => {
                        e.prevent_default();
                        state.create_untitled_note();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("o") => {
                        e.prevent_default();
                        state.left_sidebar_open.set(true);
                        state.left_panel.set(LeftPanel::Search);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("e") => {
                        e.prevent_default();
                        state.commit_block_edit();
                        let next = if (state.editor_mode)() == EditorMode::Source {
                            EditorMode::Hybrid
                        } else {
                            EditorMode::Source
                        };
                        state.editor_mode.set(next);
                    }
                    Key::Character(ref ch) if ch == "," => {
                        e.prevent_default();
                        open_settings_window(&state, &win_for_keys);
                    }
                    _ => {}
                }
            },

            if (state.show_welcome_page)() {
                WelcomeView { is_standalone_manager: false }
            } else {
                DesktopTitlebar {}

                main { class: "flex-1 flex min-h-0 overflow-hidden",
                    Home {}
                }

                StatusBar {}
            }

            // New Note Dialog
            Dialog {
                open: new_note_open,
                on_open_change: move |open: bool| {
                    if !open {
                        note_title_input.set(String::new());
                    }
                    state.new_note_dialog_open.set(open);
                },
                DialogContent {
                    div { class: "flex flex-col space-y-1.5",
                        DialogTitle { "New Note" }
                        DialogDescription {
                            "Enter a title for the new Markdown note."
                        }
                    }
                    div { class: "space-y-2 py-2",
                        Label { "Note Title" }
                        Input {
                            value: note_title_input(),
                            placeholder: "e.g. Rust Ownership",
                            on_value_change: move |val| note_title_input.set(val),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    let title = note_title_input();
                                    if state.create_new_note(title) {
                                        note_title_input.set(String::new());
                                        state.new_note_dialog_open.set(false);
                                    }
                                }
                            },
                        }
                    }
                    div { class: "flex justify-end gap-2 mt-2",
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| {
                                note_title_input.set(String::new());
                                state.new_note_dialog_open.set(false);
                            },
                            "Cancel"
                        }
                        Button {
                            onclick: move |_| {
                                let title = note_title_input();
                                if state.create_new_note(title) {
                                    note_title_input.set(String::new());
                                    state.new_note_dialog_open.set(false);
                                }
                            },
                            "Create Note"
                        }
                    }
                }
            }

            // New Folder Dialog
            Dialog {
                open: new_folder_open,
                on_open_change: move |open: bool| {
                    if !open {
                        folder_name_input.set(String::new());
                    }
                    state.new_folder_dialog_open.set(open);
                },
                DialogContent {
                    div { class: "flex flex-col space-y-1.5",
                        DialogTitle { "New Folder" }
                        DialogDescription {
                            "Enter a name for the new folder in your vault."
                        }
                    }
                    div { class: "space-y-2 py-2",
                        Label { "Folder Name" }
                        Input {
                            value: folder_name_input(),
                            placeholder: "e.g. Notes",
                            on_value_change: move |val| folder_name_input.set(val),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    let name = folder_name_input();
                                    if state.create_new_folder(name) {
                                        folder_name_input.set(String::new());
                                        state.new_folder_dialog_open.set(false);
                                    }
                                }
                            },
                        }
                    }
                    div { class: "flex justify-end gap-2 mt-2",
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| {
                                folder_name_input.set(String::new());
                                state.new_folder_dialog_open.set(false);
                            },
                            "Cancel"
                        }
                        Button {
                            onclick: move |_| {
                                let name = folder_name_input();
                                if state.create_new_folder(name) {
                                    folder_name_input.set(String::new());
                                    state.new_folder_dialog_open.set(false);
                                }
                            },
                            "Create Folder"
                        }
                    }
                }
            }

            // New Canvas Dialog
            Dialog {
                open: new_canvas_open,
                on_open_change: move |open: bool| {
                    if !open {
                        canvas_title_input.set(String::new());
                    }
                    state.new_canvas_dialog_open.set(open);
                },
                DialogContent {
                    div { class: "flex flex-col space-y-1.5",
                        DialogTitle { "New Vector Canvas" }
                        DialogDescription {
                            "Enter a name for the new .canvas diagram."
                        }
                    }
                    div { class: "space-y-2 py-2",
                        Label { "Canvas Name" }
                        Input {
                            value: canvas_title_input(),
                            placeholder: "e.g. Architecture Map",
                            on_value_change: move |val| canvas_title_input.set(val),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    let title = canvas_title_input();
                                    if state.create_new_canvas(title) {
                                        canvas_title_input.set(String::new());
                                        state.new_canvas_dialog_open.set(false);
                                    }
                                }
                            },
                        }
                    }
                    div { class: "flex justify-end gap-2 mt-2",
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| {
                                canvas_title_input.set(String::new());
                                state.new_canvas_dialog_open.set(false);
                            },
                            "Cancel"
                        }
                        Button {
                            onclick: move |_| {
                                let title = canvas_title_input();
                                if state.create_new_canvas(title) {
                                    canvas_title_input.set(String::new());
                                    state.new_canvas_dialog_open.set(false);
                                }
                            },
                            "Create Canvas"
                        }
                    }
                }
            }

            // About Orynthia Dialog
            Dialog {
                open: about_open,
                on_open_change: move |open| state.about_open.set(open),
                DialogContent {
                    div { class: "flex flex-col space-y-1.5 text-center sm:text-left",
                        DialogTitle { class: "flex items-center gap-2",
                            img { src: APP_LOGO, alt: "Orynthia", class: "h-5 w-5 rounded" }
                            "Orynthia"
                        }
                        DialogDescription {
                            "Local-first Markdown knowledge management built with Rust, Dioxus 0.7, Tailwind CSS, and shadcn components."
                        }
                    }
                    div { class: "flex flex-col-reverse sm:flex-row sm:justify-end sm:space-x-2 mt-4",
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| state.about_open.set(false),
                            "Close"
                        }
                    }
                }
            }
        }
    }
}
