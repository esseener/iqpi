//! [INPUT]: 用户配置的全局唤醒快捷键字符串、GPUI 按键事件与 Win32 RegisterHotKey 消息窗口。
//! [OUTPUT]: 解析与校验跨平台快捷键组合；在 Windows 后台消息线程注册全局热键并回调主窗切换。
//! [POS]: 快捷键解析与校验在全平台单测，热键系统注册线程仅在 Windows 编译运行。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeySpec {
    pub modifiers: u32,
    pub vk: u32,
}

pub fn parse_hotkey(raw: &str) -> Result<HotkeySpec, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(t!("settings-hotkey-invalid"));
    }

    let mut modifiers = 0u32;
    let mut main_key: Option<(u32, bool)> = None;

    for token in trimmed.split('+').map(str::trim) {
        if token.is_empty() {
            return Err(t!("settings-hotkey-invalid"));
        }
        let lower = token.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => modifiers |= MOD_CONTROL,
            "alt" => modifiers |= MOD_ALT,
            "shift" => modifiers |= MOD_SHIFT,
            "win" | "super" | "meta" | "cmd" => modifiers |= MOD_WIN,
            _ => {
                let parsed =
                    parse_virtual_key(&lower).ok_or_else(|| t!("settings-hotkey-invalid"))?;
                if main_key.is_some() {
                    return Err(t!("settings-hotkey-invalid"));
                }
                main_key = Some(parsed);
            }
        }
    }

    let Some((vk, allow_unmodified)) = main_key else {
        return Err(t!("settings-hotkey-invalid"));
    };
    if !allow_unmodified && (modifiers & (MOD_CONTROL | MOD_ALT | MOD_WIN)) == 0 {
        return Err(t!("settings-hotkey-need-modifier"));
    }

    Ok(HotkeySpec { modifiers, vk })
}

fn parse_virtual_key(lower: &str) -> Option<(u32, bool)> {
    if let Some(num) = lower
        .strip_prefix('f')
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| (1..=24).contains(&n))
    {
        return Some((0x70 + (num - 1), true));
    }
    if let Some(num) = lower
        .strip_prefix("num")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| n <= 9)
    {
        return Some((0x60 + num, false));
    }
    if lower.len() == 1 {
        let ch = lower.as_bytes()[0];
        if ch.is_ascii_lowercase() {
            return Some((u32::from(ch - b'a') + 0x41, false));
        }
        if ch.is_ascii_digit() {
            return Some((u32::from(ch), false));
        }
    }
    let mapped = match lower {
        "pause" => (0x13, true),
        "printscreen" | "prtsc" | "snapshot" => (0x2C, true),
        "scrolllock" | "scroll" => (0x91, true),
        "space" => (0x20, false),
        "tab" => (0x09, false),
        "enter" | "return" => (0x0D, false),
        "esc" | "escape" => (0x1B, false),
        "backspace" => (0x08, false),
        "insert" | "ins" => (0x2D, false),
        "delete" | "del" => (0x2E, false),
        "home" => (0x24, false),
        "end" => (0x23, false),
        "pageup" | "pgup" => (0x21, false),
        "pagedown" | "pgdn" => (0x22, false),
        "left" => (0x25, false),
        "up" => (0x26, false),
        "right" => (0x27, false),
        "down" => (0x28, false),
        "`" | "backquote" | "grave" => (0xC0, false),
        "-" | "minus" => (0xBD, false),
        "=" | "equal" => (0xBB, false),
        "[" => (0xDB, false),
        "]" => (0xDD, false),
        "\\" | "backslash" => (0xDC, false),
        ";" => (0xBA, false),
        "'" => (0xDE, false),
        "," => (0xBC, false),
        "." => (0xBE, false),
        "/" => (0xBF, false),
        _ => return None,
    };
    Some(mapped)
}

pub fn format_hotkey(spec: HotkeySpec) -> String {
    let mut parts = Vec::with_capacity(5);
    if (spec.modifiers & MOD_CONTROL) != 0 {
        parts.push("Ctrl".to_owned());
    }
    if (spec.modifiers & MOD_ALT) != 0 {
        parts.push("Alt".to_owned());
    }
    if (spec.modifiers & MOD_SHIFT) != 0 {
        parts.push("Shift".to_owned());
    }
    if (spec.modifiers & MOD_WIN) != 0 {
        parts.push("Win".to_owned());
    }
    parts.push(format_vk(spec.vk));
    parts.join("+")
}

fn format_vk(vk: u32) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x13 => "Pause".into(),
        0x2C => "PrintScreen".into(),
        0x91 => "ScrollLock".into(),
        0x20 => "Space".into(),
        0x09 => "Tab".into(),
        0x0D => "Enter".into(),
        0x1B => "Esc".into(),
        0x08 => "Backspace".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        0x21 => "PageUp".into(),
        0x22 => "PageDown".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0xC0 => "`".into(),
        0xBD => "-".into(),
        0xBB => "=".into(),
        0xDB => "[".into(),
        0xDD => "]".into(),
        0xDC => "\\".into(),
        0xBA => ";".into(),
        0xDE => "'".into(),
        0xBC => ",".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        _ => format!("0x{vk:X}"),
    }
}

pub fn format_gpui_keystroke(ks: &gpui::Keystroke) -> Option<String> {
    let key = ks.key.trim();
    if key.is_empty() {
        return None;
    }
    let lower = key.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "control" | "ctrl" | "alt" | "shift" | "platform" | "meta" | "super" | "win" | "fn"
    ) {
        return None;
    }
    let mut parts = Vec::with_capacity(5);
    if ks.modifiers.control {
        parts.push("Ctrl".to_owned());
    }
    if ks.modifiers.alt {
        parts.push("Alt".to_owned());
    }
    if ks.modifiers.shift {
        parts.push("Shift".to_owned());
    }
    if ks.modifiers.platform {
        parts.push("Win".to_owned());
    }
    let normalized = match lower.as_str() {
        " " | "space" => "Space".to_owned(),
        "escape" => "Esc".to_owned(),
        "return" => "Enter".to_owned(),
        "pageup" => "PageUp".to_owned(),
        "pagedown" => "PageDown".to_owned(),
        "printscreen" => "PrintScreen".to_owned(),
        "scrolllock" => "ScrollLock".to_owned(),
        "!" if ks.modifiers.shift => "1".to_owned(),
        "@" if ks.modifiers.shift => "2".to_owned(),
        "#" if ks.modifiers.shift => "3".to_owned(),
        "$" if ks.modifiers.shift => "4".to_owned(),
        "%" if ks.modifiers.shift => "5".to_owned(),
        "^" if ks.modifiers.shift => "6".to_owned(),
        "&" if ks.modifiers.shift => "7".to_owned(),
        "*" if ks.modifiers.shift => "8".to_owned(),
        "(" if ks.modifiers.shift => "9".to_owned(),
        ")" if ks.modifiers.shift => "0".to_owned(),
        "~" if ks.modifiers.shift => "`".to_owned(),
        "_" if ks.modifiers.shift => "-".to_owned(),
        "+" if ks.modifiers.shift => "=".to_owned(),
        "{" if ks.modifiers.shift => "[".to_owned(),
        "}" if ks.modifiers.shift => "]".to_owned(),
        "|" if ks.modifiers.shift => "\\".to_owned(),
        ":" if ks.modifiers.shift => ";".to_owned(),
        "\"" if ks.modifiers.shift => "'".to_owned(),
        "<" if ks.modifiers.shift => ",".to_owned(),
        ">" if ks.modifiers.shift => ".".to_owned(),
        "?" if ks.modifiers.shift => "/".to_owned(),
        _ if lower.len() == 1 && lower.as_bytes()[0].is_ascii_lowercase() => {
            lower.to_ascii_uppercase()
        }
        _ if lower
            .strip_prefix('f')
            .and_then(|s| s.parse::<u32>().ok())
            .is_some_and(|n| (1..=24).contains(&n)) =>
        {
            lower.to_ascii_uppercase()
        }
        _ => key.to_owned(),
    };
    parts.push(normalized);
    Some(parts.join("+"))
}

#[cfg(target_os = "windows")]
pub use win32::{GlobalHotkey, HotkeyCommand};

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::mpsc::sync_channel;
    use std::thread::{self, JoinHandle};

    use futures::channel::mpsc::UnboundedSender;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        HOT_KEY_MODIFIERS, RegisterHotKey, UnregisterHotKey,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA,
        GetMessageW, GetWindowLongPtrW, HWND_MESSAGE, MSG, PostMessageW, PostQuitMessage,
        RegisterClassW, SetWindowLongPtrW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE,
        WM_CLOSE, WM_DESTROY, WM_HOTKEY, WNDCLASSW,
    };
    use windows::core::PCWSTR;

    use super::{HotkeySpec, format_hotkey};

    const HOTKEY_ID: i32 = 1;
    const MOD_NOREPEAT: u32 = 0x4000;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HotkeyCommand {
        ToggleWindow,
    }

    pub struct GlobalHotkey {
        hwnd: AtomicIsize,
        join: Option<JoinHandle<()>>,
    }

    impl GlobalHotkey {
        pub fn spawn(
            spec: HotkeySpec,
            sender: UnboundedSender<HotkeyCommand>,
        ) -> Result<Self, String> {
            let (tx, rx) = sync_channel::<Result<isize, String>>(1);
            let join = thread::Builder::new()
                .name("iqpi-hotkey".into())
                .stack_size(128 * 1024)
                .spawn(move || run_loop(spec, sender, tx))
                .map_err(|e| e.to_string())?;
            match rx.recv() {
                Ok(Ok(hwnd_raw)) => Ok(Self {
                    hwnd: AtomicIsize::new(hwnd_raw),
                    join: Some(join),
                }),
                Ok(Err(err)) => {
                    let _ = join.join();
                    Err(err)
                }
                Err(err) => {
                    let _ = join.join();
                    Err(err.to_string())
                }
            }
        }
    }

    impl Drop for GlobalHotkey {
        fn drop(&mut self) {
            let raw = self.hwnd.swap(0, Ordering::SeqCst);
            if raw != 0 {
                let hwnd = HWND(raw as *mut c_void);
                // SAFETY: `hwnd` is this instance's message-only window owned by `join`.
                unsafe {
                    let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            if let Some(join) = self.join.take() {
                let _ = join.join();
            }
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn run_loop(
        spec: HotkeySpec,
        sender: UnboundedSender<HotkeyCommand>,
        ready_tx: std::sync::mpsc::SyncSender<Result<isize, String>>,
    ) {
        let class_name = wide("IqpiGlobalHotkeyWindow");
        // SAFETY: Dedicated OS thread managing one message-only HWND and one RegisterHotKey ID.
        unsafe {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(hotkey_wnd_proc),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
            let Ok(hwnd) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(class_name.as_ptr()),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            ) else {
                let _ = ready_tx.send(Err(t!("settings-hotkey-invalid")));
                return;
            };

            let sender_ptr = Box::into_raw(Box::new(sender));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, sender_ptr as isize);

            let mods = HOT_KEY_MODIFIERS(spec.modifiers | MOD_NOREPEAT);
            if RegisterHotKey(Some(hwnd), HOTKEY_ID, mods, spec.vk).is_err() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(hwnd);
                drop(Box::from_raw(sender_ptr));
                let _ = ready_tx.send(Err(t!(
                    "settings-hotkey-conflict",
                    key = format_hotkey(spec)
                )));
                return;
            }

            let _ = ready_tx.send(Ok(hwnd.0 as isize));

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(sender_ptr));
        }
    }

    unsafe extern "system" fn hotkey_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // SAFETY: `sender_ptr` lives until `GetMessageW` exits on the owning thread.
        unsafe {
            if msg == WM_HOTKEY && wparam.0 as i32 == HOTKEY_ID {
                let ptr =
                    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const UnboundedSender<HotkeyCommand>;
                if let Some(sender) = ptr.as_ref() {
                    let _ = sender.unbounded_send(HotkeyCommand::ToggleWindow);
                }
                return LRESULT(0);
            }
            match msg {
                WM_CLOSE => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_valid_hotkeys() {
        for (input, expected) in [
            ("f3", "F3"),
            ("Ctrl + x", "Ctrl+X"),
            ("ctrl+shift+alt+p", "Ctrl+Alt+Shift+P"),
            ("alt+space", "Alt+Space"),
            ("win+`", "Win+`"),
            ("PrintScreen", "PrintScreen"),
        ] {
            let spec = parse_hotkey(input).unwrap_or_else(|e| panic!("{input}: {e}"));
            assert_eq!(format_hotkey(spec), expected);
            assert_eq!(parse_hotkey(&format_hotkey(spec)).unwrap(), spec);
        }
    }

    #[test]
    fn normalizes_windows_shifted_symbol_keystrokes() {
        let mut ks = gpui::Keystroke::parse("ctrl-shift-!").unwrap();
        ks.key = "!".into();
        let formatted = format_gpui_keystroke(&ks).unwrap();
        assert_eq!(formatted, "Ctrl+Shift+1");
        let parsed = parse_hotkey(&formatted).unwrap();
        assert_eq!(format_hotkey(parsed), "Ctrl+Shift+1");

        // Unshifted symbols (e.g. non-US layouts or Numpad '*') are not rewritten to US digits.
        let mut unshifted = gpui::Keystroke::parse("ctrl-*").unwrap();
        unshifted.key = "*".into();
        assert_eq!(format_gpui_keystroke(&unshifted).as_deref(), Some("Ctrl+*"));
    }

    #[test]
    fn rejects_unmodified_typing_keys_and_garbage() {
        assert!(parse_hotkey("a").is_err());
        assert!(parse_hotkey("Shift+a").is_err());
        assert!(parse_hotkey("Ctrl").is_err());
        assert!(parse_hotkey("Ctrl+A+B").is_err());
        assert!(parse_hotkey("Ctrl+NopeKey").is_err());
        assert!(parse_hotkey("").is_err());
    }
}
