//! Shell notifications have their own message loop. Only the GPUI thread
//! consumes actions, so Explorer callbacks never borrow the app or a window.
use super::TrayAction;
use std::{
    ptr::null_mut,
    sync::{
        Mutex,
        atomic::{AtomicPtr, AtomicU32, Ordering},
    },
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

const CALLBACK: u32 = WM_APP + 1;
static WINDOW: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static ACTIONS: Mutex<Vec<TrayAction>> = Mutex::new(Vec::new());
static TOOLTIP: Mutex<String> = Mutex::new(String::new());

pub fn queue_action(action: TrayAction) {
    if let Ok(mut actions) = ACTIONS.lock() {
        actions.push(action);
    }
}

pub fn take_actions() -> Vec<TrayAction> {
    ACTIONS
        .lock()
        .map(|mut actions| std::mem::take(&mut *actions))
        .unwrap_or_default()
}

fn wide<const N: usize>(text: &str) -> [u16; N] {
    let mut out = [0; N];
    let mut index = 0;
    for c in text.chars() {
        if index + c.len_utf16() >= N {
            break;
        }
        index += c.encode_utf16(&mut out[index..]).len();
    }
    out
}

fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

fn add(hwnd: HWND) {
    let png = include_bytes!("../../../../assets/pig.png");
    let mut icon = data(hwnd);
    icon.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    icon.uCallbackMessage = CALLBACK;
    icon.szTip = TOOLTIP
        .lock()
        .ok()
        .filter(|s| !s.is_empty())
        .map_or_else(|| wide("Piggy"), |s| wide(&s));
    // SAFETY: The PNG is embedded, and Shell_NotifyIconW copies the icon.
    unsafe {
        icon.hIcon =
            CreateIconFromResourceEx(png.as_ptr(), png.len() as u32, 1, 0x30000, 32, 32, 0);
        let owned = !icon.hIcon.is_null();
        if !owned {
            icon.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        Shell_NotifyIconW(NIM_ADD, &icon);
        if owned {
            DestroyIcon(icon.hIcon);
        }
    }
}

pub fn set_tooltip(text: &str) {
    if let Ok(mut previous) = TOOLTIP.lock() {
        if *previous == text {
            return;
        }
        text.clone_into(&mut previous);
    }
    let hwnd = WINDOW.load(Ordering::Acquire);
    if !hwnd.is_null() {
        let mut icon = data(hwnd);
        icon.uFlags = NIF_TIP;
        icon.szTip = wide(text);
        // SAFETY: Shell identifies the tray entry by HWND and uID.
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &icon);
        }
    }
}

pub fn notify(summary: &str, body: &str) -> Result<(), String> {
    let hwnd = WINDOW.load(Ordering::Acquire);
    let mut icon = data(hwnd);
    icon.uFlags = NIF_INFO;
    icon.szInfoTitle = wide(summary);
    icon.szInfo = wide(body);
    icon.dwInfoFlags = NIIF_INFO | NIIF_RESPECT_QUIET_TIME;
    // SAFETY: All strings are bounded and NUL-terminated.
    if !hwnd.is_null() && unsafe { Shell_NotifyIconW(NIM_MODIFY, &icon) } != 0 {
        Ok(())
    } else {
        Err("Windows 通知区域不可用".into())
    }
}

fn menu(hwnd: HWND) {
    // SAFETY: This menu exists only for this callback on the tray thread.
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, MF_STRING, 1, w!("显示面板"));
        AppendMenuW(menu, MF_STRING, 2, w!("隐藏面板"));
        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(menu, MF_STRING, 3, w!("退出"));
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        SetForegroundWindow(hwnd);
        let selected = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hwnd,
            null_mut(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match selected {
            1 => crate::platform::request_tray(TrayAction::Show),
            2 => crate::platform::request_tray(TrayAction::Hide),
            3 => crate::platform::request_tray(TrayAction::Quit),
            _ => (),
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        CALLBACK => match l as u32 {
            WM_LBUTTONUP | NIN_BALLOONUSERCLICK => crate::platform::request_tray(TrayAction::Show),
            WM_RBUTTONUP => menu(hwnd),
            _ => (),
        },
        WM_DESTROY => {
            WINDOW.store(null_mut(), Ordering::Release);
            // SAFETY: The owner window is on this thread and being destroyed.
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &data(hwnd));
                PostQuitMessage(0);
            }
        }
        id if id != 0 && id == TASKBAR_CREATED.load(Ordering::Relaxed) => add(hwnd),
        // SAFETY: Forward unhandled messages and their original arguments.
        _ => return unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
    0
}

pub fn shutdown() {
    let hwnd = WINDOW.swap(null_mut(), Ordering::AcqRel);
    if !hwnd.is_null() {
        // SAFETY: Delete synchronously before GPUI exits the process.
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &data(hwnd));
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
}

pub fn spawn() {
    // SAFETY: The hidden top-level window and message loop share a thread.
    // A message-only window would miss the Explorer restart broadcast.
    std::thread::spawn(|| unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: GetModuleHandleW(null_mut()),
            lpszClassName: w!("PiggyTrayWindow"),
            ..Default::default()
        };
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        if RegisterClassW(&class) == 0 {
            return;
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.lpszClassName,
            w!("Piggy"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        add(hwnd);
        WINDOW.store(hwnd, Ordering::Release);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

#[cfg(test)]
#[test]
fn tooltips_truncate_on_character_boundaries() {
    assert_eq!(wide::<3>("猪🐷"), [0x732a, 0, 0]);
    assert_eq!(wide::<4>("猪🐷A")[3], 0);
}
