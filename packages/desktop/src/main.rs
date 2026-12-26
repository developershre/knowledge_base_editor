use dioxus::desktop::{use_window, Config, DesktopContext, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

use components::DesktopTitlebar;
use state::{
    open_app_settings_db, EditorMode, LeftPanel, SettingsEvent, WorkspaceState,
    MAX_LEFT_SIDEBAR_WIDTH, MIN_LEFT_SIDEBAR_WIDTH,
};
use ui::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ui::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogOverlay, DialogTitle, DismissBehavior,
};
use ui::components::ui::input::{Input, InputSize};
use ui::components::ui::label::Label;
use ui::icons::CloseIcon;
use views::{open_settings_window, Home, WelcomeView};

mod components;
mod editor;
mod i18n;
mod state;
mod views;

pub(crate) const MAIN_CSS: Asset = asset!("/assets/main.css");
pub(crate) const APP_LOGO: Asset = asset!("/assets/logo.png");
pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn load_app_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let img = image::load_from_memory(include_bytes!("../assets/logo.png"))
        .ok()?
        .into_rgba8();
    let (width, height) = img.dimensions();
    dioxus::desktop::tao::window::Icon::from_rgba(img.into_raw(), width, height).ok()
}

/// Compute a monitor-clamped logical size and centered physical outer position for a window.
/// Leaves breathing room for OS taskbars/docks/panels so windows never spill off-screen on
/// smaller displays or high-DPI scaling factors.
fn compute_centered_window_bounds(
    monitor: &dioxus::desktop::tao::monitor::MonitorHandle,
    logical_w: f64,
    logical_h: f64,
    actual_outer_px: Option<dioxus::desktop::tao::dpi::PhysicalSize<u32>>,
) -> (
    LogicalSize<f64>,
    dioxus::desktop::tao::dpi::PhysicalPosition<i32>,
) {
    let raw_scale = monitor.scale_factor();
    let scale = if raw_scale.is_finite() && raw_scale > 0.0 {
        raw_scale
    } else {
        1.0
    };
    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    let mon_logical_w = mon_size.width as f64 / scale;
    let mon_logical_h = mon_size.height as f64 / scale;

    // Reserve space for OS taskbar / dock / top panel when the display is large enough.
    let max_w = if mon_logical_w > 600.0 {
        mon_logical_w - 48.0
    } else {
        mon_logical_w
    };
    let max_h = if mon_logical_h > 480.0 {
        mon_logical_h - 72.0
    } else {
        mon_logical_h
    };

    let fit_w = logical_w.min(max_w).max(320.0_f64.min(mon_logical_w));
    let fit_h = logical_h.min(max_h).max(240.0_f64.min(mon_logical_h));
    let fit_size = LogicalSize::new(fit_w, fit_h);

    let (win_w, win_h) = match actual_outer_px {
        Some(outer) if outer.width > 0 && outer.height > 0 => (
            (outer.width as i32).min(mon_size.width as i32),
            (outer.height as i32).min(mon_size.height as i32),
        ),
        _ => (
            ((fit_w * scale).round() as i32).min(mon_size.width as i32),
            ((fit_h * scale).round() as i32).min(mon_size.height as i32),
        ),
    };

    let max_x = mon_pos.x + (mon_size.width as i32 - win_w).max(0);
    let max_y = mon_pos.y + (mon_size.height as i32 - win_h).max(0);
    let x = (mon_pos.x + (mon_size.width as i32 - win_w) / 2).clamp(mon_pos.x, max_x);
    let y = (mon_pos.y + (mon_size.height as i32 - win_h) / 2).clamp(mon_pos.y, max_y);

    (
        fit_size,
        dioxus::desktop::tao::dpi::PhysicalPosition::new(x, y),
    )
}

fn target_monitor_for_window(
    window: &DesktopContext,
) -> Option<dioxus::desktop::tao::monitor::MonitorHandle> {
    window
        .current_monitor()
        .or_else(|| window.primary_monitor())
        .or_else(|| window.available_monitors().next())
}

/// Apply monitor-clamped size and centered initial position onto a `WindowBuilder`,
/// targeting the same monitor as `parent` so secondary windows open centered from frame 1.
pub(crate) fn with_centered_window_bounds(
    wb: WindowBuilder,
    parent: &DesktopContext,
    logical_w: f64,
    logical_h: f64,
) -> WindowBuilder {
    if let Some(monitor) = target_monitor_for_window(parent) {
        let (size, pos) = compute_centered_window_bounds(&monitor, logical_w, logical_h, None);
        wb.with_inner_size(size).with_position(pos)
    } else {
        wb.with_inner_size(LogicalSize::new(logical_w, logical_h))
    }
}

fn apply_center_window(
    window: &DesktopContext,
    logical_w: f64,
    logical_h: f64,
    use_actual_outer: bool,
) {
    if window.is_maximized() || window.fullscreen().is_some() {
        return;
    }
    if let Some(monitor) = target_monitor_for_window(window) {
        let actual_outer = if use_actual_outer {
            let outer = window.outer_size();
            (outer.width > 0 && outer.height > 0).then_some(outer)
        } else {
            None
        };
        let (size, pos) =
            compute_centered_window_bounds(&monitor, logical_w, logical_h, actual_outer);
        if !use_actual_outer {
            window.set_inner_size(size);
        }
        window.set_outer_position(pos);
    } else if !use_actual_outer {
        window.set_inner_size(LogicalSize::new(logical_w, logical_h));
    }
}

/// Center immediately and re-apply once after the OS/window manager maps and resizes the window.
pub(crate) fn schedule_center_window(window: DesktopContext, logical_w: f64, logical_h: f64) {
    apply_center_window(&window, logical_w, logical_h, false);
    spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(60)).await;
        apply_center_window(&window, logical_w, logical_h, true);
    });
}

pub(crate) fn windows_gpu_args(hw_accel: bool) -> &'static str {
    if hw_accel {
        "--enable-gpu-rasterization --ignore-gpu-blocklist --in-process-gpu --num-raster-threads=1 --enable-low-end-device-mode --renderer-process-limit=1 --disable-site-isolation-trials --js-flags=\"--max-old-space-size=24 --optimize-for-size\" --disk-cache-size=2097152 --media-cache-size=524288 --disable-background-networking --disable-sync --no-pings --disable-default-apps --disable-extensions --disable-features=Translate,BackForwardCache,MediaRouter,OptimizationHints,CalculateNativeWinOcclusion,AutofillServerCommunication,CertificateTransparencyComponentUpdater,SitePerProcess,IsolateOrigins"
    } else {
        "--disable-gpu --disable-gpu-compositing --in-process-gpu --num-raster-threads=1 --enable-low-end-device-mode --renderer-process-limit=1 --disable-site-isolation-trials --js-flags=\"--max-old-space-size=24 --optimize-for-size\" --disk-cache-size=2097152 --media-cache-size=524288 --disable-background-networking --disable-sync --no-pings --disable-default-apps --disable-extensions --disable-features=Translate,BackForwardCache,MediaRouter,OptimizationHints,CalculateNativeWinOcclusion,AutofillServerCommunication,CertificateTransparencyComponentUpdater,SitePerProcess,IsolateOrigins"
    }
}

/// Ask the OS to trim unused working-set pages from the desktop process after heavy operations.
pub(crate) fn trim_process_memory() {
    #[cfg(target_os = "windows")]
    {
        extern "system" {
            fn GetCurrentProcess() -> *mut core::ffi::c_void;
            fn SetProcessWorkingSetSize(
                h_process: *mut core::ffi::c_void,
                dw_minimum_working_set_size: usize,
                dw_maximum_working_set_size: usize,
            ) -> i32;
        }
        unsafe {
            let proc = GetCurrentProcess();
            SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX);
        }
    }
}

/// Returns true for standard DevTools shortcuts (`F12`, `Ctrl+Shift+I`, or `Cmd+Option+I`) in debug builds.
pub(crate) fn is_devtools_shortcut(e: &KeyboardEvent) -> bool {
    #[cfg(debug_assertions)]
    {
        let mods = e.modifiers();
        if e.key() == Key::F12 {
            return true;
        }
        if matches!(e.key(), Key::Character(ref ch) if ch.eq_ignore_ascii_case("i"))
            && ((mods.ctrl() && mods.shift()) || (mods.meta() && mods.alt()))
        {
            return true;
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = e;
    }
    false
}

/// Toggle the WebView inspector / DevTools window in debug builds.
pub(crate) fn toggle_devtools(window: &DesktopContext) {
    #[cfg(debug_assertions)]
    {
        if window.webview.is_devtools_open() {
            window.webview.close_devtools();
        } else {
            window.webview.open_devtools();
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = window;
    }
}

/// Global Dioxus Desktop `Config` builder shared by all windows (main, vault, settings, vault manager).
/// Pins WebView2 to a single stable `%LOCALAPPDATA%\Orynthia\WebView2` directory so runs never
/// accumulate random `desktop-*` / `orynthia-*` folders.
pub(crate) fn desktop_window_config(window: WindowBuilder, hw_accel: bool) -> Config {
    let mut cfg = Config::new()
        .with_window(window)
        .with_menu(None)
        // dioxus-desktop only calls `webview.with_devtools(true)` (needed by WebKitGTK on Linux)
        // when `disable_context_menu` is false, so in debug builds we keep it false and suppress
        // the native context menu via custom head script instead.
        .with_disable_context_menu(!cfg!(debug_assertions))
        .with_data_directory(state::webview_data_dir())
        .with_windows_browser_args(windows_gpu_args(hw_accel));

    #[cfg(debug_assertions)]
    {
        cfg = cfg.with_custom_head(
            "<script>document.addEventListener('contextmenu',function(e){e.preventDefault();},false);</script>"
                .to_string(),
        );
    }

    if let Some(icon) = load_app_icon() {
        cfg = cfg.with_icon(icon);
    }

    cfg
}

fn main() {
    let hw_accel = open_app_settings_db()
        .and_then(|db| db.get_setting("hardware_acceleration").ok().flatten())
        .map(|v| v != "false")
        .unwrap_or(true);

    let window = WindowBuilder::new()
        .with_title("Orynthia")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1280.0, 820.0));

    let cfg = desktop_window_config(window, hw_accel);

    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

/// Open a vault in its own independent frameless desktop window without closing existing windows.
pub fn open_vault_window(vault_path: std::path::PathBuf, hw_accel: bool, window: &DesktopContext) {
    let title = vault_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|n| format!("{n} - Orynthia"))
        .unwrap_or_else(|| "Orynthia".to_string());

    let wb = with_centered_window_bounds(
        WindowBuilder::new()
            .with_title(title)
            .with_decorations(false),
        window,
        1280.0,
        820.0,
    );

    let cfg = desktop_window_config(wb, hw_accel);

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
                    SettingsEvent::DarkMode(dark) => {
                        listener_state.set_dark_mode(dark);
                        listener_state.save_vault_configs();
                    }
                    SettingsEvent::Language(lang) => listener_state.set_language(lang),
                    SettingsEvent::LeftSidebar(open) => {
                        listener_state.left_sidebar_open.set(open);
                        listener_state.save_vault_workspace();
                    }
                    SettingsEvent::RightSidebar(open) => {
                        listener_state.right_sidebar_open.set(open);
                        listener_state.save_vault_workspace();
                    }
                    SettingsEvent::EditorMode(mode) => {
                        listener_state.editor_mode.set(mode);
                        listener_state.save_vault_configs();
                    }
                    SettingsEvent::EditorFontSize(size) => {
                        listener_state.editor_font_size.set(size);
                        listener_state.save_app_setting("editor_font_size", &size.to_string());
                        listener_state.save_vault_configs();
                    }
                    SettingsEvent::EditorLineWidth(w) => {
                        listener_state.editor_line_width.set(w);
                        listener_state.save_app_setting("editor_line_width", &w.to_string());
                        listener_state.save_vault_configs();
                    }
                    SettingsEvent::SearchLimit(limit) => {
                        listener_state.search_limit.set(limit);
                        listener_state.save_app_setting("search_limit", &limit.to_string());
                        listener_state.save_vault_configs();
                    }
                    SettingsEvent::ShowInlineHint(show) => {
                        listener_state.show_inline_hint.set(show);
                        listener_state.save_app_setting(
                            "show_inline_hint",
                            if show { "true" } else { "false" },
                        );
                        listener_state.save_vault_configs();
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
                    SettingsEvent::NewNoteFolder(v) => listener_state.new_note_folder.set(v),
                    SettingsEvent::AttachmentFolder(v) => listener_state.attachment_folder.set(v),
                    SettingsEvent::ConfirmDelete(v) => listener_state.confirm_delete.set(v),
                    SettingsEvent::DailyNotesFolder(v) => listener_state.daily_notes_folder.set(v),
                    SettingsEvent::DailyNotesFormat(v) => listener_state.daily_notes_format.set(v),
                    SettingsEvent::TemplatesFolder(v) => listener_state.templates_folder.set(v),
                    SettingsEvent::PluginBacklinks(v) => listener_state.plugin_backlinks.set(v),
                    SettingsEvent::PluginCanvas(v) => listener_state.plugin_canvas.set(v),
                    SettingsEvent::PluginCommandPalette(v) => listener_state.plugin_command_palette.set(v),
                    SettingsEvent::PluginDailyNotes(v) => listener_state.plugin_daily_notes.set(v),
                    SettingsEvent::PluginFileRecovery(v) => listener_state.plugin_file_recovery.set(v),
                    SettingsEvent::PluginQuickSwitcher(v) => listener_state.plugin_quick_switcher.set(v),
                    SettingsEvent::PluginTemplates(v) => listener_state.plugin_templates.set(v),
                    SettingsEvent::AiProvidersUpdated(list) => listener_state.set_ai_providers(list),
                    SettingsEvent::AiActiveProvider(id) => listener_state.set_active_ai_provider(id),
                    SettingsEvent::AiMaxChunks(n) => listener_state.set_ai_max_chunks(n),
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
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            if gen_ref.get() == ticket
                && (save_state.is_dirty)()
                && (save_state.active_doc_editable)()
                && (save_state.active_note_path)().is_some()
            {
                save_state.autosave_active_note();
            }
        });
    });
    use_context_provider(|| state);
    let window = use_window();
    let win_for_keys = window.clone();
    let win_center = window.clone();
    let did_center = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    if !did_center.get() {
        did_center.set(true);
        if !(state.show_welcome_page)() {
            schedule_center_window(win_center, 1280.0, 820.0);
        }
    }

    let dark = (state.dark_mode)();
    let about_open = (state.about_open)();
    let new_note_open = (state.new_note_dialog_open)();
    let new_canvas_open = (state.new_canvas_dialog_open)();
    let command_palette_open = (state.command_palette_open)();

    let mut note_title_input = use_signal(String::new);
    let mut canvas_title_input = use_signal(String::new);
    let mut cmd_query = use_signal(String::new);
    let mut cmd_selected = use_signal(|| 0usize);
    let mut goto_line_input = use_signal(String::new);
    let mut cm_assets_needed = use_signal(|| false);
    if (state.editor_mode)() == state::EditorMode::Source && (state.active_note_path)().is_some() {
        if !cm_assets_needed() {
            cm_assets_needed.set(true);
        }
    }

    rsx! {
        // Global app resources
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        if cm_assets_needed() {
            document::Link { rel: "stylesheet", href: asset!("/assets/editor/editor.css") }
            document::Link { rel: "stylesheet", href: asset!("/assets/editor/themes/dark.css") }
            document::Link { rel: "stylesheet", href: asset!("/assets/editor/themes/light.css") }
            document::Script { src: asset!("/assets/editor/vendor/codemirror.bundle.js") }
            document::Script { src: asset!("/assets/editor/editor.js") }
        }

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
                format!("{theme_cls}{gpu_cls}h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground outline-none focus:outline-none focus-visible:outline-none{resize_cls}")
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
                    state.save_vault_workspace();
                }
                if (state.resizing_right_sidebar)() {
                    state.resizing_right_sidebar.set(false);
                    state.save_app_setting(
                        "right_sidebar_width",
                        &format!("{:.0}", (state.right_sidebar_width)()),
                    );
                    state.save_vault_workspace();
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
                if is_devtools_shortcut(&e) {
                    e.prevent_default();
                    toggle_devtools(&win_for_keys);
                    return;
                }

                let ctrl = e.modifiers().ctrl();
                let shift = e.modifiers().shift();
                let alt = e.modifiers().alt();

                if e.key() == Key::Escape {
                    if (state.command_palette_open)() {
                        e.prevent_default();
                        state.command_palette_open.set(false);
                        return;
                    }
                    if (state.find_in_note_open)() {
                        e.prevent_default();
                        state.find_in_note_open.set(false);
                        return;
                    }
                    if (state.about_open)() {
                        e.prevent_default();
                        state.about_open.set(false);
                        return;
                    }
                    if (state.go_to_line_open)() {
                        e.prevent_default();
                        state.go_to_line_open.set(false);
                        return;
                    }
                }

                if alt && !ctrl {
                    match e.key() {
                        Key::Character(ref ch) if ch.eq_ignore_ascii_case("z") => {
                            e.prevent_default();
                            let next = !(state.word_wrap)();
                            state.word_wrap.set(next);
                            state.notify(if next { "Word Wrap: On" } else { "Word Wrap: Off" });
                            return;
                        }
                        Key::Character(ref ch) if ch.eq_ignore_ascii_case("g") => {
                            if (state.active_note_path)().is_some() {
                                e.prevent_default();
                                goto_line_input.set(String::new());
                                state.go_to_line_open.set(true);
                                return;
                            }
                        }
                        _ => {}
                    }
                }

                if !ctrl && !alt && shift {
                    let dir_gran = match e.key() {
                        Key::ArrowUp => Some(("backward", "line")),
                        Key::ArrowDown => Some(("forward", "line")),
                        Key::ArrowLeft => Some(("backward", "character")),
                        Key::ArrowRight => Some(("forward", "character")),
                        _ => None,
                    };
                    if let Some((dir, gran)) = dir_gran {
                        if (state.active_page)() == state::ActivePage::Workspace
                            && (state.active_note_path)().is_some()
                        {
                            e.prevent_default();
                            let _ = dioxus::document::eval(&format!(
                                r#"
                                const el = document.activeElement;
                                if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable || el.closest?.('.cm-content'))) {{
                                    return;
                                }}
                                const sel = window.getSelection && window.getSelection();
                                const noteEl = document.querySelector('[data-print-note="true"]');
                                if (sel && noteEl) {{
                                    if (sel.rangeCount === 0) {{
                                        const firstLine = noteEl.querySelector('[data-line-idx]');
                                        if (firstLine) {{
                                            const r = document.createRange();
                                            r.selectNodeContents(firstLine);
                                            r.collapse(true);
                                            sel.removeAllRanges();
                                            sel.addRange(r);
                                        }}
                                    }}
                                    if (typeof sel.modify === 'function') {{
                                        sel.modify('extend', '{dir}', '{gran}');
                                    }}
                                }}
                                "#
                            ));
                            return;
                        }
                    }
                }

                if !ctrl && !alt && matches!(e.key(), Key::Backspace | Key::Delete) {
                    if (state.active_page)() == state::ActivePage::Workspace
                        && (state.active_note_path)().is_some()
                        && (state.active_doc_editable)()
                    {
                        let mut st = state;
                        spawn(async move {
                            st.delete_selected_note_lines().await;
                        });
                    }
                }

                if alt && !ctrl {
                    match e.key() {
                        Key::ArrowLeft => {
                            e.prevent_default();
                            state.go_back();
                            return;
                        }
                        Key::ArrowRight => {
                            e.prevent_default();
                            state.go_forward();
                            return;
                        }
                        _ => {}
                    }
                }

                if !ctrl {
                    return;
                }
                match e.key() {
                    Key::Character(ref ch) if ch == "=" || ch == "+" => {
                        e.prevent_default();
                        state.adjust_font_size(1);
                    }
                    Key::Character(ref ch) if ch == "-" || ch == "_" => {
                        e.prevent_default();
                        state.adjust_font_size(-1);
                    }
                    Key::Character(ref ch) if ch == "0" => {
                        e.prevent_default();
                        state.reset_font_size();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("s") => {
                        e.prevent_default();
                        state.save_active_note();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("d") && shift => {
                        e.prevent_default();
                        state.open_db_builder_tab();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("n") && shift => {
                        e.prevent_default();
                        state.create_untitled_folder();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("n") => {
                        e.prevent_default();
                        state.create_untitled_note();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("t") => {
                        e.prevent_default();
                        state.new_tab();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("o") => {
                        e.prevent_default();
                        if (state.plugin_quick_switcher)() {
                            state.left_sidebar_open.set(true);
                            state.left_panel.set(LeftPanel::Search);
                        } else {
                            state.notify("Quick switcher is disabled in Settings");
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("f") && shift => {
                        e.prevent_default();
                        state.left_sidebar_open.set(true);
                        state.left_panel.set(LeftPanel::Search);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("f") => {
                        e.prevent_default();
                        state.open_find_in_note(false);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("h") => {
                        e.prevent_default();
                        state.open_find_in_note(true);
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("a") && !shift => {
                        if (state.active_page)() == state::ActivePage::Workspace
                            && (state.active_note_path)().is_some()
                        {
                            let mut st = state;
                            spawn(async move {
                                let mut eval = dioxus::document::eval(
                                    r#"
                                    const el = document.activeElement;
                                    const inNative = el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable || el.closest?.('.cm-content'));
                                    dioxus.send(Boolean(inNative));
                                    "#,
                                );
                                let in_native = eval.recv::<bool>().await.unwrap_or(false);
                                if !in_native {
                                    st.perform_edit_action("select_all");
                                }
                            });
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("z") && shift => {
                        if (state.active_note_path)().is_some() {
                            let mut st = state;
                            spawn(async move {
                                let mut eval = dioxus::document::eval(
                                    r#"
                                    const el = document.activeElement;
                                    const inNative = el && (el.tagName === 'TEXTAREA' || el.isContentEditable || el.closest?.('.cm-content'));
                                    dioxus.send(Boolean(inNative));
                                    "#,
                                );
                                if !eval.recv::<bool>().await.unwrap_or(false) {
                                    st.redo_note();
                                }
                            });
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("z") => {
                        if (state.active_note_path)().is_some() {
                            let mut st = state;
                            spawn(async move {
                                let mut eval = dioxus::document::eval(
                                    r#"
                                    const el = document.activeElement;
                                    const inNative = el && (el.tagName === 'TEXTAREA' || el.isContentEditable || el.closest?.('.cm-content'));
                                    dioxus.send(Boolean(inNative));
                                    "#,
                                );
                                if !eval.recv::<bool>().await.unwrap_or(false) {
                                    st.undo_note();
                                }
                            });
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("y") => {
                        if (state.active_note_path)().is_some() {
                            let mut st = state;
                            spawn(async move {
                                let mut eval = dioxus::document::eval(
                                    r#"
                                    const el = document.activeElement;
                                    const inNative = el && (el.tagName === 'TEXTAREA' || el.isContentEditable || el.closest?.('.cm-content'));
                                    dioxus.send(Boolean(inNative));
                                    "#,
                                );
                                if !eval.recv::<bool>().await.unwrap_or(false) {
                                    st.redo_note();
                                }
                            });
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("p") => {
                        e.prevent_default();
                        if (state.plugin_command_palette)() {
                            cmd_query.set(String::new());
                            cmd_selected.set(0);
                            state.command_palette_open.set(!(state.command_palette_open)());
                        } else {
                            state.notify("Command palette is disabled in Settings");
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("w") => {
                        e.prevent_default();
                        state.close_active_tab();
                    }
                    Key::Tab if shift => {
                        e.prevent_default();
                        state.prev_tab();
                    }
                    Key::Tab => {
                        e.prevent_default();
                        state.next_tab();
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("a") && shift => {
                        e.prevent_default();
                        if (state.active_page)() == state::ActivePage::Assistant {
                            state.active_page.set(state::ActivePage::Workspace);
                        } else {
                            state.open_assistant_tab();
                        }
                    }
                    Key::Character(ref ch) if ch.eq_ignore_ascii_case("g") => {
                        e.prevent_default();
                        if (state.active_page)() == state::ActivePage::Graph {
                            state.active_page.set(state::ActivePage::Workspace);
                        } else if (state.active_page)() == state::ActivePage::Workspace
                            && (state.active_note_path)().is_some()
                        {
                            let next = !(state.graph_split_open)();
                            state.graph_split_open.set(next);
                        } else {
                            state.active_page.set(state::ActivePage::Graph);
                        }
                    }
                    Key::Character(ref ch) if (ch == "\\" || ch == "|") && shift => {
                        e.prevent_default();
                        state.right_sidebar_open.set(!(state.right_sidebar_open)());
                    }
                    Key::Character(ref ch) if ch == "\\" => {
                        e.prevent_default();
                        state.left_sidebar_open.set(!(state.left_sidebar_open)());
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
                    Key::Character(ref ch)
                        if ch.len() == 1 && ch.as_bytes()[0].is_ascii_digit() =>
                    {
                        let digit = (ch.as_bytes()[0] - b'0') as usize;
                        if (1..=9).contains(&digit) {
                            e.prevent_default();
                            state.select_tab(digit - 1);
                        }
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
            }

            // Command Palette (Ctrl + P)
            {
                let q = cmd_query().trim().to_ascii_lowercase();
                let mut commands: Vec<(&'static str, &'static str, &'static str)> = vec![
                    ("new_note", "New note", "Ctrl + N"),
                    ("new_folder", "New folder", "Ctrl + Shift + N"),
                    ("new_tab", "New tab", "Ctrl + T"),
                    ("close_tab", "Close current tab", "Ctrl + W"),
                    ("next_tab", "Next tab", "Ctrl + Tab"),
                    ("prev_tab", "Previous tab", "Ctrl + Shift + Tab"),
                    ("save", "Save active note", "Ctrl + S"),
                    ("go_back", "Navigate back", "Alt + Left"),
                    ("go_forward", "Navigate forward", "Alt + Right"),
                    ("toggle_mode", "Toggle Reading / Source mode", "Ctrl + E"),
                    ("find_note", "Find in current note", "Ctrl + F"),
                    ("search_vault", "Search vault", "Ctrl + Shift + F"),
                    ("graph", "Toggle Knowledge Graph", "Ctrl + G"),
                    ("db_builder", "Open Database Builder (SQL / Postgres / MongoDB)", ""),
                    ("assistant", "Open AI Assistant", "Ctrl + Shift + A"),
                    ("assistant_sidebar", "Toggle AI Assistant Sidebar", ""),
                    ("toggle_left", "Toggle Left Sidebar", "Ctrl + \\"),
                    ("toggle_right", "Toggle Right Sidebar", "Ctrl + Shift + \\"),
                    ("toggle_theme", "Toggle Dark / Light theme", ""),
                    ("rebuild_index", "Refresh & rebuild vault index", ""),
                    ("optimize_db", "Optimize & compact storage", ""),
                    ("manage_vaults", "Manage vaults...", ""),
                    ("settings", "Open Settings", "Ctrl + ,"),
                ];
                if (state.plugin_daily_notes)() {
                    commands.insert(1, ("daily_note", "Open today's daily note", ""));
                }
                if (state.plugin_canvas)() {
                    commands.insert(2, ("new_canvas", "New canvas", ""));
                }
                #[cfg(debug_assertions)]
                {
                    commands.push(("devtools", "Toggle Inspect / DevTools", "F12 / Ctrl+Shift+I"));
                }
                let filtered: Vec<_> = commands
                    .into_iter()
                    .filter(|(_, label, shortcut)| {
                        q.is_empty()
                            || label.to_ascii_lowercase().contains(&q)
                            || shortcut.to_ascii_lowercase().contains(&q)
                    })
                    .collect();
                let filtered_len = filtered.len();
                let active_cmd_idx = if filtered_len == 0 {
                    0
                } else {
                    cmd_selected().min(filtered_len - 1)
                };
                let filtered_for_enter = filtered.clone();
                let win_enter = window.clone();
                let win_list = window.clone();

                rsx! {
            if (state.go_to_line_open)() {
                div {
                    class: "fixed inset-0 z-50 bg-black/45 flex items-start justify-center pt-24 p-4",
                    onclick: move |_| state.go_to_line_open.set(false),
                    div {
                        class: "w-full max-w-xs rounded-lg border border-border bg-popover p-3 shadow-2xl space-y-2 text-xs",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "font-medium text-foreground", "Go to Line (Alt+G)" }
                        input {
                            r#type: "text",
                            placeholder: "Enter line number...",
                            autofocus: true,
                            class: "w-full h-8 rounded border border-border bg-background px-2.5 text-xs text-foreground focus:outline-none focus:border-primary",
                            value: "{goto_line_input}",
                            onmounted: move |evt: MountedEvent| {
                                spawn(async move {
                                    let _ = evt.set_focus(true).await;
                                });
                            },
                            oninput: move |e| goto_line_input.set(e.value()),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Escape {
                                    state.go_to_line_open.set(false);
                                } else if e.key() == Key::Enter {
                                    if let Ok(line_num) = goto_line_input().trim().parse::<usize>() {
                                        let target = line_num.saturating_sub(1);
                                        state.pending_goto_line.set(Some(target));
                                        state.go_to_line_open.set(false);
                                    }
                                }
                            },
                        }
                    }
                }
            }

                    Dialog {
                        open: command_palette_open,
                        on_open_change: move |open: bool| {
                            state.command_palette_open.set(open);
                            if !open {
                                cmd_query.set(String::new());
                                cmd_selected.set(0);
                            }
                        },
                        DialogOverlay {
                            dismiss: DismissBehavior {
                                escape_key: true,
                                outside_pointer: true,
                                focus_outside: false,
                            },
                        }
                        DialogContent { class: "max-w-md p-0 overflow-hidden",
                            div { class: "flex items-center gap-2 p-3 border-b border-border",
                                Input {
                                    size: InputSize::Sm,
                                    placeholder: "Type a command...",
                                    onmounted: move |evt: MountedEvent| {
                                        spawn(async move {
                                            let _ = evt.set_focus(true).await;
                                        });
                                    },
                                    class: "flex-1 min-w-0 h-8 bg-muted/30",
                                    value: cmd_query(),
                                    on_value_change: move |val| {
                                        cmd_query.set(val);
                                        cmd_selected.set(0);
                                        let _ = document::eval(
                                            "requestAnimationFrame(() => { const el = document.getElementById('cmd-palette-item-0'); if (el) el.scrollIntoView({ block: 'nearest' }); });",
                                        );
                                    },
                                    onkeydown: move |e: KeyboardEvent| {
                                        match e.key() {
                                            Key::ArrowDown => {
                                                e.prevent_default();
                                                if filtered_len > 0 {
                                                    let next = (active_cmd_idx + 1) % filtered_len;
                                                    cmd_selected.set(next);
                                                    let _ = document::eval(&format!(
                                                        "requestAnimationFrame(() => {{ const el = document.getElementById('cmd-palette-item-{next}'); if (el) el.scrollIntoView({{ block: 'nearest' }}); }});"
                                                    ));
                                                }
                                            }
                                            Key::ArrowUp => {
                                                e.prevent_default();
                                                if filtered_len > 0 {
                                                    let next = (active_cmd_idx + filtered_len - 1) % filtered_len;
                                                    cmd_selected.set(next);
                                                    let _ = document::eval(&format!(
                                                        "requestAnimationFrame(() => {{ const el = document.getElementById('cmd-palette-item-{next}'); if (el) el.scrollIntoView({{ block: 'nearest' }}); }});"
                                                    ));
                                                }
                                            }
                                            Key::Enter => {
                                                e.prevent_default();
                                                if let Some(&(id, _, _)) = filtered_for_enter.get(active_cmd_idx) {
                                                    state.command_palette_open.set(false);
                                                    cmd_query.set(String::new());
                                                    cmd_selected.set(0);
                                                    execute_palette_command(id, state, &win_enter);
                                                }
                                            }
                                            Key::Escape => {
                                                e.prevent_default();
                                                state.command_palette_open.set(false);
                                                cmd_query.set(String::new());
                                                cmd_selected.set(0);
                                            }
                                            _ => {}
                                        }
                                    },
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    title: "Close (Esc)",
                                    "aria-label": "Close command palette",
                                    class: "h-8 w-8 shrink-0 text-muted-foreground hover:text-foreground",
                                    onclick: move |_| {
                                        state.command_palette_open.set(false);
                                        cmd_query.set(String::new());
                                        cmd_selected.set(0);
                                    },
                                    CloseIcon { size: 15 }
                                }
                            }
                            div { class: "max-h-72 overflow-y-auto p-1.5 space-y-0.5 text-xs",
                                if filtered.is_empty() {
                                    div { class: "px-3 py-6 text-center text-muted-foreground",
                                        "No matching commands."
                                    }
                                } else {
                                    for (idx, (id, label, shortcut)) in filtered.into_iter().enumerate() {
                                        {
                                            let win_c = win_list.clone();
                                            let is_sel = idx == active_cmd_idx;
                                            rsx! {
                                                button {
                                                    id: "cmd-palette-item-{idx}",
                                                    style: "scroll-margin: 6px;",
                                                    r#type: "button",
                                                    class: if is_sel {
                                                        "w-full flex items-center justify-between rounded-md px-3 py-2 text-left bg-accent text-accent-foreground cursor-pointer"
                                                    } else {
                                                        "w-full flex items-center justify-between rounded-md px-3 py-2 text-left hover:bg-accent/60 text-foreground cursor-pointer"
                                                    },
                                                    onmouseenter: move |_| cmd_selected.set(idx),
                                                    onclick: move |_| {
                                                        state.command_palette_open.set(false);
                                                        cmd_query.set(String::new());
                                                        cmd_selected.set(0);
                                                        execute_palette_command(id, state, &win_c);
                                                    },
                                                    span { "{label}" }
                                                    if !shortcut.is_empty() {
                                                        span { class: "text-[10px] text-muted-foreground font-mono", "{shortcut}" }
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

            // New Note Dialog
            Dialog {
                open: new_note_open,
                on_open_change: move |open: bool| {
                    if !open {
                        note_title_input.set(String::new());
                    }
                    state.new_note_dialog_open.set(open);
                },
                DialogOverlay {
                    dismiss: DismissBehavior {
                        escape_key: true,
                        outside_pointer: true,
                        focus_outside: false,
                    },
                }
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

            // Confirm Delete Dialog (when confirm_delete is enabled in Settings)
            Dialog {
                open: (state.pending_delete)().is_some(),
                on_open_change: move |open: bool| {
                    if !open {
                        state.pending_delete.set(None);
                    }
                },
                DialogOverlay {
                    dismiss: DismissBehavior {
                        escape_key: true,
                        outside_pointer: true,
                        focus_outside: false,
                    },
                }
                DialogContent {
                    div { class: "flex flex-col space-y-1.5",
                        DialogTitle { "Confirm Deletion" }
                        DialogDescription {
                            match (state.pending_delete)() {
                                Some(state::PendingDelete::Folder(ref p)) => {
                                    format!("Permanently delete folder \"{}\" and all files inside it?", p.display())
                                }
                                Some(state::PendingDelete::File(ref p)) => {
                                    format!("Permanently delete \"{}\"?", p.display())
                                }
                                None => String::new(),
                            }
                        }
                    }
                    div { class: "flex justify-end gap-2 mt-3",
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| state.pending_delete.set(None),
                            "Cancel"
                        }
                        Button {
                            variant: ButtonVariant::Destructive,
                            onclick: move |_| {
                                if let Some(target) = (state.pending_delete)() {
                                    state.pending_delete.set(None);
                                    match target {
                                        state::PendingDelete::File(p) => state.delete_document_now(p),
                                        state::PendingDelete::Folder(p) => state.delete_folder_now(p),
                                    }
                                }
                            },
                            "Delete"
                        }
                    }
                }
            }

            // New Canvas Modal (replaced by instant inline folder creation for folders)

            // New Canvas Dialog
            Dialog {
                open: new_canvas_open,
                on_open_change: move |open: bool| {
                    if !open {
                        canvas_title_input.set(String::new());
                    }
                    state.new_canvas_dialog_open.set(open);
                },
                DialogOverlay {
                    dismiss: DismissBehavior {
                        escape_key: true,
                        outside_pointer: true,
                        focus_outside: false,
                    },
                }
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
                DialogOverlay {
                    dismiss: DismissBehavior {
                        escape_key: true,
                        outside_pointer: true,
                        focus_outside: false,
                    },
                }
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

fn execute_palette_command(id: &str, mut state: WorkspaceState, win: &DesktopContext) {
    match id {
        "new_note" => {
            state.create_untitled_note();
        }
        "daily_note" => {
            state.open_today_daily_note();
        }
        "new_canvas" => {
            state.create_untitled_canvas();
        }
        "new_folder" => {
            state.create_untitled_folder();
        }
        "new_tab" => {
            state.new_tab();
        }
        "close_tab" => {
            state.close_active_tab();
        }
        "next_tab" => {
            state.next_tab();
        }
        "prev_tab" => {
            state.prev_tab();
        }
        "save" => {
            state.save_active_note();
        }
        "go_back" => {
            state.go_back();
        }
        "go_forward" => {
            state.go_forward();
        }
        "toggle_mode" => {
            state.commit_block_edit();
            let next = if (state.editor_mode)() == EditorMode::Source {
                EditorMode::Hybrid
            } else {
                EditorMode::Source
            };
            state.editor_mode.set(next);
        }
        "find_note" => {
            state.open_find_in_note(false);
        }
        "search_vault" => {
            state.left_sidebar_open.set(true);
            state.left_panel.set(LeftPanel::Search);
        }
        "db_builder" => {
            state.open_db_builder_tab();
        }
        "graph" => {
            if (state.active_page)() == state::ActivePage::Workspace
                && (state.active_note_path)().is_some()
            {
                let next = !(state.graph_split_open)();
                state.graph_split_open.set(next);
            } else {
                state.active_page.set(state::ActivePage::Graph);
            }
        }
        "assistant" => {
            state.active_page.set(state::ActivePage::Assistant);
        }
        "assistant_sidebar" => {
            state.right_sidebar_open.set(true);
            state.right_panel.set(state::RightPanel::Assistant);
        }
        "toggle_left" => {
            state.left_sidebar_open.set(!(state.left_sidebar_open)());
        }
        "toggle_right" => {
            state.right_sidebar_open.set(!(state.right_sidebar_open)());
        }
        "toggle_theme" => {
            state.set_dark_mode(!(state.dark_mode)());
        }
        "rebuild_index" => {
            state.rebuild_database_index();
        }
        "optimize_db" => {
            state.optimize_databases();
        }
        "manage_vaults" => {
            views::open_vault_manager_window(
                (state.dark_mode)(),
                (state.hardware_acceleration)(),
                win,
            );
        }
        "settings" => {
            open_settings_window(&state, win);
        }
        "devtools" => {
            toggle_devtools(win);
        }
        _ => {}
    }
}
