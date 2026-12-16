//! [INPUT]: 主窗口 Win32 句柄、模块句柄、动态托盘菜单文案与命令通道。
//! [OUTPUT]: 在 Windows 任务栏通知区创建原生金箔小图标，支持隐藏顶层消息窗重建、动态文案、左键唤起与右键菜单。
//! [POS]: 仅 Windows 编译运行；独立隐藏顶层窗线程零轮询，提供启动同步握手与安全销毁。
//! [PROTOCOL]: Update this header on change, then check AGENTS.md

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use futures::channel::mpsc::UnboundedSender;
use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NIN_BALLOONUSERCLICK, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GWLP_HINSTANCE, GWLP_USERDATA, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowLongPtrW, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, IsIconic, IsWindowVisible,
    LR_DEFAULTSIZE, LR_SHARED, LoadImageW, MF_SEPARATOR, MF_STRING, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SM_CXICON, SM_CXSMICON, SM_CYICON,
    SM_CYSMICON, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenu, TranslateMessage, WM_APP, WM_CANCELMODE,
    WM_CLOSE, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WM_SETICON,
    WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::PCWSTR;

const WM_TRAY: u32 = WM_APP + 0x41;
const TRAY_ID: u32 = 1;
const CMD_TOGGLE: usize = 1001;
const CMD_QUIT: usize = 1002;
const CMD_NEW_CHAT: usize = 1003;
const CMD_SETTINGS: usize = 1004;

static TRAY_ACTIVE: AtomicBool = AtomicBool::new(false);
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn is_running() -> bool {
    TRAY_ACTIVE.load(Ordering::SeqCst)
}

/// 将 UTF-8 字符串按 UTF-16 码元安全截断写入固定长零结尾缓冲区（不会截断代理对）。
fn copy_wide_truncated<const N: usize>(text: &str) -> [u16; N] {
    let mut out = [0u16; N];
    if N == 0 {
        return out;
    }
    let limit = N - 1;
    let mut idx = 0;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if idx + len > limit {
            break;
        }
        let mut buf = [0u16; 2];
        for unit in ch.encode_utf16(&mut buf) {
            out[idx] = *unit;
            idx += 1;
        }
    }
    out
}

/// 通过 Windows 系统托盘气球通知提示后台任务完成/出错/需要审批。
pub fn show_balloon(title: &str, body: &str, warning: bool) -> bool {
    let raw = TRAY_HWND.load(Ordering::SeqCst);
    if raw == 0 || !TRAY_ACTIVE.load(Ordering::SeqCst) {
        return false;
    }
    let hwnd = HWND(raw as *mut c_void);
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_INFO,
        szInfoTitle: copy_wide_truncated::<64>(title),
        szInfo: copy_wide_truncated::<256>(body),
        dwInfoFlags: if warning { NIIF_WARNING } else { NIIF_INFO },
        ..Default::default()
    };
    // SAFETY: `hwnd` is our active tray notification window registered under `TRAY_ID`.
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() }
}

#[derive(Clone, Copy, Debug)]
pub struct TrayTarget {
    main_hwnd: isize,
    hinstance: isize,
}

impl TrayTarget {
    pub fn from_window(window: &Window) -> Option<Self> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return None;
        };
        let hwnd_raw = win32.hwnd.get();
        let hwnd = HWND(hwnd_raw as *mut c_void);
        // `gpui-0.2.2` leaves `Win32WindowHandle::hinstance` as `None`; resolve the
        // real HINSTANCE from HWND so LoadImageW loads resource #1 (gold-leaf .ico).
        let hinstance_raw = win32
            .hinstance
            .map(|h| h.get())
            .filter(|&h| h != 0)
            .unwrap_or_else(|| unsafe { GetWindowLongPtrW(hwnd, GWLP_HINSTANCE) });
        if hinstance_raw != 0 {
            let hinst = HINSTANCE(hinstance_raw as *mut c_void);
            unsafe {
                let small = load_app_icon(hinst, true);
                if !small.is_invalid() {
                    let _ = SendMessageW(
                        hwnd,
                        WM_SETICON,
                        Some(WPARAM(ICON_SMALL as usize)),
                        Some(LPARAM(small.0 as isize)),
                    );
                }
                let big = load_app_icon(hinst, false);
                if !big.is_invalid() {
                    let _ = SendMessageW(
                        hwnd,
                        WM_SETICON,
                        Some(WPARAM(ICON_BIG as usize)),
                        Some(LPARAM(big.0 as isize)),
                    );
                }
            }
        }
        Some(Self {
            main_hwnd: hwnd_raw,
            hinstance: hinstance_raw,
        })
    }
}

/// Resource ID 1 is the multi-DPI gold-leaf icon embedded by `build.rs` (`MAKEINTRESOURCEW(1)`).
unsafe fn load_app_icon(hinstance: HINSTANCE, small: bool) -> HICON {
    let (cx, cy) = unsafe {
        if small {
            (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON))
        } else {
            (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON))
        }
    };
    let sized = unsafe {
        LoadImageW(
            Some(hinstance),
            PCWSTR(std::ptr::without_provenance::<u16>(1)),
            IMAGE_ICON,
            cx,
            cy,
            LR_SHARED,
        )
    };
    if let Ok(handle) = sized {
        return HICON(handle.0);
    }
    unsafe {
        LoadImageW(
            Some(hinstance),
            PCWSTR(std::ptr::without_provenance::<u16>(1)),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )
    }
    .map(|handle| HICON(handle.0))
    .unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    Show,
    ToggleVisible,
    NewChat,
    OpenSettings,
    Quit,
}

#[derive(Clone)]
pub struct TrayLabels {
    pub show: String,
    pub hide: String,
    pub new_chat: String,
    pub settings: String,
    pub quit: String,
}

struct TrayState {
    main_hwnd: HWND,
    icon: HICON,
    taskbar_created: u32,
    labels: Arc<Mutex<TrayLabels>>,
    sender: UnboundedSender<TrayCommand>,
}

pub struct TrayIcon {
    tray_hwnd: Arc<AtomicIsize>,
    labels: Arc<Mutex<TrayLabels>>,
    join: Option<JoinHandle<()>>,
}

impl TrayIcon {
    /// 绑定主窗口句柄并在后台隐藏顶层窗线程中注册 Windows 任务栏托盘小图标。
    pub fn spawn(
        target: TrayTarget,
        labels: TrayLabels,
        sender: UnboundedSender<TrayCommand>,
    ) -> Option<Self> {
        let tray_hwnd = Arc::new(AtomicIsize::new(0));
        let tray_hwnd_thread = Arc::clone(&tray_hwnd);
        let shared_labels = Arc::new(Mutex::new(labels));
        let thread_labels = Arc::clone(&shared_labels);
        let (ready_tx, ready_rx) = sync_channel::<Option<isize>>(1);

        let join = thread::Builder::new()
            .name("iqpi-tray".into())
            .stack_size(128 * 1024)
            .spawn(move || {
                run_tray_loop(
                    target.main_hwnd,
                    target.hinstance,
                    thread_labels,
                    sender,
                    tray_hwnd_thread,
                    ready_tx,
                );
            })
            .ok()?;

        if ready_rx.recv().ok().flatten().is_none() {
            let _ = join.join();
            return None;
        }

        Some(Self {
            tray_hwnd,
            labels: shared_labels,
            join: Some(join),
        })
    }

    /// 运行期切换界面语言时热更新托盘右键菜单文案。
    pub fn set_labels(&self, labels: TrayLabels) {
        if let Ok(mut guard) = self.labels.lock() {
            *guard = labels;
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        let raw = self.tray_hwnd.swap(0, Ordering::SeqCst);
        TRAY_HWND.store(0, Ordering::SeqCst);
        TRAY_ACTIVE.store(false, Ordering::SeqCst);
        if raw != 0 {
            let hwnd = HWND(raw as *mut c_void);
            // SAFETY: `hwnd` is our own hidden top-level window; posting WM_CANCELMODE first
            // closes any active TrackPopupMenu so WM_CLOSE exits the loop without deadlocking.
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CANCELMODE, WPARAM(0), LPARAM(0));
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

fn notify_data(hwnd: HWND, icon: HICON) -> NOTIFYICONDATAW {
    let mut tip = [0u16; 128];
    for (slot, unit) in tip.iter_mut().zip("iqpi".encode_utf16()) {
        *slot = unit;
    }
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: icon,
        szTip: tip,
        ..Default::default()
    }
}

fn run_tray_loop(
    main_hwnd_raw: isize,
    hinstance_raw: isize,
    labels: Arc<Mutex<TrayLabels>>,
    sender: UnboundedSender<TrayCommand>,
    tray_hwnd_slot: Arc<AtomicIsize>,
    ready_tx: std::sync::mpsc::SyncSender<Option<isize>>,
) {
    let main_hwnd = HWND(main_hwnd_raw as *mut c_void);
    let hinstance_raw = if hinstance_raw != 0 {
        hinstance_raw
    } else {
        unsafe { GetWindowLongPtrW(main_hwnd, GWLP_HINSTANCE) }
    };
    let hinstance = HINSTANCE(hinstance_raw as *mut c_void);
    let class_name = wide("IqpiTrayMessageWindow");

    // SAFETY: Standard Win32 hidden top-level window and Shell_NotifyIconW lifecycle,
    // entirely confined to this dedicated OS thread. Top-level WS_POPUP (not HWND_MESSAGE)
    // is required so Explorer's TaskbarCreated broadcast and SetForegroundWindow work.
    unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinstance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(class_name.as_ptr()),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance),
            None,
        ) else {
            let _ = ready_tx.send(None);
            return;
        };

        let icon = load_app_icon(hinstance, true);

        let taskbar_msg = wide("TaskbarCreated");
        let taskbar_created = RegisterWindowMessageW(PCWSTR(taskbar_msg.as_ptr()));
        let state = Box::new(TrayState {
            main_hwnd,
            icon,
            taskbar_created,
            labels,
            sender,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        let nid = notify_data(hwnd, icon);
        if !Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
            drop(Box::from_raw(state_ptr));
            let _ = ready_tx.send(None);
            return;
        }

        tray_hwnd_slot.store(hwnd.0 as isize, Ordering::SeqCst);
        TRAY_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
        TRAY_ACTIVE.store(true, Ordering::SeqCst);
        let _ = ready_tx.send(Some(hwnd.0 as isize));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        TRAY_ACTIVE.store(false, Ordering::SeqCst);
        TRAY_HWND.store(0, Ordering::SeqCst);
        tray_hwnd_slot.store(0, Ordering::SeqCst);
        let nid = notify_data(hwnd, icon);
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(state_ptr));
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `state_ptr` is initialized before `GetMessageW` and freed only after it returns.
    unsafe {
        let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
        if let Some(state) = state_ptr.as_ref() {
            if msg == state.taskbar_created && state.taskbar_created != 0 {
                let nid = notify_data(hwnd, state.icon);
                let _ = Shell_NotifyIconW(NIM_ADD, &nid);
                return LRESULT(0);
            }
            if msg == WM_TRAY {
                let event = (lparam.0 & 0xFFFF) as u32;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK | NIN_BALLOONUSERCLICK => {
                        let _ = state.sender.unbounded_send(TrayCommand::Show);
                    }
                    WM_RBUTTONUP => show_context_menu(hwnd, state),
                    _ => {}
                }
                return LRESULT(0);
            }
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

unsafe fn show_context_menu(hwnd: HWND, state: &TrayState) {
    // SAFETY: Standard Win32 popup menu created and destroyed on the tray thread.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let labels = state
            .labels
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone());
        let visible =
            IsWindowVisible(state.main_hwnd).as_bool() && !IsIconic(state.main_hwnd).as_bool();
        let toggle_label = wide(if visible { &labels.hide } else { &labels.show });
        let new_chat_label = wide(&labels.new_chat);
        let settings_label = wide(&labels.settings);
        let quit_label = wide(&labels.quit);
        let _ = AppendMenuW(menu, MF_STRING, CMD_TOGGLE, PCWSTR(toggle_label.as_ptr()));
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_NEW_CHAT,
            PCWSTR(new_chat_label.as_ptr()),
        );
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            CMD_SETTINGS,
            PCWSTR(settings_label.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, PCWSTR(quit_label.as_ptr()));

        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        // SetForegroundWindow before TrackPopupMenu ensures clicking outside dismisses the menu.
        let _ = SetForegroundWindow(hwnd);
        let picked = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            cursor.x,
            cursor.y,
            None,
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match picked.0 as usize {
            CMD_TOGGLE => {
                let _ = state.sender.unbounded_send(TrayCommand::ToggleVisible);
            }
            CMD_NEW_CHAT => {
                let _ = state.sender.unbounded_send(TrayCommand::NewChat);
            }
            CMD_SETTINGS => {
                let _ = state.sender.unbounded_send(TrayCommand::OpenSettings);
            }
            CMD_QUIT => {
                let _ = state.sender.unbounded_send(TrayCommand::Quit);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_truncation_keeps_nul_and_never_splits_surrogates() {
        // 4 emoji characters = 8 UTF-16 code units; N=6 leaves space for 5 code units -> 2 emoji (4 units) + NUL.
        let wide_emoji = copy_wide_truncated::<6>("🎉🎉🎉🎉");
        assert_eq!(wide_emoji[4], 0);
        assert_eq!(wide_emoji[5], 0);
        let decoded = String::from_utf16(&wide_emoji[..4]).unwrap();
        assert_eq!(decoded, "🎉🎉");
    }
}
