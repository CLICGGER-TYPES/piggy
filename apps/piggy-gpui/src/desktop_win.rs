//! GPUI owns the HWND. All geometry below is in physical desktop pixels.
use crate::desktop_placement::{GAP, Rect, ScreenAnchor};
use crate::desktop_shape::{Rectangle, ShapeSprite, rounded_rows};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::*,
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON},
        WindowsAndMessaging::*,
    },
};

fn hwnd(window: &gpui::Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
        _ => None,
    }
}

// No tray exists yet if opening the requested profile failed.
pub(crate) fn startup_error(message: &str) {
    let text: Vec<_> = message.encode_utf16().chain([0]).collect();
    // SAFETY: Both strings are NUL-terminated for the duration of the dialog.
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            windows_sys::core::w!("Piggy"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

pub(crate) fn show(window: &gpui::Window, visible: bool) {
    if let Some(hwnd) = hwnd(window) {
        // SAFETY: GPUI still owns this window on the current UI thread.
        unsafe {
            ShowWindowAsync(hwnd, if visible { SW_SHOW } else { SW_HIDE });
        }
    }
}

fn work_area(x: i32, y: i32) -> Rect {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut area = RECT::default();
    // SAFETY: Both API output buffers are initialized and valid for the call.
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            area = info.rcWork;
        } else if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) == 0 {
            area.right = GetSystemMetrics(SM_CXSCREEN);
            area.bottom = GetSystemMetrics(SM_CYSCREEN);
        }
    }
    Rect {
        x: area.left,
        y: area.top,
        width: area.right - area.left,
        height: area.bottom - area.top,
    }
}

pub(crate) struct NativeWindow {
    hwnd: HWND,
    executor: gpui::ForegroundExecutor,
    scale: f32,
    above: Option<bool>,
    shape: Vec<Rectangle>,
}

impl NativeWindow {
    pub(crate) fn new(window: &gpui::Window, cx: &gpui::App) -> Option<Self> {
        // WindowKind::PopUp makes GPUI create the pet as WS_EX_TOOLWINDOW
        // before showing it. Never look up a window by a user-visible title.
        Some(Self {
            hwnd: hwnd(window)?,
            executor: cx.foreground_executor().clone(),
            scale: window.platform_scale_factor(),
            above: None,
            shape: Vec::new(),
        })
    }

    pub(crate) fn update_scale(&mut self, window: &gpui::Window) -> bool {
        let new = window.platform_scale_factor();
        std::mem::replace(&mut self.scale, new) != new
    }

    pub(crate) fn sync_level(&mut self, on: bool) {
        if self.above != Some(on) && self.set_keep_above(on) {
            self.above = Some(on);
        }
    }

    fn set_keep_above(&self, on: bool) -> bool {
        // SAFETY: Only the z-order changes. Never steal focus while animating.
        unsafe {
            SetWindowPos(
                self.hwnd,
                if on { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            ) != 0
        }
    }

    pub(crate) fn pixels(&self, value: f32) -> i32 {
        (value * self.scale).round() as i32
    }

    pub(crate) fn screen_anchor(
        &self,
        (ox, oy): (i32, i32),
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> ScreenAnchor {
        let pet = Rect {
            x: ox + self.pixels(x),
            y: oy + self.pixels(y),
            width: self.pixels(width),
            height: self.pixels(height),
        };
        ScreenAnchor {
            pet,
            gap: self.pixels(GAP),
            work_area: work_area(pet.x + pet.width / 2, pet.y + pet.height / 2),
        }
    }

    pub(crate) fn pointer(&self) -> Option<(i32, i32)> {
        let mut p = POINT::default();
        // SAFETY: p is a writable POINT.
        (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
    }

    pub(crate) fn drag_released(&self) -> bool {
        // SAFETY: VK_LBUTTON is a valid virtual-key code.
        unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) >= 0 }
    }

    pub(crate) fn origin(&self) -> Option<(i32, i32)> {
        let mut rect = RECT::default();
        // SAFETY: The handle belongs to the pet and rect is writable.
        (unsafe { GetWindowRect(self.hwnd, &mut rect) } != 0).then_some((rect.left, rect.top))
    }

    pub(crate) fn toward_center(&self, x: i32, width: f32) -> f32 {
        let center = x + self.pixels(width) / 2;
        let area = work_area(center, self.origin().map_or(0, |p| p.1));
        if center > area.x + area.width / 2 {
            -1.
        } else {
            1.
        }
    }

    pub(crate) fn move_to(&self, x: i32, y: i32, width: f32, height: f32) -> (i32, i32) {
        let (w, h) = (self.pixels(width), self.pixels(height));
        let area = work_area(x.saturating_add(w / 2), y.saturating_add(h / 2));
        let x = x.clamp(area.x, area.x + (area.width - w).max(0));
        let y = y.clamp(area.y, area.y + (area.height - h).max(0));
        self.position(x, y, None);
        (x, y)
    }

    pub(crate) fn place_panel(&self, rect: Rect) {
        self.position(rect.x, rect.y, Some((rect.width, rect.height)));
    }

    fn position(&self, x: i32, y: i32, size: Option<(i32, i32)>) {
        // SetWindowPos synchronously delivers WM_MOVE/WM_SIZE. Like GPUI's
        // resize(), run it once the current App borrow has been released.
        let hwnd = self.hwnd;
        self.executor
            .spawn(async move {
                let (width, height) = size.unwrap_or_default();
                let flags =
                    SWP_NOACTIVATE | SWP_NOZORDER | if size.is_none() { SWP_NOSIZE } else { 0 };
                // SAFETY: Run on the UI thread, skipping windows closed since scheduling.
                unsafe {
                    if IsWindow(hwnd) != 0 {
                        SetWindowPos(hwnd, null_mut(), x, y, width, height, flags);
                    }
                }
            })
            .detach();
    }

    pub(crate) fn shape_panel(&mut self, width: i32, height: i32, radius: i32) {
        self.apply_region(rounded_rows(width, height, radius));
    }

    // Windows regions clip drawing as well as input. Include the transformed
    // silhouettes and visible overlays, leaving the transparent margins free.
    pub(crate) fn shape<'a>(
        &mut self,
        pig: ShapeSprite<'_>,
        _input: (f32, f32),
        _interactive: impl Iterator<Item = crate::desktop_visuals::Rect>,
        overlays: impl IntoIterator<Item = crate::desktop_visuals::Rect>,
        hand: Option<ShapeSprite<'_>>,
        visitors: impl Iterator<Item = ShapeSprite<'a>>,
    ) {
        let mut rows = pig.project(self.scale);
        for (x, y, w, h) in overlays {
            rows.push(Rectangle {
                x: self.pixels(x) as i16,
                y: self.pixels(y) as i16,
                width: self.pixels(w) as u16,
                height: self.pixels(h) as u16,
            });
        }
        if let Some(hand) = hand {
            rows.extend(hand.project(self.scale));
        }
        rows.extend(visitors.flat_map(|visitor| visitor.project(self.scale)));
        self.apply_region(rows);
    }

    fn apply_region(&mut self, rows: Vec<Rectangle>) {
        if rows == self.shape || rows.is_empty() {
            return;
        }
        // SAFETY: GDI takes ownership of the final region only on success.
        // The temporary region is reused for every run and always released.
        unsafe {
            let region = CreateRectRgn(0, 0, 0, 0);
            let run = CreateRectRgn(0, 0, 0, 0);
            if !region.is_null() && !run.is_null() {
                for row in &rows {
                    let (x, y) = (i32::from(row.x), i32::from(row.y));
                    SetRectRgn(
                        run,
                        x,
                        y,
                        x + i32::from(row.width),
                        y + i32::from(row.height),
                    );
                    CombineRgn(region, region, run, RGN_OR);
                }
                if SetWindowRgn(self.hwnd, region, 0) != 0 {
                    self.shape = rows;
                } else {
                    DeleteObject(region);
                }
            } else if !region.is_null() {
                DeleteObject(region);
            }
            if !run.is_null() {
                DeleteObject(run);
            }
        }
    }
}
