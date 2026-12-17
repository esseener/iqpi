//! [INPUT]: 操作系统窗口、剪贴板、文件系统与子进程接口。
//! [OUTPUT]: 提供窗口拖动与隐藏、剪贴板读取、工作集内存回收、路径操作和进程树退出。
//! [POS]: 仅此层封装 GPUI 未覆盖的平台能力。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

//! Platform pieces gpui 0.2.2 does not provide: AppKit calls on macOS, the
//! freedesktop equivalents on Linux, and Win32 calls on Windows.

// `objc` 0.2 macros probe a `cargo-clippy` feature that modern rustc flags.
#![allow(unexpected_cfgs)]

use gpui::Window;

pub(crate) mod autostart;
pub(crate) mod clipboard;
pub(crate) mod hotkey;
#[cfg(target_os = "windows")]
pub(crate) mod tray;

/// Starts dragging the window from our custom title bar.
///
/// Call it on the first mouse move after a mouse down in the title bar, like
/// Zed does. Newer gpui implements this in `Window::start_window_move` with
/// `-[NSWindow performWindowDragWithEvent:]`; in 0.2.2 that method is a no-op
/// on macOS, so we send the same message ourselves.
#[cfg(target_os = "macos")]
pub fn start_window_drag(window: &Window) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // `Window` also has an inherent `window_handle()`; ask the raw-window-handle trait.
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return;
    };
    let view = appkit.ns_view.as_ptr() as *mut Object;

    // SAFETY: `view` is gpui's live NSView for this window (we are inside one of
    // its event handlers, on the main thread). All messages are standard AppKit
    // API, and null results are checked before use.
    unsafe {
        let ns_window: *mut Object = msg_send![view, window];
        if ns_window.is_null() {
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let event: *mut Object = msg_send![app, currentEvent];
        if event.is_null() {
            return;
        }
        let _: () = msg_send![ns_window, performWindowDragWithEvent: event];
    }
}

/// Linux: ask the compositor to move the window.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn start_window_drag(window: &Window) {
    window.start_window_move();
}

/// Windows: release GPUI's client capture and ask Windows to begin a native
/// non-client caption drag. This handles drags that start before GPUI's cached
/// hit-test updates WM_NCHITTEST to HTCAPTION.
#[cfg(target_os = "windows")]
pub fn start_window_drag(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, HTCAPTION, PostMessageW, WM_NCLBUTTONDOWN,
    };

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is this window's live Win32 handle on the main thread.
    // Releasing capture and posting WM_NCLBUTTONDOWN(HTCAPTION) lets Windows
    // run its native move/snap loop after the current event handler returns.
    unsafe {
        let _ = ReleaseCapture();
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        let lparam =
            LPARAM(((cursor.y as i16 as u16 as isize) << 16) | (cursor.x as i16 as u16 as isize));
        let _ = PostMessageW(
            Some(hwnd),
            WM_NCLBUTTONDOWN,
            WPARAM(HTCAPTION as usize),
            lparam,
        );
    }
}

/// 将已隐藏或最小化的主窗口恢复并置顶显示（供托盘与单实例激活共用）。
pub fn show_window(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            IsIconic, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
        };

        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
        // SAFETY: `hwnd` is this window's live Win32 handle on the UI thread.
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

/// 将主窗口隐藏到任务栏系统托盘（不退出进程）。
#[cfg(target_os = "windows")]
pub fn hide_window(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is this window's live Win32 handle on the UI thread.
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

/// 窗口藏入托盘后请求操作系统修剪非活跃冷页工作集；仅减少常驻物理内存，前台使用不受影响。
pub fn trim_working_set() {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Memory::{
            SETPROCESSWORKINGSETSIZEEX_FLAGS, SetProcessWorkingSetSizeEx,
        };
        use windows::Win32::System::Threading::GetCurrentProcess;

        // SAFETY: passing `usize::MAX` for both min/max with flags=0 asks Windows to empty
        // the calling process's working set safely without lowering future capacity.
        unsafe {
            let _ = SetProcessWorkingSetSizeEx(
                GetCurrentProcess(),
                usize::MAX,
                usize::MAX,
                SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
            );
        }
    }
}

#[cfg(target_os = "windows")]
static MAIN_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// 登记主窗口句柄，供后台轮询判断是否最小化或隐藏至托盘。
pub fn register_main_window(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::sync::atomic::Ordering;

        if let Ok(handle) = HasWindowHandle::window_handle(window)
            && let RawWindowHandle::Win32(win32) = handle.as_raw()
        {
            MAIN_HWND.store(win32.hwnd.get(), Ordering::SeqCst);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

/// 主窗口当前是否可见且未最小化；隐藏到托盘或最小化时暂停高频后台轮询。
pub fn main_window_visible() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::sync::atomic::Ordering;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};

        let raw = MAIN_HWND.load(Ordering::SeqCst);
        if raw == 0 {
            return true;
        }
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        // SAFETY: `hwnd` is the registered main window handle; Win32 returns FALSE if invalid.
        unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() }
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// 主窗口当前是否真正位于前台且未最小化；用于抑制前台焦点期间的冗余系统通知。
pub fn is_main_window_foreground() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::sync::atomic::Ordering;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, IsIconic, IsWindowVisible,
        };

        let raw = MAIN_HWND.load(Ordering::SeqCst);
        if raw == 0 {
            return true;
        }
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        // SAFETY: `hwnd` is the registered main window handle; Win32 compares HWND identity safely.
        unsafe {
            IsWindowVisible(hwnd).as_bool()
                && !IsIconic(hwnd).as_bool()
                && GetForegroundWindow() == hwnd
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

/// 当应用位于后台时，发送 Windows 托盘气球通知并在任务栏闪烁窗口图标提醒用户。
pub fn notify_background(title: &str, body: &str, warning: bool) {
    #[cfg(target_os = "windows")]
    {
        use std::sync::atomic::Ordering;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO, FlashWindowEx,
        };

        let _ = tray::show_balloon(title, body, warning);
        let raw = MAIN_HWND.load(Ordering::SeqCst);
        if raw != 0 && !is_main_window_foreground() {
            let hwnd = HWND(raw as *mut std::ffi::c_void);
            let info = FLASHWINFO {
                cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
                hwnd,
                dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG,
                uCount: 3,
                dwTimeout: 0,
            };
            // SAFETY: `info` points to a valid `FLASHWINFO` struct on the stack for `hwnd`.
            unsafe {
                let _ = FlashWindowEx(&info);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, body, warning);
    }
}

#[cfg(target_os = "windows")]
pub fn is_window_visible(window: &Window) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return true;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return true;
    };
    let hwnd = HWND(win32.hwnd.get() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is this window's live Win32 handle on the UI thread.
    unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() }
}

/// Tells macOS whether the app looks dark or light, so system-drawn parts
/// (traffic lights, menus, scroll bars, permission sheets) and other apps
/// asking for our appearance match the theme instead of the system setting.
#[cfg(target_os = "macos")]
pub fn set_app_appearance(dark: bool) {
    use std::ffi::CString;

    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    let name = if dark {
        "NSAppearanceNameDarkAqua"
    } else {
        "NSAppearanceNameAqua"
    };
    let Ok(name) = CString::new(name) else {
        return;
    };
    // SAFETY: called on the main thread after AppKit finished launching; all
    // messages are standard AppKit API and null results are checked.
    unsafe {
        let name: *mut Object = msg_send![class!(NSString), stringWithUTF8String: name.as_ptr()];
        let appearance: *mut Object = msg_send![class!(NSAppearance), appearanceNamed: name];
        if appearance.is_null() {
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setAppearance: appearance];
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_app_appearance(_dark: bool) {}

/// Moves a file to the Trash, so a deleted session can still be restored.
#[cfg(target_os = "macos")]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt as _;

    use objc::runtime::{NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    let path_c = CString::new(path.as_os_str().as_bytes()).map_err(|error| error.to_string())?;
    // SAFETY: standard Foundation calls on the main thread; the out-pointers
    // are valid for the duration of the call and results are checked.
    unsafe {
        let string: *mut Object =
            msg_send![class!(NSString), stringWithUTF8String: path_c.as_ptr()];
        let url: *mut Object = msg_send![class!(NSURL), fileURLWithPath: string];
        let manager: *mut Object = msg_send![class!(NSFileManager), defaultManager];
        let mut error: *mut Object = std::ptr::null_mut();
        let ok: objc::runtime::BOOL = msg_send![
            manager,
            trashItemAtURL: url
            resultingItemURL: std::ptr::null_mut::<*mut Object>()
            error: &mut error
        ];
        if ok != NO {
            return Ok(());
        }
        if error.is_null() {
            return Err(t!("trash-failed"));
        }
        let description: *mut Object = msg_send![error, localizedDescription];
        let utf8: *const std::os::raw::c_char = msg_send![description, UTF8String];
        Err(std::ffi::CStr::from_ptr(utf8)
            .to_string_lossy()
            .into_owned())
    }
}

/// Windows: sends `path` to the Recycle Bin natively via Win32 UTF-16
/// `SHFileOperationW` — zero PowerShell, zero GBK/UTF-8 mojibake, full CJK
/// and Unicode path support.
#[cfg(target_os = "windows")]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt as _;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
        SHFileOperationW,
    };
    use windows::core::PCWSTR;

    if !path.exists() {
        return Ok(());
    }
    // SHFileOperationW requires an absolute path without the `\\?\` verbatim prefix.
    let resolved = canonical(path).unwrap_or_else(|_| path.to_path_buf());
    let mut wide: Vec<u16> = resolved.as_os_str().encode_wide().collect();
    wide.push(0);
    wide.push(0);

    let flags = (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_NOERRORUI.0 | FOF_SILENT.0) as u16;
    let mut op = SHFILEOPSTRUCTW {
        hwnd: HWND::default(),
        wFunc: FO_DELETE,
        pFrom: PCWSTR(wide.as_ptr()),
        pTo: PCWSTR::null(),
        fFlags: flags,
        fAnyOperationsAborted: Default::default(),
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: PCWSTR::null(),
    };
    let code = unsafe { SHFileOperationW(&mut op) };
    if (code == 0 && !op.fAnyOperationsAborted.as_bool()) || !resolved.exists() {
        Ok(())
    } else {
        Err(format!(
            "{} (Win32 0x{code:X})",
            t!("trash-failed-recycle-bin")
        ))
    }
}

/// `gio trash` (GLib, on GNOME and most other desktops), then `kioclient`
/// (KDE), then `trash-put` (trash-cli). Never deletes for good: without any of
/// them the file stays where it is.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::process::Command;

    let attempts: [(&str, &[&str]); 3] = [
        ("gio", &["trash", "--"]),
        ("kioclient", &["move"]),
        ("trash-put", &["--"]),
    ];
    for (program, args) in attempts {
        let mut command = Command::new(program);
        command.args(args).arg(path);
        if program == "kioclient" {
            command.arg("trash:/");
        }
        match command.output() {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err(if message.is_empty() {
                    t!("trash-failed")
                } else {
                    message
                });
            }
            Err(_) => continue,
        }
    }
    Err(t!("trash-no-tool"))
}

/// Shows the file in Finder, Explorer or the Linux file manager.
pub fn reveal_in_file_manager(path: &std::path::Path) {
    use std::process::Command;

    let result = if cfg!(target_os = "macos") {
        Command::new("open").arg("-R").arg(path).spawn().map(drop)
    } else if cfg!(target_os = "windows") {
        // `/select,"<path>"` 必须整体作为 raw_arg，避免空格/正斜杠路径触发 Rust 引号转义导致 Explorer 失灵。
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt as _;
            let arg = explorer_select_arg(path);
            Command::new("explorer").raw_arg(arg).spawn().map(drop)
        }
        #[cfg(not(target_os = "windows"))]
        unreachable!()
    } else {
        // The freedesktop FileManager1 interface selects the file (Nautilus,
        // Dolphin, Nemo, Thunar…); otherwise just open its folder.
        let uri = file_uri(path);
        let selected = Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.freedesktop.FileManager1",
                "--object-path",
                "/org/freedesktop/FileManager1",
                "--method",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("['{}']", uri.replace('\'', "%27")))
            .arg("")
            .output()
            .is_ok_and(|output| output.status.success());
        if selected {
            Ok(())
        } else {
            let folder = path.parent().unwrap_or(path);
            Command::new("xdg-open").arg(folder).spawn().map(drop)
        }
    };
    if let Err(error) = result {
        eprintln!("iqpi: could not reveal {}: {error}", path.display());
    }
}

/// Opens a file in Zed when it is installed, otherwise in the default editor.
pub fn open_in_editor(path: &std::path::Path) {
    use std::process::Command;

    let result = if cfg!(target_os = "macos") {
        let zed = std::path::Path::new("/Applications/Zed.app");
        let mut command = Command::new("open");
        if zed.exists() {
            command.arg("-a").arg(zed);
        } else {
            command.arg("-t");
        }
        command.arg(path).spawn().map(drop)
    } else if cfg!(target_os = "windows") {
        match crate::pi::find_on_path("zed") {
            Some(zed) => {
                let mut command = Command::new(zed);
                command.arg(path);
                hide_console(&mut command);
                command.spawn().map(drop)
            }
            // `start` (a cmd built-in) opens the file with its associated app.
            None => {
                let mut command = Command::new("cmd");
                command.args(["/C", "start", ""]).arg(path);
                hide_console(&mut command);
                command.spawn().map(drop)
            }
        }
    } else {
        // Zed's CLI is `zed`, or `zeditor` in some distributions' packages.
        match ["zed", "zeditor"]
            .into_iter()
            .find(|program| crate::pi::find_on_path(program).is_some())
        {
            Some(zed) => Command::new(zed).arg(path).spawn().map(drop),
            None => Command::new("xdg-open").arg(path).spawn().map(drop),
        }
    };
    if let Err(error) = result {
        eprintln!("iqpi: could not open {}: {error}", path.display());
    }
}

/// `file://` URI with the bytes that need it percent-encoded.
#[cfg(not(target_os = "windows"))]
fn file_uri(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt as _;

    let mut uri = String::from("file://");
    push_percent_encoded(&mut uri, path.as_os_str().as_bytes(), b"/-._~");
    uri
}

/// `C:\Users\me\my app` → `file:///C:/Users/me/my%20app`.
#[cfg(target_os = "windows")]
fn file_uri(path: &std::path::Path) -> String {
    let text = path.to_string_lossy();
    // `canonicalize` returns `\\?\C:\…`; the prefix is not part of the path.
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let text = text.replace('\\', "/");
    if let Some(unc) = text.strip_prefix("//") {
        // `\\server\share\file` → `file://server/share/file`.
        let mut uri = String::from("file://");
        push_percent_encoded(&mut uri, unc.as_bytes(), b"/-._~");
        uri
    } else {
        let mut uri = String::from("file:///");
        push_percent_encoded(&mut uri, text.trim_start_matches('/').as_bytes(), b"/-._~:");
        uri
    }
}

fn push_percent_encoded(uri: &mut String, bytes: &[u8], safe: &[u8]) {
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || safe.contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
}

/// Files copied in Finder (file URLs on the general pasteboard).
#[cfg(target_os = "macos")]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    use std::ffi::{CStr, CString};

    use objc::runtime::{Class, Object, YES};
    use objc::{class, msg_send, sel, sel_impl};

    let Ok(key) = CString::new("NSPasteboardURLReadingFileURLsOnlyKey") else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    // SAFETY: standard AppKit/Foundation calls on the main thread; every
    // returned object is checked for null before use.
    unsafe {
        let pasteboard: *mut Object = msg_send![class!(NSPasteboard), generalPasteboard];
        if pasteboard.is_null() {
            return paths;
        }
        let url_class: *const Class = class!(NSURL);
        let classes: *mut Object = msg_send![class!(NSArray), arrayWithObject: url_class];
        let key: *mut Object = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
        let yes: *mut Object = msg_send![class!(NSNumber), numberWithBool: YES];
        let options: *mut Object =
            msg_send![class!(NSDictionary), dictionaryWithObject: yes forKey: key];
        let urls: *mut Object =
            msg_send![pasteboard, readObjectsForClasses: classes options: options];
        if urls.is_null() {
            return paths;
        }
        let count: usize = msg_send![urls, count];
        for index in 0..count {
            let url: *mut Object = msg_send![urls, objectAtIndex: index];
            let path: *mut Object = msg_send![url, path];
            if path.is_null() {
                continue;
            }
            let utf8: *const std::os::raw::c_char = msg_send![path, UTF8String];
            if !utf8.is_null() {
                paths.push(std::path::PathBuf::from(
                    CStr::from_ptr(utf8).to_string_lossy().into_owned(),
                ));
            }
        }
    }
    paths
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    Vec::new()
}

/// A timestamp as the local clock shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// 1–12.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

#[cfg(unix)]
pub fn local_time(ms: i64) -> LocalTime {
    let seconds = (ms / 1000) as libc::time_t;
    // SAFETY: localtime_r only writes into the struct we pass.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&seconds, &mut tm);
        tm
    };
    LocalTime {
        year: 1900 + tm.tm_year,
        month: (tm.tm_mon + 1).clamp(1, 12) as u32,
        day: tm.tm_mday.clamp(1, 31) as u32,
        hour: tm.tm_hour.clamp(0, 23) as u32,
        minute: tm.tm_min.clamp(0, 59) as u32,
        second: tm.tm_sec.clamp(0, 60) as u32,
    }
}

#[cfg(target_os = "windows")]
pub fn local_time(ms: i64) -> LocalTime {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

    // FILETIME counts 100 ns ticks since 1601; Unix time counts seconds since 1970.
    const UNIX_EPOCH_TICKS: i128 = 116_444_736_000_000_000;
    let ticks = (ms.max(0) as i128 * 10_000 + UNIX_EPOCH_TICKS).min(u64::MAX as i128) as u64;
    let file_time = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: both calls only write into SYSTEMTIME values we own; passing no
    // time zone means the current one, with its daylight saving rule.
    let converted = unsafe {
        FileTimeToSystemTime(&file_time, &mut utc).is_ok()
            && SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_ok()
    };
    if !converted {
        return LocalTime {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
        };
    }
    LocalTime {
        year: local.wYear as i32,
        month: local.wMonth as u32,
        day: local.wDay as u32,
        hour: local.wHour as u32,
        minute: local.wMinute as u32,
        second: local.wSecond as u32,
    }
}

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Keeps a console window from appearing when a GUI app starts a console
/// program. On other systems there is nothing to hide.
pub fn hide_console(command: &mut std::process::Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = command;
    }
}

/// Stops a child and, on Windows, the processes it started. `cmd /c pi.cmd`
/// leaves node as a grandchild, which a plain `kill` would keep running.
pub fn kill_process_tree(child: &mut std::process::Child) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;

        let program = std::env::var_os("SystemRoot")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
            .join("System32")
            .join("taskkill.exe");
        let mut command = Command::new(program);
        command.args(["/PID", &child.id().to_string(), "/T", "/F"]);
        command
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        hide_console(&mut command);
        if command.status().is_ok_and(|status| status.success()) {
            return Ok(());
        }
    }
    child.kill()
}

/// Asks for one or more folders with the system open panel.
///
/// gpui builds a new `NSOpenPanel` for every prompt, and building one blocks
/// the main thread while AppKit connects to its out-of-process panel service
/// (about half a second the first time, 150 ms after that). We build the panel
/// once and reuse it, so only the first prompt pays that cost.
///
/// Must not be polled while gpui is mid-update: call it from a spawned task.
#[cfg(target_os = "macos")]
pub async fn pick_folders(prompt: String) -> Result<Option<Vec<std::path::PathBuf>>, String> {
    use std::cell::{Cell, RefCell};
    use std::ffi::{CStr, CString};

    use block::ConcreteBlock;
    use futures::channel::oneshot;
    use objc::runtime::{NO, Object, YES};
    use objc::{class, msg_send, sel, sel_impl};

    thread_local! {
        static PANEL: Cell<*mut Object> = const { Cell::new(std::ptr::null_mut()) };
    }
    const MODAL_RESPONSE_OK: isize = 1;

    let prompt = CString::new(prompt).map_err(|error| error.to_string())?;
    let (done_tx, done_rx) = oneshot::channel::<Option<Vec<std::path::PathBuf>>>();
    // SAFETY: runs on the main thread (gpui's foreground executor). The panel
    // is retained for the life of the app, so the pointer the completion block
    // captures stays valid; all other messages are standard AppKit API.
    unsafe {
        let mut panel = PANEL.with(Cell::get);
        if panel.is_null() {
            panel = msg_send![class!(NSOpenPanel), openPanel];
            if panel.is_null() {
                return Err("NSOpenPanel is unavailable".to_string());
            }
            let _: *mut Object = msg_send![panel, retain];
            PANEL.with(|cell| cell.set(panel));
        }
        let visible: objc::runtime::BOOL = msg_send![panel, isVisible];
        if visible != NO {
            // Already asking; bring it forward instead of starting a second prompt.
            let _: () = msg_send![panel, makeKeyAndOrderFront: std::ptr::null_mut::<Object>()];
            return Ok(None);
        }
        let _: () = msg_send![panel, setCanChooseDirectories: YES];
        let _: () = msg_send![panel, setCanChooseFiles: NO];
        let _: () = msg_send![panel, setAllowsMultipleSelection: YES];
        let _: () = msg_send![panel, setCanCreateDirectories: YES];
        let _: () = msg_send![panel, setResolvesAliases: NO];
        let prompt: *mut Object =
            msg_send![class!(NSString), stringWithUTF8String: prompt.as_ptr()];
        let _: () = msg_send![panel, setPrompt: prompt];

        let done_tx = RefCell::new(Some(done_tx));
        let block = ConcreteBlock::new(move |response: isize| {
            let mut paths = Vec::new();
            if response == MODAL_RESPONSE_OK {
                let urls: *mut Object = msg_send![panel, URLs];
                let count: usize = if urls.is_null() {
                    0
                } else {
                    msg_send![urls, count]
                };
                for index in 0..count {
                    let url: *mut Object = msg_send![urls, objectAtIndex: index];
                    let path: *mut Object = msg_send![url, path];
                    if path.is_null() {
                        continue;
                    }
                    let utf8: *const std::os::raw::c_char = msg_send![path, UTF8String];
                    if !utf8.is_null() {
                        paths.push(std::path::PathBuf::from(
                            CStr::from_ptr(utf8).to_string_lossy().into_owned(),
                        ));
                    }
                }
            }
            if let Some(done_tx) = done_tx.borrow_mut().take() {
                let _ = done_tx.send((response == MODAL_RESPONSE_OK).then_some(paths));
            }
        });
        let block = block.copy();
        let _: () = msg_send![panel, beginWithCompletionHandler: &*block];
    }
    Ok(done_rx.await.unwrap_or(None))
}

/// `path` with its symlinks resolved, written the way the rest of the system
/// writes it. On Windows `canonicalize` answers in the verbatim form,
/// `\\?\C:\Users\me`: pi names its session folders after the plain path,
/// and `cmd.exe` cannot work in a verbatim one.
pub fn canonical(path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    path.canonicalize()
        .map(|path| without_verbatim_prefix(&path))
}

/// The path without Windows' verbatim prefix; any other path, and every path
/// on other systems, comes back as it is. Also for paths saved by versions
/// that kept the prefix.
pub fn without_verbatim_prefix(path: &std::path::Path) -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(plain) = path.to_str().and_then(strip_verbatim) {
        return std::path::PathBuf::from(plain);
    }
    path.to_path_buf()
}

/// `\\?\C:\Users\me` → `C:\Users\me`, `\\?\UNC\server\share` → `\\server\share`.
#[cfg(any(target_os = "windows", test))]
fn strip_verbatim(text: &str) -> Option<String> {
    let rest = text.strip_prefix(r"\\?\")?;
    Some(match rest.strip_prefix(r"UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => rest.to_string(),
    })
}

#[cfg(any(target_os = "windows", test))]
fn explorer_select_arg(path: &std::path::Path) -> String {
    let text = path.to_string_lossy();
    let plain = strip_verbatim(&text).unwrap_or_else(|| text.into_owned());
    let win = plain.replace('/', r"\").replace('"', "");
    format!("/select,\"{win}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verbatim_prefix_comes_off_a_windows_path() {
        assert_eq!(
            strip_verbatim(r"\\?\C:\Users\JC").as_deref(),
            Some(r"C:\Users\JC")
        );
        assert_eq!(
            strip_verbatim(r"\\?\UNC\server\share\project").as_deref(),
            Some(r"\\server\share\project")
        );
        assert_eq!(strip_verbatim(r"C:\Users\JC"), None);
        assert_eq!(strip_verbatim(r"\\server\share"), None);
        assert_eq!(strip_verbatim("/Users/me"), None);
    }

    /// The folder pi keeps a project's sessions in is named after this path.
    #[cfg(target_os = "windows")]
    #[test]
    fn a_canonical_path_is_a_plain_one() {
        let path = canonical(&std::env::temp_dir()).unwrap();
        assert!(!path.to_string_lossy().starts_with(r"\\?\"), "{path:?}");
        assert!(path.is_dir());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn move_to_trash_handles_cjk_and_missing_paths() {
        let dir = std::env::temp_dir().join("iqpi-trash-测试日常助理");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("2026-12-14_中文会话.jsonl");
        std::fs::write(&file, "{}\n").unwrap();
        assert!(file.exists());
        move_to_trash(&file).expect("native Win32 trash should succeed on CJK paths");
        assert!(!file.exists(), "file should be moved to Recycle Bin");
        // Deleting a missing/unsaved session file is a clean no-op.
        move_to_trash(&file).expect("missing file should return Ok(())");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explorer_select_arg_normalizes_slashes_and_quotes_spaces() {
        assert_eq!(
            explorer_select_arg(std::path::Path::new(r"\\?\D:/iqpi/my dir/a,b.png")),
            r#"/select,"D:\iqpi\my dir\a,b.png""#
        );
    }
}
