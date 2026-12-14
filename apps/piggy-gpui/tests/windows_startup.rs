//! Exercise the real, unfocused desktop window in native Windows CI.
#![cfg(windows)]

use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgn, PtInRegion};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

static UNDERLAY_LEFT: AtomicUsize = AtomicUsize::new(0);
static UNDERLAY_RIGHT: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn underlay_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => UNDERLAY_LEFT.fetch_add(1, Ordering::SeqCst),
        WM_RBUTTONDOWN => UNDERLAY_RIGHT.fetch_add(1, Ordering::SeqCst),
        _ => 0,
    };
    // SAFETY: The test window uses the system default processing for all messages.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

struct Underlay(HWND);

impl Underlay {
    fn new() -> Self {
        let class_name = w!("PiggyCrossProcessClickTarget");
        // SAFETY: The class callback is static and its name remains valid.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(underlay_proc),
                hInstance: GetModuleHandleW(null()),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&class);
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            let hwnd = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                class_name,
                w!("Piggy click-through regression target"),
                WS_POPUP | WS_VISIBLE,
                x,
                y,
                width,
                height,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(
                !hwnd.is_null(),
                "could not create isolated underlay test window"
            );
            Self(hwnd)
        }
    }

    fn place_below_topmost(&self) {
        // Keep the target above ordinary desktop windows but below the
        // product's topmost pet. Never activate it, even on the first click.
        // SAFETY: This test owns its window and does not change the topmost band.
        assert_ne!(
            unsafe {
                SetWindowPos(
                    self.0,
                    HWND_TOP,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                )
            },
            0
        );
    }

    fn pump(&self) {
        // SAFETY: This test owns the thread's window queue and MSG output.
        unsafe {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

impl Drop for Underlay {
    fn drop(&mut self) {
        // SAFETY: The isolated test window is owned by this process.
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

fn real_mouse(x: i32, y: i32, button_flags: u32) {
    let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) };
    let vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: ((x - vx) as i64 * 65535 / (vw - 1).max(1) as i64) as i32,
                dy: ((y - vy) as i64 * 65535 / (vh - 1).max(1) as i64) as i32,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE
                    | MOUSEEVENTF_ABSOLUTE
                    | MOUSEEVENTF_VIRTUALDESK
                    | button_flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    // SAFETY: INPUT is fully initialized and SendInput copies it synchronously.
    assert_eq!(
        unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) },
        1
    );
}

fn pump_for(underlay: &Underlay, duration: Duration) {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        underlay.pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    underlay.pump();
}

fn visible_windows_for(pid: u32) -> usize {
    let mut count = 0;
    let mut hwnd = null_mut();
    loop {
        // SAFETY: FindWindowExW walks top-level windows; PID output is writable.
        unsafe {
            hwnd = FindWindowExW(null_mut(), hwnd, null(), null());
            if hwnd.is_null() {
                break;
            }
            let mut owner = 0;
            GetWindowThreadProcessId(hwnd, &mut owner);
            if owner == pid && IsWindowVisible(hwnd) != 0 {
                count += 1;
            }
        }
    }
    count
}

fn system_region_matches(hwnd: HWND, transparent: (i32, i32), opaque: (i32, i32)) -> bool {
    // SAFETY: The region is locally owned and both points are window-local.
    unsafe {
        let region = CreateRectRgn(0, 0, 0, 0);
        if region.is_null() {
            return false;
        }
        let populated = GetWindowRgn(hwnd, region) != 0;
        let transparent_inside = PtInRegion(region, transparent.0, transparent.1) != 0;
        let opaque_inside = PtInRegion(region, opaque.0, opaque.1) != 0;
        DeleteObject(region);
        populated && !transparent_inside && opaque_inside
    }
}

fn window_at(x: i32, y: i32) -> HWND {
    // SAFETY: WindowFromPoint accepts a copied screen-space point.
    unsafe { WindowFromPoint(POINT { x, y }) }
}

fn cursor_at(point: (i32, i32)) -> bool {
    let mut cursor = POINT { x: 0, y: 0 };
    // SAFETY: GetCursorPos writes to the local POINT.
    (unsafe { GetCursorPos(&mut cursor) != 0 })
        && (cursor.x - point.0).abs() <= 2
        && (cursor.y - point.1).abs() <= 2
}

fn hosted_mouse_test_enabled() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v.eq_ignore_ascii_case("true"))
        && std::env::var("RUNNER_ENVIRONMENT").is_ok_and(|v| v == "github-hosted")
}

struct Pet(Child);

impl Drop for Pet {
    fn drop(&mut self) {
        // Only the isolated process started by this test, including any
        // startup dialog that would otherwise keep a failed CI run alive.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn pet_window(pid: u32) -> Option<HWND> {
    let mut hwnd = null_mut();
    loop {
        // SAFETY: Search top-level windows and check ownership before messaging.
        unsafe {
            hwnd = FindWindowExW(null_mut(), hwnd, null(), w!("桌面小猪"));
            if hwnd.is_null() {
                return None;
            }
            let mut owner = 0;
            GetWindowThreadProcessId(hwnd, &mut owner);
            if owner == pid && IsWindowVisible(hwnd) != 0 {
                return Some(hwnd);
            }
        }
    }
}

fn hit(hwnd: HWND, x: i32, y: i32) -> i32 {
    let point = ((y as u16 as isize) << 16) | (x as u16 as isize);
    let mut result = 0;
    // SAFETY: WM_NCHITTEST uses packed screen coordinates and no pointers.
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_NCHITTEST,
            0,
            point,
            SMTO_ABORTIFHUNG,
            5000,
            &mut result,
        )
    };
    assert_ne!(sent, 0, "pet window did not respond");
    result as i32
}

#[test]
fn fresh_pet_presents_without_focus_and_has_transparent_margins() {
    for layered in [false, true] {
        let save = tempfile::tempdir().unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_piggy"));
        command
            .args(["--pet-only", "--save-dir"])
            .arg(save.path())
            .env_remove("GPUI_FORCE_WARP")
            .env_remove("GPUI_DISABLE_DIRECT_COMPOSITION");
        if layered {
            command
                .env("GPUI_FORCE_WARP", "1")
                .env("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
        }
        let mut pet = Pet(command.spawn().unwrap());
        let deadline = Instant::now() + Duration::from_secs(45);
        let hwnd = loop {
            let log =
                std::fs::read_to_string(save.path().join("piggy-startup.log")).unwrap_or_default();
            if log.contains("Presented first frame")
                && let Some(hwnd) = pet_window(pet.0.id())
            {
                assert!(
                    !log.contains("Presented first frame (0 primitives)"),
                    "{log}"
                );
                break hwnd;
            }
            assert!(
                pet.0.try_wait().unwrap().is_none() && Instant::now() < deadline,
                "No visible first frame (layered={layered}). {log}"
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        let mut rect = RECT::default();
        // SAFETY: The window belongs to our child. Each output structure is writable.
        unsafe {
            let mut gui = GUITHREADINFO {
                cbSize: size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            let thread = GetWindowThreadProcessId(hwnd, null_mut());
            assert_ne!(GetGUIThreadInfo(thread, &mut gui), 0);
            assert_ne!(gui.hwndActive, hwnd);
            assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if layered {
                assert_ne!(style & WS_EX_LAYERED, 0);
                assert_eq!(style & WS_EX_NOREDIRECTIONBITMAP, 0);
            }
        }
        assert!(
            rect.left >= 0 && rect.top >= 0 && rect.right > rect.left && rect.bottom > rect.top
        );
        assert_eq!(hit(hwnd, rect.left + 1, rect.top + 1), HTTRANSPARENT);
        let center = (rect.left + rect.right) / 2;
        let height = rect.bottom - rect.top;
        assert!((4..=6).any(|n| hit(hwnd, center, rect.top + height * n / 10) == HTCLIENT as i32));
        // SAFETY: Close only the test window. The guard handles failures/timeouts.
        unsafe {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(exit) = pet.0.try_wait().unwrap() {
                assert!(exit.success(), "pet exited with {exit}");
                break;
            }
            assert!(Instant::now() < deadline, "pet failed to close");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    if hosted_mouse_test_enabled() {
        eprintln!(
            "running real Win32 SendInput cross-process click-through regression (github-hosted runner)"
        );
        fresh_pet_uses_system_mouse_hit_testing_across_processes();
    } else {
        eprintln!("skipping desktop mouse regression outside github-hosted Actions");
    }
}

fn fresh_pet_uses_system_mouse_hit_testing_across_processes() {
    let underlay = Underlay::new();
    UNDERLAY_LEFT.store(0, Ordering::SeqCst);
    UNDERLAY_RIGHT.store(0, Ordering::SeqCst);
    let save = tempfile::tempdir().unwrap();
    // Seed a complete, already-hatched resident. A first-run save intentionally
    // displays a cardboard box and has no body drag/right-click target.
    let mut fixture = piggy_core::save::SaveStore::first_run_save().unwrap();
    fixture.pig["hatched"] = serde_json::json!(true);
    fixture.pig["stage"] = serde_json::json!("piglet");
    fixture.pig["onboardingDone"] = serde_json::json!(true);
    let store = piggy_core::save::SaveStore::new(save.path());
    store.write_native(&fixture).unwrap();
    let mut pet = Pet(Command::new(env!("CARGO_BIN_EXE_piggy"))
        .arg("--save-dir")
        .arg(save.path())
        .spawn()
        .unwrap());
    let deadline = Instant::now() + Duration::from_secs(45);
    let hwnd = loop {
        let log =
            std::fs::read_to_string(save.path().join("piggy-startup.log")).unwrap_or_default();
        if log.contains("Presented first frame")
            && let Some(hwnd) = pet_window(pet.0.id())
        {
            break hwnd;
        }
        assert!(
            pet.0.try_wait().unwrap().is_none() && Instant::now() < deadline,
            "pet did not start: {log}"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    underlay.place_below_topmost();
    let mut rect = RECT::default();
    // SAFETY: The HWND belongs to the isolated child process.
    assert_ne!(unsafe { GetWindowRect(hwnd, &mut rect) }, 0);
    assert!(rect.right - rect.left > 4 && rect.bottom - rect.top > 4);
    // SAFETY: Read-only style query on the isolated child's pet HWND.
    let style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 };
    assert_ne!(style & WS_EX_TOPMOST, 0, "seeded pet window is not topmost");
    eprintln!(
        "hatched topmost pet hwnd={hwnd:p} rect=({}, {}, {}, {}) underlay={:p}",
        rect.left, rect.top, rect.right, rect.bottom, underlay.0
    );

    // The alpha mask leaves this corner outside the visible pet. A real
    // system mouse click must land on the test process's window underneath.
    let left_before = UNDERLAY_LEFT.load(Ordering::SeqCst);
    real_mouse(rect.left + 1, rect.top + 1, 0);
    pump_for(&underlay, Duration::from_millis(100));
    assert!(
        cursor_at((rect.left + 1, rect.top + 1)),
        "system cursor did not reach blank corner"
    );
    assert_eq!(
        window_at(rect.left + 1, rect.top + 1),
        underlay.0,
        "blank corner is covered by another HWND instead of the test underlay"
    );
    real_mouse(rect.left + 1, rect.top + 1, MOUSEEVENTF_LEFTDOWN);
    pump_for(&underlay, Duration::from_millis(100));
    real_mouse(rect.left + 1, rect.top + 1, MOUSEEVENTF_LEFTUP);
    pump_for(&underlay, Duration::from_millis(150));
    assert_eq!(
        UNDERLAY_LEFT.load(Ordering::SeqCst),
        left_before + 1,
        "transparent corner did not click through to the other process"
    );

    // The pig's center must intercept the click instead of forwarding it.
    let left_before = UNDERLAY_LEFT.load(Ordering::SeqCst);
    let center_x = (rect.left + rect.right) / 2;
    let body = (
        center_x,
        (48..=62)
            .map(|percent| rect.top + (rect.bottom - rect.top) * percent / 100)
            .find(|y| hit(hwnd, center_x, *y) == HTCLIENT as i32)
            .expect("no visible pig hit point near its body center"),
    );
    let transparent_local = (1, 1);
    let opaque_local = (body.0 - rect.left, body.1 - rect.top);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !system_region_matches(hwnd, transparent_local, opaque_local) && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(
        system_region_matches(hwnd, transparent_local, opaque_local),
        "native window region did not match the transparent corner and pig body"
    );
    let body_window = window_at(body.0, body.1);
    assert_eq!(
        body_window, hwnd,
        "pig body hit unexpected HWND {body_window:p}; target={hwnd:p} point={body:?}"
    );
    eprintln!(
        "verified pig body hit hwnd={body_window:p} point={body:?}, region transparent={transparent_local:?} opaque={opaque_local:?}"
    );
    real_mouse(body.0, body.1, 0);
    pump_for(&underlay, Duration::from_millis(100));
    assert!(
        cursor_at(body),
        "system cursor did not reach verified pig body point {body:?}"
    );
    assert_eq!(
        window_at(body.0, body.1),
        hwnd,
        "body HWND changed before click at {body:?}"
    );
    real_mouse(body.0, body.1, MOUSEEVENTF_LEFTDOWN);
    pump_for(&underlay, Duration::from_millis(100));
    real_mouse(body.0, body.1, MOUSEEVENTF_LEFTUP);
    pump_for(&underlay, Duration::from_millis(150));
    assert_eq!(
        UNDERLAY_LEFT.load(Ordering::SeqCst),
        left_before,
        "pig body click leaked to the underlying process"
    );

    // Drag from the same visible body point; the pet HWND must follow the real
    // pointer movement and the release must end the drag.
    let old_position = (rect.left, rect.top);
    let midpoint = (
        unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) }
            + unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) } / 2,
        unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) }
            + unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) } / 2,
    );
    let drag = (
        if body.0 > midpoint.0 { -45 } else { 45 },
        if body.1 > midpoint.1 { -35 } else { 35 },
    );
    real_mouse(body.0, body.1, 0);
    pump_for(&underlay, Duration::from_millis(100));
    assert!(
        cursor_at(body),
        "system cursor did not reach drag start {body:?}"
    );
    assert_eq!(
        window_at(body.0, body.1),
        hwnd,
        "drag did not start over pet HWND at {body:?}"
    );
    real_mouse(body.0, body.1, MOUSEEVENTF_LEFTDOWN);
    pump_for(&underlay, Duration::from_millis(100));
    for step in 1..=5 {
        real_mouse(body.0 + drag.0 * step / 5, body.1 + drag.1 * step / 5, 0);
        pump_for(&underlay, Duration::from_millis(50));
    }
    real_mouse(body.0 + drag.0, body.1 + drag.1, MOUSEEVENTF_LEFTUP);
    pump_for(&underlay, Duration::from_millis(100));
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut moved = false;
    while Instant::now() < deadline {
        pump_for(&underlay, Duration::from_millis(50));
        let mut current = RECT::default();
        // SAFETY: The child remains under its guard during the bounded poll.
        if unsafe { GetWindowRect(hwnd, &mut current) } != 0
            && (current.left - old_position.0).abs() >= 20
            && (current.top - old_position.1).abs() >= 15
        {
            moved = true;
            break;
        }
    }
    assert!(moved, "left-drag did not move the pet window");

    // Right-click remains bound to the pet and opens its panel.
    let old_windows = visible_windows_for(pet.0.id());
    let mut screen = POINT { x: 0, y: 0 };
    let mut moved_rect = RECT::default();
    // SAFETY: Both output structures are writable and the child is still alive.
    assert_ne!(unsafe { GetCursorPos(&mut screen) }, 0);
    assert_ne!(unsafe { GetWindowRect(hwnd, &mut moved_rect) }, 0);
    let right_point = (screen.x, screen.y);
    assert_eq!(hit(hwnd, right_point.0, right_point.1), HTCLIENT as i32);
    assert_eq!(
        window_at(right_point.0, right_point.1),
        hwnd,
        "right-click point is no longer over the moved pet HWND: point={right_point:?}"
    );
    let right_local = (
        right_point.0 - moved_rect.left,
        right_point.1 - moved_rect.top,
    );
    assert!(
        system_region_matches(hwnd, transparent_local, right_local),
        "moved pet region does not contain the actual cursor point {right_point:?} local={right_local:?}"
    );
    eprintln!(
        "right-click after drag cursor={right_point:?} moved_rect=({}, {}, {}, {})",
        moved_rect.left, moved_rect.top, moved_rect.right, moved_rect.bottom
    );
    real_mouse(right_point.0, right_point.1, MOUSEEVENTF_RIGHTDOWN);
    pump_for(&underlay, Duration::from_millis(100));
    real_mouse(right_point.0, right_point.1, MOUSEEVENTF_RIGHTUP);
    let deadline = Instant::now() + Duration::from_secs(8);
    while visible_windows_for(pet.0.id()) <= old_windows && Instant::now() < deadline {
        pump_for(&underlay, Duration::from_millis(50));
    }
    assert!(
        visible_windows_for(pet.0.id()) > old_windows,
        "right-click did not open the pet panel"
    );
    assert_eq!(
        UNDERLAY_RIGHT.load(Ordering::SeqCst),
        0,
        "right-click leaked through the pig body"
    );
}
