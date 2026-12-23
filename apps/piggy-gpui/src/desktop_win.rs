//! GPUI owns the HWND. All geometry below is in physical desktop pixels.
use crate::desktop_placement::{GAP, Rect, ScreenAnchor};
use crate::desktop_shape::{Rectangle, ShapeSprite};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};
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

pub(crate) fn pet_origin(width: f32, height: f32, baseline: f32) -> gpui::Point<gpui::Pixels> {
    // The primary monitor contains (0, 0). GetDpiForSystem uses the same
    // awareness context as GetMonitorInfoW for this initial primary window.
    let scale = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() }.max(96) as f32 / 96.;
    let physical = |value: f32| (value * scale).round() as i32;
    let (x, y) =
        work_area(0, 0).pet_origin(physical(width), physical(height), physical(baseline), scale);
    gpui::point(gpui::px(x as f32 / scale), gpui::px(y as f32 / scale))
}

pub(crate) struct NativeWindow {
    hwnd: HWND,
    executor: gpui::ForegroundExecutor,
    scale: f32,
    above: Option<bool>,
    shape: Vec<Rectangle>,
    region_update: Arc<Mutex<RegionUpdate>>,
    placement: std::rc::Rc<std::cell::Cell<u64>>,
}

#[derive(Default)]
struct RegionUpdate {
    pending: Option<Vec<Rectangle>>,
    scheduled: bool,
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
            placement: Default::default(),
            region_update: Arc::new(Mutex::new(RegionUpdate::default())),
        })
    }

    pub(crate) fn update_scale(&mut self, window: &gpui::Window) -> bool {
        let new = window.platform_scale_factor();
        if std::mem::replace(&mut self.scale, new) == new {
            return false;
        }
        self.shape.clear();
        true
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

    pub(crate) fn scale_factor(&self) -> f32 {
        self.scale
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

    pub(crate) fn drag_pointer(&self) -> Option<((i32, i32), bool)> {
        // SAFETY: VK_LBUTTON is a valid virtual-key code.
        let down = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) < 0 };
        Some((self.pointer()?, down))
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

    pub(crate) fn move_pet_to(
        &self,
        x: i32,
        y: i32,
        visible: (f32, f32, f32, f32),
        _surface_height: f32,
    ) -> (i32, i32) {
        let visible = Rect {
            x: self.pixels(visible.0),
            y: self.pixels(visible.1),
            width: self.pixels(visible.2),
            height: self.pixels(visible.3),
        };
        let area = work_area(
            x.saturating_add(visible.x + visible.width / 2),
            y.saturating_add(visible.y + visible.height / 2),
        );
        let origin = area.clamp_surface_origin((x, y), visible);
        self.position(origin.0, origin.1, None);
        origin
    }

    pub(crate) fn has_external_focus(&self) -> bool {
        // SAFETY: Only compare the returned handle, which can be null during activation.
        let active = unsafe { GetForegroundWindow() };
        !active.is_null() && active != self.hwnd
    }

    pub(crate) fn place_panel(&self, rect: Rect) {
        self.position(rect.x, rect.y, Some((rect.width, rect.height)));
    }

    fn position(&self, x: i32, y: i32, size: Option<(i32, i32)>) {
        // SetWindowPos synchronously delivers WM_MOVE/WM_SIZE. Like GPUI's
        // resize(), run it once the current App borrow has been released.
        let hwnd = self.hwnd;
        // A second navigation may supersede this rect before the executor
        // runs. Dropping the window must invalidate outstanding moves too.
        let request = self.placement.get().wrapping_add(1);
        self.placement.set(request);
        let placement = std::rc::Rc::downgrade(&self.placement);
        self.executor
            .spawn(async move {
                if placement
                    .upgrade()
                    .is_none_or(|latest| latest.get() != request)
                {
                    return;
                }
                let (width, height) = size.unwrap_or_default();
                let flags = SWP_NOACTIVATE
                    | SWP_NOZORDER
                    | if size.is_none() {
                        SWP_NOSIZE
                    } else {
                        SWP_NOCOPYBITS
                    };
                // SAFETY: Run on the UI thread, skipping windows closed since scheduling.
                unsafe {
                    if IsWindow(hwnd) != 0 {
                        SetWindowPos(hwnd, null_mut(), x, y, width, height, flags);
                    }
                }
            })
            .detach();
    }

    // The mask controls input only. DirectComposition keeps every alpha level.
    pub(crate) fn shape<'a>(
        &mut self,
        pig: ShapeSprite<'_>,
        window: &gpui::Window,
        overlays: impl IntoIterator<Item = crate::desktop_visuals::Rect>,
        extras: impl Iterator<Item = ShapeSprite<'a>>,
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
        rows.extend(extras.flat_map(|sprite| sprite.project(self.scale)));
        rows.extend(visitors.flat_map(|visitor| visitor.project(self.scale)));
        if rows != self.shape {
            let logical = |value: f32| gpui::px(value / self.scale);
            let region: Vec<_> = rows
                .iter()
                .map(|row| {
                    gpui::Bounds::new(
                        gpui::point(logical(row.x.into()), logical(row.y.into())),
                        gpui::size(logical(row.width.into()), logical(row.height.into())),
                    )
                })
                .collect();
            window.set_input_region(&region);
            self.queue_native_region(rows.clone());
            self.shape = rows;
        }
    }

    fn queue_native_region(&self, rows: Vec<Rectangle>) {
        let mut update = self
            .region_update
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        update.pending = Some(rows);
        if update.scheduled {
            return;
        }
        update.scheduled = true;
        drop(update);

        let hwnd = self.hwnd;
        let update = Arc::clone(&self.region_update);
        self.executor
            .spawn(async move {
                loop {
                    let rows = {
                        let mut update = update
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        match update.pending.take() {
                            Some(rows) => rows,
                            None => {
                                update.scheduled = false;
                                return;
                            }
                        }
                    };
                    // SetWindowRgn synchronously sends window-position messages.
                    // This task runs after GPUI has released its render/App borrows.
                    if unsafe { IsWindow(hwnd) } != 0
                        && let Err(error) = set_native_region(hwnd, &rows)
                    {
                        log::warn!("could not update desktop pet native input shape: {error}");
                    }
                }
            })
            .detach();
    }
}

/// Apply the same pixel mask as a Win32 window region. Unlike HTTRANSPARENT,
/// a window region is honored when the window underneath belongs to another
/// process. The pet surface is already alpha-transparent outside this mask;
/// pixels which contribute visible artwork and overlays remain inside it.
fn set_native_region(hwnd: HWND, rows: &[Rectangle]) -> Result<(), &'static str> {
    let mut client = RECT::default();
    let mut window = RECT::default();
    let mut client_origin = POINT::default();
    // SAFETY: All output structures are writable and hwnd is GPUI's live HWND.
    unsafe {
        if GetClientRect(hwnd, &mut client) == 0
            || GetWindowRect(hwnd, &mut window) == 0
            || ClientToScreen(hwnd, &mut client_origin) == 0
        {
            return Err("could not query window bounds");
        }
    }
    let (width, height) = (
        (window.right - window.left) as usize,
        (window.bottom - window.top) as usize,
    );
    if width == 0 || height == 0 || width.checked_mul(height).is_none_or(|n| n > 16_000_000) {
        return Err("window bounds are invalid or too large");
    }
    let (offset_x, offset_y) = (client_origin.x - window.left, client_origin.y - window.top);
    let mut scanlines = std::collections::BTreeMap::<i32, Vec<(i32, i32)>>::new();
    for row in rows {
        // image_rows ignores alpha values below 16. A one-pixel fringe keeps
        // antialiased composition edges intact without restoring the large
        // transparent margin that must pass input through.
        let raw_left = offset_x + i32::from(row.x) - 1;
        let raw_top = offset_y + i32::from(row.y) - 1;
        let left = raw_left.clamp(0, width as i32);
        let top = raw_top.clamp(0, height as i32);
        let right = (offset_x + i32::from(row.x) + i32::from(row.width) + 1).clamp(0, width as i32);
        let bottom =
            (offset_y + i32::from(row.y) + i32::from(row.height) + 1).clamp(0, height as i32);
        for y in top..bottom {
            if left < right {
                scanlines.entry(y).or_default().push((left, right));
            }
        }
    }

    // Normalize overlapping sprites into sorted, disjoint bands required by
    // ExtCreateRegion, without a per-pixel bitmap. Merge identical horizontal
    // runs across scanlines after unioning each row's intervals.
    let mut rectangles = Vec::<RECT>::new();
    let mut active = std::collections::BTreeMap::<(i32, i32), i32>::new();
    for y in 0..height {
        let mut runs = scanlines.remove(&(y as i32)).unwrap_or_default();
        runs.sort_unstable();
        let mut merged = Vec::<(i32, i32)>::new();
        for (left, right) in runs {
            if let Some((_, previous_right)) = merged.last_mut()
                && left <= *previous_right
            {
                *previous_right = (*previous_right).max(right);
            } else {
                merged.push((left, right));
            }
        }
        let mut next = std::collections::BTreeMap::new();
        for run in merged {
            next.insert(run, *active.entry(run).or_insert(y as i32));
        }
        for ((left, right), top) in active {
            if !next.contains_key(&(left, right)) {
                rectangles.push(RECT {
                    left,
                    top,
                    right,
                    bottom: y as i32,
                });
            }
        }
        active = next;
    }
    for ((left, right), top) in active {
        rectangles.push(RECT {
            left,
            top,
            right,
            bottom: height as i32,
        });
    }
    rectangles.sort_unstable_by_key(|rect| (rect.top, rect.left, rect.bottom, rect.right));
    if rectangles.is_empty() {
        return Err("input shape is empty");
    }

    let header_size = size_of::<RGNDATAHEADER>();
    let rect_bytes = rectangles
        .len()
        .checked_mul(size_of::<RECT>())
        .ok_or("input shape is too large")?;
    let byte_len = header_size
        .checked_add(rect_bytes)
        .ok_or("input shape is too large")?;
    let word_len = byte_len.div_ceil(size_of::<usize>());
    let mut storage = vec![0usize; word_len];
    let data = storage.as_mut_ptr().cast::<RGNDATA>();
    let bounds = rectangles.iter().fold(
        RECT {
            left: i32::MAX,
            top: i32::MAX,
            right: i32::MIN,
            bottom: i32::MIN,
        },
        |bounds, rect| RECT {
            left: bounds.left.min(rect.left),
            top: bounds.top.min(rect.top),
            right: bounds.right.max(rect.right),
            bottom: bounds.bottom.max(rect.bottom),
        },
    );
    // SAFETY: storage is suitably aligned and sized for the header plus every
    // RECT. The copied rectangles are normalized and remain alive through the call.
    unsafe {
        std::ptr::addr_of_mut!((*data).rdh).write(RGNDATAHEADER {
            dwSize: header_size as u32,
            iType: RDH_RECTANGLES,
            nCount: rectangles.len() as u32,
            nRgnSize: rect_bytes as u32,
            rcBound: bounds,
        });
        std::ptr::copy_nonoverlapping(
            rectangles.as_ptr().cast::<u8>(),
            data.cast::<u8>().add(header_size),
            rect_bytes,
        );
    }
    // SAFETY: ExtCreateRegion copies its input data into a new owned HRGN.
    let region = unsafe { ExtCreateRegion(std::ptr::null(), byte_len as u32, data) };
    if region.is_null() {
        return Err("ExtCreateRegion failed");
    }
    // SAFETY: On success Windows takes ownership of region; otherwise release it.
    if unsafe { SetWindowRgn(hwnd, region, 1) } == 0 {
        unsafe {
            DeleteObject(region);
        }
        return Err("SetWindowRgn failed");
    }
    Ok(())
}
