//! Exercise the real, unfocused desktop window in native Windows CI.
#![cfg(windows)]

use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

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
}
