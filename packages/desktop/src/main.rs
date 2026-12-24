use dioxus::desktop::{Config, LogicalSize, WindowBuilder, use_window};
use dioxus::prelude::*;

use components::{DesktopTitlebar, StatusBar};
use state::{
    LeftPanel, MAX_LEFT_SIDEBAR_WIDTH, MIN_LEFT_SIDEBAR_WIDTH, SettingsEvent, WorkspaceState,
};
use ui::components::ui::button::{Button, ButtonVariant};
use ui::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};
use ui::components::ui::input::Input;
use ui::components::ui::label::Label;
use ui::icons::MindVaultLogo;
use views::{Home, open_settings_window};

mod components;
mod state;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    Home {},
}

pub(crate) const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    let window = WindowBuilder::new()
        .with_title("MindVault")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 800.0));

    dioxus::LaunchBuilder::desktop()
        .with_cfg(Config::new().with_window(window).with_menu(None))
        .launch(App);
}

#[component]
fn App() -> Element {
    let mut state = WorkspaceState::new();
    let tx = use_hook(|| {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<SettingsEvent>();
        let mut listener_state = state;
        spawn(async move {
            while let Some(event) = rx.recv().await {
                match event {
                    SettingsEvent::DarkMode(dark) => listener_state.set_dark_mode(dark),
                    SettingsEvent::LeftSidebar(open) => listener_state.left_sidebar_open.set(open),
                    SettingsEvent::RightSidebar(open) => listener_state.right_sidebar_open.set(open),
                    SettingsEvent::EditorMode(mode) => listener_state.editor_mode.set(mode),
                    SettingsEvent::RebuildIndex => listener_state.rebuild_database_index(),
                }
            }
        });
        tx
    });
    state.settings_tx.set(Some(tx));
    use_context_provider(|| state);
    let window = use_window();
    let win_for_keys = window.clone();

    let dark = (state.dark_mode)();
    let about_open = (state.about_open)();
    let new_note_open = (state.new_note_dialog_open)();
    let new_folder_open = (state.new_folder_dialog_open)();

    let mut note_title_input = use_signal(String::new);
    let mut folder_name_input = use_signal(String::new);

    rsx! {
        // Global app resources
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        div {
            tabindex: 0,
            class: {
                let theme_cls = if dark { "dark " } else { "" };
                let resize_cls = if (state.resizing_left_sidebar)() || (state.resizing_right_sidebar)() {
                    " select-none cursor-col-resize"
                } else {
                    ""
                };
                format!("{theme_cls}h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground outline-none{resize_cls}")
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
                        state.new_note_dialog_open.set(true);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("o") => {
                        e.prevent_default();
                        state.left_sidebar_open.set(true);
                        state.left_panel.set(LeftPanel::Search);
                    }
                    Key::Character(ref ch) if ch == "," => {
                        e.prevent_default();
                        open_settings_window(&state, &win_for_keys);
                    }
                    _ => {}
                }
            },

            DesktopTitlebar {}

            main { class: "flex-1 flex min-h-0 overflow-hidden",
                Router::<Route> {}
            }

            StatusBar {}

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

            // About MindVault Dialog
            Dialog {
                open: about_open,
                on_open_change: move |open| state.about_open.set(open),
                DialogContent {
                    div { class: "flex flex-col space-y-1.5 text-center sm:text-left",
                        DialogTitle { class: "flex items-center gap-2",
                            MindVaultLogo { size: 20, class: "text-primary" }
                            "MindVault"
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
