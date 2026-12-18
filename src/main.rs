//! [INPUT]: GPUI 应用、HubView、主题确认框与各模块初始化入口。
//! [OUTPUT]: 创建 iqpi 主窗口、安装崩溃日志钩子、注册灯箱快捷键与托盘/全局热键分发。
//! [POS]: 进程入口把菜单、About 和退出动作交给主窗口，保留未发送内容的确认机会，并将崩溃堆栈写入 crash.log。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

// A release build is a window app: started from Explorer it must not open a
// console next to its window. Debug builds keep the console for their log.
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

// First, so that every module after it can use the `t!` macro.
#[macro_use]
mod i18n;

mod attachments;
#[cfg(all(debug_assertions, target_os = "macos"))]
mod automation;
mod chat;
mod diff;
mod dock;
mod file_tree;
mod highlight;
mod hub;
mod jsonl;
mod keys;
mod markdown;
mod markdown_ext;
mod open_url;
mod pi;
mod pi_auth;
mod pi_config;
mod pi_updates;
mod platform;
mod plugins;
mod pty;
mod selectable;
mod session_links;
mod session_search;
mod sessions;
mod settings;
mod setups;
#[cfg(not(target_os = "macos"))]
mod single_instance;
mod storage;
mod text_input;
mod ui;
mod updater;
mod wallpaper;
mod wechat_guard;
mod weixin_bridge;
mod window_frame;

use std::path::PathBuf;

use futures::StreamExt;

use gpui::{
    App, Application, Bounds, Focusable, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType,
    TitlebarOptions, WindowBounds, WindowOptions, actions, point, prelude::*, px, size,
};

use crate::hub::HubView;
use crate::ui::Assets;

actions!(
    app,
    [Quit, CheckForUpdates, About, Hide, HideOthers, ShowAll]
);

#[cfg(target_os = "windows")]
struct GlobalTray(Option<platform::tray::TrayIcon>);

#[cfg(target_os = "windows")]
impl gpui::Global for GlobalTray {}

#[cfg(target_os = "windows")]
#[derive(Default)]
struct GlobalWakeHotkey {
    initialized: bool,
    current: Option<String>,
    handle: Option<platform::hotkey::GlobalHotkey>,
}

#[cfg(target_os = "windows")]
impl gpui::Global for GlobalWakeHotkey {}

#[cfg(target_os = "windows")]
fn sync_wake_hotkey(
    desired: Option<String>,
    tx: &futures::channel::mpsc::UnboundedSender<platform::hotkey::HotkeyCommand>,
    cx: &mut App,
) {
    if !cx.has_global::<GlobalWakeHotkey>() {
        return;
    }
    {
        let state = cx.global::<GlobalWakeHotkey>();
        if state.initialized && state.current == desired {
            return;
        }
    }
    let Some(raw) = desired.as_deref() else {
        cx.global_mut::<GlobalWakeHotkey>().handle = None;
        let state = cx.global_mut::<GlobalWakeHotkey>();
        state.initialized = true;
        state.current = None;
        cx.set_global(settings::WakeHotkeyStatus::default());
        return;
    };
    let prev_registered = cx.global::<settings::WakeHotkeyStatus>().registered.clone();
    match platform::hotkey::parse_hotkey(raw) {
        Err(error) => {
            let state = cx.global_mut::<GlobalWakeHotkey>();
            state.initialized = true;
            state.current = desired;
            cx.set_global(settings::WakeHotkeyStatus {
                registered: prev_registered,
                error: Some(error),
            });
        }
        Ok(spec) => {
            let canonical = platform::hotkey::format_hotkey(spec);
            let had_handle = cx.global::<GlobalWakeHotkey>().handle.is_some();
            if prev_registered.as_deref() == Some(canonical.as_str()) && had_handle {
                let state = cx.global_mut::<GlobalWakeHotkey>();
                state.initialized = true;
                state.current = desired;
                cx.set_global(settings::WakeHotkeyStatus {
                    registered: Some(canonical),
                    error: None,
                });
                return;
            }
            // 注册新热键前先保留旧句柄；仅替换同一规范热键时才先释放旧句柄，冲突时保留原热键可用。
            if prev_registered.as_deref() == Some(canonical.as_str()) {
                cx.global_mut::<GlobalWakeHotkey>().handle = None;
            }
            match platform::hotkey::GlobalHotkey::spawn(spec, tx.clone()) {
                Ok(handle) => {
                    let state = cx.global_mut::<GlobalWakeHotkey>();
                    state.handle = Some(handle);
                    state.initialized = true;
                    state.current = desired;
                    cx.set_global(settings::WakeHotkeyStatus {
                        registered: Some(canonical),
                        error: None,
                    });
                }
                Err(error) => {
                    let state = cx.global_mut::<GlobalWakeHotkey>();
                    state.initialized = true;
                    state.current = desired;
                    cx.set_global(settings::WakeHotkeyStatus {
                        registered: prev_registered,
                        error: Some(error),
                    });
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn tray_labels(hotkey: Option<&str>) -> platform::tray::TrayLabels {
    let suffix = hotkey
        .map(str::trim)
        .filter(|h| !h.is_empty())
        .map(|h| format!(" ({h})"))
        .unwrap_or_default();
    platform::tray::TrayLabels {
        show: format!("{}{suffix}", t!("tray-show")),
        hide: format!("{}{suffix}", t!("tray-hide")),
        new_chat: t!("tray-new-chat"),
        settings: t!("tray-settings"),
        quit: t!("tray-quit"),
    }
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(dir) = sessions::app_data_directory() {
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("crash.log");
            let too_big = std::fs::metadata(&path).is_ok_and(|m| m.len() > 512 * 1024);
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(too_big)
                .append(!too_big)
                .open(&path)
            {
                use std::io::Write as _;
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let thread = std::thread::current();
                let name = thread.name().unwrap_or("unnamed");
                let location = info
                    .location()
                    .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                    .unwrap_or_else(|| "unknown".into());
                let payload = info
                    .payload()
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
                    .unwrap_or("<non-string panic payload>");
                let bt = std::backtrace::Backtrace::force_capture();
                let _ = writeln!(
                    file,
                    "=== iqpi {} unix={now} thread={name} @ {location} ===\n{payload}\n{bt}\n",
                    env!("CARGO_PKG_VERSION")
                );
            }
        }
        previous(info);
    }));
}

fn main() {
    #[cfg(target_os = "macos")]
    migrate_data_directory();
    if matches!(std::env::args().nth(1).as_deref(), Some("--version" | "-V")) {
        println!("iqpi {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    // Release tooling: the pi versions this build supports, as JSON.
    if std::env::args().nth(1).as_deref() == Some("--pi-compat") {
        println!("{}", pi::compatibility_json());
        return;
    }
    // Release tooling: licenses of the syntax definitions bundled for code
    // highlighting, appended to THIRD_PARTY_LICENSES.txt.
    if std::env::args().nth(1).as_deref() == Some("--syntax-licenses") {
        print!("{}", two_face::acknowledgement::listing().to_md());
        return;
    }
    install_panic_hook();
    // Usage: iqpi [--minimized] [workspace | iqpi://link]. A workspace is added to
    // the sidebar and a new session is opened in it.
    let mut start_minimized = false;
    let mut positional = Vec::new();
    for arg in std::env::args_os().skip(1) {
        if arg.to_str() == Some("--minimized") {
            start_minimized = true;
        } else {
            positional.push(arg);
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = start_minimized;
    let first_arg = positional.into_iter().next();
    let initial_link = first_arg
        .as_ref()
        .and_then(|argument| argument.to_str())
        .filter(|argument| argument.starts_with("iqpi:"))
        .map(str::to_string);
    let initial_workspace = first_arg
        .filter(|_| initial_link.is_none())
        .map(PathBuf::from)
        .map(|path| match platform::canonical(&path) {
            Ok(path) if path.is_dir() => path,
            Ok(path) => {
                eprintln!("iqpi: {} is not a directory", path.display());
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!("iqpi: {}: {error}", path.display());
                std::process::exit(1);
            }
        });

    // pi-gpui:// links (Info.plist registers the scheme). macOS can deliver
    // them before the window exists, so they wait in a channel.
    let (url_sender, mut url_receiver) = futures::channel::mpsc::unbounded::<Vec<String>>();
    #[cfg(not(target_os = "macos"))]
    {
        let message = match (&initial_link, &initial_workspace) {
            (Some(link), _) => link.clone(),
            (None, Some(workspace)) => open_url::workspace_link(workspace),
            (None, None) => single_instance::ACTIVATE.to_string(),
        };
        if single_instance::forward(&message) {
            return;
        }
        let sender = url_sender.clone();
        single_instance::listen(move |message| {
            sender.unbounded_send(vec![message]).ok();
        });
    }
    if let Some(link) = &initial_link {
        url_sender.unbounded_send(vec![link.clone()]).ok();
    }
    let app = Application::new().with_assets(Assets);
    app.on_open_urls(move |urls| {
        url_sender.unbounded_send(urls).ok();
    });
    app.run(move |cx: &mut App| {
        wallpaper::WallpaperStore::init(cx);
        settings::init(cx);
        cx.set_prompt_builder(ui::prompt::render_prompt);
        text_input::bind_keys(cx);
        chat::bind_keys(cx);
        ui::lightbox::bind_keys(cx);
        file_tree::bind_keys(cx);
        hub::bind_keys(cx);
        cx.bind_keys([KeyBinding::new(&crate::keys::binding("cmd-q"), Quit, None)]);
        // Windows users close a window with Alt+F4; the custom title bar does
        // not leave that to the system.
        #[cfg(target_os = "windows")]
        cx.bind_keys([KeyBinding::new("alt-f4", Quit, None)]);
        #[cfg(target_os = "macos")]
        cx.bind_keys([
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
        ]);
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.on_action(|_: &About, cx| {
            cx.defer(|cx| {
                if let Some(window) = cx.windows().iter().find_map(|w| w.downcast::<HubView>()) {
                    let _ = window.update(cx, |hub, _, cx| hub.show_about(cx));
                }
            });
        });
        cx.on_action(|_: &Quit, cx| {
            // 菜单和 Alt+F4 共用会话检查。等按键派发结束再借用窗口。
            cx.defer(|cx| {
                if let Some(window) = cx.windows().iter().find_map(|w| w.downcast::<HubView>()) {
                    window
                        .update(cx, |hub, window, cx| hub.request_quit(window, cx))
                        .ok();
                } else {
                    cx.quit();
                }
            });
        });
        updater::AutoUpdater::init(cx);
        cx.set_global(settings::WakeHotkeyStatus::default());
        cx.set_menus(app_menus());
        // The menus are in the language of the interface.
        cx.observe_global::<i18n::UserLanguages>(|cx| {
            cx.set_menus(app_menus());
            #[cfg(target_os = "windows")]
            if cx.has_global::<GlobalTray>()
                && let Some(tray) = &cx.global::<GlobalTray>().0
            {
                tray.set_labels(tray_labels(
                    settings::Settings::get(cx).wake_hotkey.as_deref(),
                ));
            }
        })
        .detach();
        #[cfg(target_os = "windows")]
        cx.on_app_quit(|cx| {
            if cx.has_global::<GlobalTray>() {
                cx.global_mut::<GlobalTray>().0 = None;
            }
            if cx.has_global::<GlobalWakeHotkey>() {
                cx.global_mut::<GlobalWakeHotkey>().handle = None;
            }
            async {}
        })
        .detach();
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                #[cfg(target_os = "windows")]
                if cx.has_global::<GlobalTray>() {
                    cx.global_mut::<GlobalTray>().0 = None;
                }
                #[cfg(target_os = "windows")]
                if cx.has_global::<GlobalWakeHotkey>() {
                    cx.global_mut::<GlobalWakeHotkey>().handle = None;
                }
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(1180.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(640.), px(420.))),
            // Draw our own title bar; macOS keeps the traffic lights.
            titlebar: Some(TitlebarOptions {
                title: Some("iqpi".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.), px(11.))),
            }),
            // Linux: draw the frame ourselves where the compositor allows it
            // (window_frame.rs); app_id matches the .desktop file for the icon.
            window_decorations: (!cfg!(target_os = "macos"))
                .then_some(gpui::WindowDecorations::Client),
            app_id: Some(
                if cfg!(target_os = "linux") {
                    "pi-gpui"
                } else {
                    "iqpi"
                }
                .into(),
            ),
            ..Default::default()
        };

        let window = match cx.open_window(options, |window, cx| {
            cx.new(|cx| HubView::new(initial_workspace.clone(), window, cx))
        }) {
            Ok(window) => window,
            Err(error) => {
                eprintln!("iqpi: failed to open a window: {error:#}");
                cx.quit();
                return;
            }
        };

        // A window driven by automation stays behind the user's work.
        #[cfg(all(debug_assertions, target_os = "macos"))]
        let activate = automation::folder().is_none();
        #[cfg(not(all(debug_assertions, target_os = "macos")))]
        let activate = !start_minimized;
        let focused = window.update(cx, |view, window, cx| {
            platform::register_main_window(window);
            window.focus(&view.focus_handle(cx));
            if activate {
                cx.activate(true);
            }
        });
        if let Err(error) = focused {
            eprintln!("iqpi: failed to focus the window: {error:#}");
        }
        #[cfg(all(debug_assertions, target_os = "macos"))]
        automation::start(window.into(), cx);

        #[cfg(target_os = "windows")]
        {
            let tray_target = window
                .update(cx, |_, window, _| {
                    platform::tray::TrayTarget::from_window(window)
                })
                .ok()
                .flatten();
            let (tray_tx, mut tray_rx) =
                futures::channel::mpsc::unbounded::<platform::tray::TrayCommand>();
            let initial_tray = if settings::Settings::get(cx).tray_icon {
                let labels = tray_labels(settings::Settings::get(cx).wake_hotkey.as_deref());
                tray_target.and_then(|target| {
                    platform::tray::TrayIcon::spawn(target, labels, tray_tx.clone())
                })
            } else {
                None
            };
            let has_initial_tray = initial_tray.is_some();
            cx.set_global(GlobalTray(initial_tray));
            if start_minimized && has_initial_tray {
                let _ = window.update(cx, |view, window, cx| view.hide_to_tray(window, cx));
            } else if start_minimized {
                cx.activate(true);
            }
            let (hotkey_tx, mut hotkey_rx) =
                futures::channel::mpsc::unbounded::<platform::hotkey::HotkeyCommand>();
            cx.set_global(GlobalWakeHotkey::default());
            sync_wake_hotkey(
                settings::Settings::get(cx).wake_hotkey.clone(),
                &hotkey_tx,
                cx,
            );
            cx.observe_global::<settings::Settings>(move |cx| {
                let current = settings::Settings::get(cx);
                let want_hotkey = current.wake_hotkey.clone();
                let want = current.tray_icon;
                sync_wake_hotkey(want_hotkey.clone(), &hotkey_tx, cx);
                let has = cx.has_global::<GlobalTray>() && cx.global::<GlobalTray>().0.is_some();
                if want && !has {
                    let labels = tray_labels(want_hotkey.as_deref());
                    let spawned = tray_target.and_then(|target| {
                        platform::tray::TrayIcon::spawn(target, labels, tray_tx.clone())
                    });
                    if cx.has_global::<GlobalTray>() {
                        cx.global_mut::<GlobalTray>().0 = spawned;
                    }
                } else if want && has {
                    if let Some(tray) = &cx.global::<GlobalTray>().0 {
                        tray.set_labels(tray_labels(want_hotkey.as_deref()));
                    }
                } else if !want && has {
                    cx.global_mut::<GlobalTray>().0 = None;
                    cx.defer(move |cx| {
                        window
                            .update(cx, |_, window, cx| {
                                platform::show_window(window);
                                window.activate_window();
                                cx.activate(true);
                            })
                            .ok();
                    });
                }
            })
            .detach();
            cx.spawn(async move |cx| {
                while let Some(command) = tray_rx.next().await {
                    let keep = window.update(cx, |view, window, cx| match command {
                        platform::tray::TrayCommand::Show => {
                            platform::show_window(window);
                            window.activate_window();
                            cx.activate(true);
                            view.focus_notified_chat(cx);
                            view.poll_visible_profile(cx);
                        }
                        platform::tray::TrayCommand::ToggleVisible => {
                            if platform::is_window_visible(window) {
                                view.hide_to_tray(window, cx);
                            } else {
                                platform::show_window(window);
                                window.activate_window();
                                cx.activate(true);
                                view.focus_notified_chat(cx);
                                view.poll_visible_profile(cx);
                            }
                        }
                        platform::tray::TrayCommand::NewChat => {
                            platform::show_window(window);
                            window.activate_window();
                            cx.activate(true);
                            view.new_chat_from_tray(window, cx);
                            view.poll_visible_profile(cx);
                        }
                        platform::tray::TrayCommand::OpenSettings => {
                            platform::show_window(window);
                            window.activate_window();
                            cx.activate(true);
                            view.open_settings_from_tray(window, cx);
                            view.poll_visible_profile(cx);
                        }
                        platform::tray::TrayCommand::Quit => {
                            platform::show_window(window);
                            window.activate_window();
                            cx.activate(true);
                            view.request_quit(window, cx);
                        }
                    });
                    if keep.is_err() {
                        break;
                    }
                }
            })
            .detach();
            cx.spawn(async move |cx| {
                while let Some(command) = hotkey_rx.next().await {
                    let keep = window.update(cx, |view, window, cx| match command {
                        platform::hotkey::HotkeyCommand::ToggleWindow => {
                            if view.is_recording_hotkey() {
                                return;
                            }
                            if platform::is_window_visible(window) && window.is_window_active() {
                                if settings::Settings::get(cx).tray_icon
                                    && platform::tray::is_running()
                                {
                                    view.hide_to_tray(window, cx);
                                } else {
                                    window.minimize_window();
                                }
                            } else {
                                platform::show_window(window);
                                window.activate_window();
                                cx.activate(true);
                                view.poll_visible_profile(cx);
                            }
                        }
                    });
                    if keep.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }

        cx.spawn(async move |cx| {
            while let Some(urls) = url_receiver.next().await {
                let opened = window.update(cx, |view, window, cx| {
                    // "activate" (single_instance.rs) only brings the window forward.
                    for url in urls.iter().filter(|url| url.as_str() != "activate") {
                        view.open_url(url, cx);
                    }
                    platform::show_window(window);
                    window.activate_window();
                    view.poll_visible_profile(cx);
                });
                if opened.is_err() {
                    break;
                }
                cx.update(|cx| cx.activate(true)).ok();
            }
        })
        .detach();
    });
}

/// The app was called "Pi GPU UI" before; keep its projects and settings.
#[cfg(target_os = "macos")]
fn migrate_data_directory() {
    let Some(home) = sessions::home_directory() else {
        return;
    };
    let support = home.join("Library/Application Support");
    let (old, new) = (support.join("pi-gpu-ui"), support.join("pi-gpui"));
    if old.is_dir()
        && !new.exists()
        && let Err(error) = std::fs::rename(&old, &new)
    {
        eprintln!("iqpi: could not move {}: {error}", old.display());
    }
}

/// The macOS menu bar, laid out like Zed's.
fn app_menus() -> Vec<Menu> {
    use crate::text_input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
    vec![
        Menu {
            name: "iqpi".into(),
            items: vec![
                MenuItem::action(t!("menu-about"), About),
                MenuItem::action(t!("menu-check-for-updates"), CheckForUpdates),
                MenuItem::separator(),
                MenuItem::action(t!("menu-settings"), hub::OpenSettings),
                MenuItem::separator(),
                MenuItem::os_submenu(t!("menu-services"), SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(t!("menu-hide"), Hide),
                MenuItem::action(t!("menu-hide-others"), HideOthers),
                MenuItem::action(t!("menu-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(t!("menu-quit"), Quit),
            ],
        },
        Menu {
            name: t!("menu-file").into(),
            items: vec![
                MenuItem::action(t!("menu-new-session"), hub::NewChat),
                MenuItem::action(t!("menu-close-session"), hub::CloseChat),
                MenuItem::action(t!("menu-reload-sessions"), hub::ReloadSessions),
                MenuItem::action(t!("menu-reload-all-sessions"), hub::ReloadAllSessions),
                MenuItem::action(t!("menu-add-project"), hub::AddWorkspace),
                MenuItem::separator(),
                MenuItem::action(t!("menu-search-sessions"), hub::SearchSessions),
            ],
        },
        Menu {
            name: t!("menu-edit").into(),
            items: vec![
                MenuItem::os_action(t!("menu-undo"), Undo, OsAction::Undo),
                MenuItem::os_action(t!("menu-redo"), Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action(t!("menu-cut"), Cut, OsAction::Cut),
                MenuItem::os_action(t!("menu-copy"), Copy, OsAction::Copy),
                MenuItem::os_action(t!("menu-paste"), Paste, OsAction::Paste),
                MenuItem::os_action(t!("menu-select-all"), SelectAll, OsAction::SelectAll),
            ],
        },
        Menu {
            name: t!("menu-view").into(),
            items: vec![
                MenuItem::action(t!("menu-left-panel"), hub::ToggleLeftDock),
                MenuItem::action(t!("menu-right-panel"), hub::ToggleRightDock),
                MenuItem::action(t!("menu-files"), hub::ToggleFiles),
                MenuItem::action(t!("menu-changes"), hub::ToggleChanges),
                MenuItem::separator(),
                MenuItem::action(t!("menu-session-tree"), chat::ToggleTree),
                MenuItem::action(t!("menu-change-model"), chat::ToggleModelPicker),
                MenuItem::action(t!("menu-toggle-details"), hub::ToggleDetails),
                MenuItem::separator(),
                MenuItem::action(t!("menu-enter-full-screen"), hub::ToggleFullScreen),
            ],
        },
        Menu {
            name: t!("menu-window").into(),
            items: vec![
                MenuItem::action(t!("menu-minimize"), hub::Minimize),
                MenuItem::action(t!("menu-zoom"), hub::Zoom),
            ],
        },
    ]
}
