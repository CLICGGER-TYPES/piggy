//! Window operations missing from GPUI's public X11 API.

use crate::desktop_placement::{GAP, Rect, ScreenAnchor};
use piggy_core::motion::desktop::Transform;
use x11rb::connection::Connection;
use x11rb::protocol::{randr, shape, xproto::*};
use x11rb::rust_connection::RustConnection;

fn monitors(c: &RustConnection, root: Window) -> Vec<Rect> {
    randr::get_monitors(c, root, true)
        .ok()
        .and_then(|request| request.reply().ok())
        .map(|reply| {
            reply
                .monitors
                .into_iter()
                .map(|m| Rect {
                    x: m.x.into(),
                    y: m.y.into(),
                    width: m.width.into(),
                    height: m.height.into(),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) struct PetX11 {
    connection: RustConnection,
    root: Window,
    id: Window,
    width: i32,
    height: i32,
    scale_factor: f32,
    needs_bounding_shape: bool,
    last_shape: Vec<Rectangle>,
    last_input: Vec<Rectangle>,
    work_area: Rect,
    monitors: Vec<Rect>,
    panel_shape_size: Option<(i32, i32)>,
    above: Option<bool>,
    backdrop: Option<Window>,
}

impl PetX11 {
    pub(crate) fn find(class_name: &str, scale_factor: f32) -> Option<Self> {
        if crate::platform::PlatformKind::detect() != crate::platform::PlatformKind::X11 {
            return None;
        }
        let (connection, screen_index) = x11rb::connect(None).ok()?;
        let screen = &connection.setup().roots[screen_index];
        let root = screen.root;
        let (width, height) = (
            i32::from(screen.width_in_pixels),
            i32::from(screen.height_in_pixels),
        );
        let pid_atom = atom(&connection, b"_NET_WM_PID")?;
        let pid = std::process::id();
        let find = |window| {
            let owner = connection
                .get_property(false, window, pid_atom, AtomEnum::CARDINAL, 0, 1)
                .ok()?
                .reply()
                .ok()?
                .value32()?
                .next()?;
            if owner != pid {
                return None;
            }
            let class = connection
                .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 32)
                .ok()?
                .reply()
                .ok()?;
            class
                .value
                .split(|byte| *byte == 0)
                .any(|part| part == class_name.as_bytes())
                .then_some(window)
        };
        let children = connection.query_tree(root).ok()?.reply().ok()?.children;
        // Window managers can reparent the client into one or more frame windows.
        let id = descendants(&connection, children, &find, 3)?;
        let has_compositor = atom(
            &connection,
            format!("_NET_WM_CM_S{screen_index}").as_bytes(),
        )
        .and_then(|selection| connection.get_selection_owner(selection).ok()?.reply().ok())
        .is_some_and(|reply| reply.owner != 0);
        let software_vulkan =
            std::env::var("VK_ICD_FILENAMES").is_ok_and(|icd| icd.contains("lvp"));
        let work_area = rect_property(&connection, root, b"_NET_WORKAREA").unwrap_or(Rect {
            x: 0,
            y: 0,
            width,
            height,
        });
        // This private X connection tracks remaps without consuming GPUI events.
        let _ = connection.change_window_attributes(
            id,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
        );
        let _ = randr::select_input(
            &connection,
            root,
            randr::NotifyMask::SCREEN_CHANGE | randr::NotifyMask::CRTC_CHANGE,
        );
        let window = Self {
            monitors: monitors(&connection, root),
            connection,
            root,
            id,
            width,
            height,
            scale_factor,
            needs_bounding_shape: !has_compositor || software_vulkan,
            last_shape: Vec::new(),
            last_input: Vec::new(),
            work_area,
            panel_shape_size: None,
            above: None,
            backdrop: None,
        };
        Some(window)
    }

    pub(crate) fn sync_level(&mut self, on: bool) {
        let mut restored = false;
        let mut changed = false;
        while let Ok(Some(event)) = self.connection.poll_for_event() {
            use x11rb::protocol::Event;
            restored |= matches!(event, Event::MapNotify(_));
            changed |= matches!(
                event,
                Event::RandrScreenChangeNotify(_) | Event::RandrNotify(_)
            );
        }
        if changed {
            self.monitors = monitors(&self.connection, self.root);
            if let Some(bounds) = self
                .connection
                .get_geometry(self.root)
                .ok()
                .and_then(|c| c.reply().ok())
            {
                self.width = i32::from(bounds.width);
                self.height = i32::from(bounds.height);
                self.work_area = rect_property(&self.connection, self.root, b"_NET_WORKAREA")
                    .unwrap_or(Rect {
                        x: 0,
                        y: 0,
                        width: self.width,
                        height: self.height,
                    });
                if let Some(id) = self.backdrop {
                    let _ = self.connection.configure_window(
                        id,
                        &ConfigureWindowAux::new()
                            .width(self.width as u32)
                            .height(self.height as u32),
                    );
                }
            }
        }
        if self.above.replace(on) != Some(on) || (on && restored) {
            self.set_keep_above(on);
        }
    }

    pub(crate) fn set_keep_above(&self, on: bool) {
        if let (Some(state), Some(above), Some(sticky)) = (
            atom(&self.connection, b"_NET_WM_STATE"),
            atom(&self.connection, b"_NET_WM_STATE_ABOVE"),
            atom(&self.connection, b"_NET_WM_STATE_STICKY"),
        ) {
            let event =
                ClientMessageEvent::new(32, self.id, state, [u32::from(on), above, sticky, 1, 0]);
            let _ = self.connection.send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            );
            let _ = self.connection.flush();
        }
    }

    pub(crate) fn screen_anchor(
        &self,
        (root_x, root_y): (i32, i32),
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> ScreenAnchor {
        let pet = Rect {
            x: root_x + self.pixels(x),
            y: root_y + self.pixels(y),
            width: self.pixels(width),
            height: self.pixels(height),
        };
        ScreenAnchor {
            pet,
            gap: self.pixels(GAP),
            work_area: self.work_area.on_monitor(&self.monitors, pet),
        }
    }

    pub(crate) fn pointer(&self) -> Option<(i32, i32)> {
        let reply = self
            .connection
            .query_pointer(self.root)
            .ok()?
            .reply()
            .ok()?;
        Some((i32::from(reply.root_x), i32::from(reply.root_y)))
    }

    pub(crate) fn drag_released(&self) -> bool {
        self.connection
            .query_pointer(self.root)
            .ok()
            .and_then(|reply| reply.reply().ok())
            .is_some_and(|reply| !reply.mask.contains(KeyButMask::BUTTON1))
    }

    pub(crate) fn origin(&self) -> Option<(i32, i32)> {
        let reply = self
            .connection
            .translate_coordinates(self.id, self.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        Some((i32::from(reply.dst_x), i32::from(reply.dst_y)))
    }

    pub(crate) fn toward_center(&self, x: i32, window_width: f32) -> f32 {
        if x + self.pixels(window_width) / 2 > self.work_area.x + self.work_area.width / 2 {
            -1.
        } else {
            1.
        }
    }

    pub(crate) fn move_to(&self, x: i32, y: i32, width: f32, height: f32) -> (i32, i32) {
        let x = x.clamp(0, (self.width - self.pixels(width)).max(0));
        let y = y.clamp(0, (self.height - self.pixels(height)).max(0));
        let _ = self
            .connection
            .configure_window(self.id, &ConfigureWindowAux::new().x(x).y(y));
        let _ = self.connection.flush();
        (x, y)
    }

    pub(crate) fn place_panel(&self, layout: Rect) {
        let _ = self.connection.configure_window(
            self.id,
            &ConfigureWindowAux::new()
                .x(layout.x)
                .y(layout.y)
                .width(layout.width as u32)
                .height(layout.height as u32),
        );
        let _ = self.connection.flush();
    }

    /// Rootless Xwayland only receives events over mapped X surfaces, even
    /// during an XI2 grab. Supply a transparent surface for the duration of
    /// the menu, cutting out both the actual panel and its parent. The grab
    /// routes those outside clicks to GPUI. Closing the connection also
    /// destroys the backdrop, including on an unexpected popup close.
    pub(crate) fn menu_backdrop(&mut self, enabled: bool, panel: Rect, pet: Rect) {
        let c = &self.connection;
        if !enabled {
            if let Some(id) = self.backdrop.take() {
                let _ = c.destroy_window(id);
                let _ = c.flush();
            }
            return;
        }
        let id = match self.backdrop {
            Some(id) => id,
            None => {
                let Some(id) = self.create_backdrop() else {
                    return;
                };
                self.backdrop = Some(id);
                id
            }
        };
        let full = Rectangle {
            x: 0,
            y: 0,
            width: self.width as u16,
            height: self.height as u16,
        };
        let _ = shape::rectangles(
            c,
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            id,
            0,
            0,
            &[full],
        );
        let _ = shape::combine(
            c,
            shape::SO::SUBTRACT,
            shape::SK::INPUT,
            shape::SK::INPUT,
            id,
            panel.x as i16,
            panel.y as i16,
            self.id,
        );
        let gap = self.pixels(GAP);
        let hole = Rectangle {
            x: (pet.x - gap) as i16,
            y: pet.y as i16,
            width: (pet.width + 2 * gap) as u16,
            height: pet.height as u16,
        };
        let _ = shape::rectangles(
            c,
            shape::SO::SUBTRACT,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            id,
            0,
            0,
            &[hole],
        );
        let _ = c.map_window(id);
        let _ = c.flush();
    }

    fn create_backdrop(&self) -> Option<Window> {
        let c = &self.connection;
        if !c.query_extension(b"XWAYLAND").ok()?.reply().ok()?.present {
            return None;
        }
        let screen = c.setup().roots.iter().find(|s| s.root == self.root)?;
        let visual = screen
            .allowed_depths
            .iter()
            .find(|d| d.depth == 32)?
            .visuals
            .first()?
            .visual_id;
        let map = c.generate_id().ok()?;
        c.create_colormap(ColormapAlloc::NONE, map, self.root, visual)
            .ok()?;
        let id = c.generate_id().ok()?;
        let attrs = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .colormap(map);
        c.create_window(
            32,
            id,
            self.root,
            0,
            0,
            self.width as u16,
            self.height as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &attrs,
        )
        .ok()?
        .check()
        .ok()?;
        let _ = c.free_colormap(map);
        Some(id)
    }

    pub(crate) fn shape_panel(&mut self, width: i32, height: i32, radius: i32) {
        if self.panel_shape_size == Some((width, height)) {
            return;
        }
        let rows = rounded_rows(width, height, radius);
        let _ = shape::rectangles(
            &self.connection,
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            self.id,
            0,
            0,
            &rows,
        );
        if self.needs_bounding_shape {
            let _ = shape::rectangles(
                &self.connection,
                shape::SO::SET,
                shape::SK::BOUNDING,
                ClipOrdering::UNSORTED,
                self.id,
                0,
                0,
                &rows,
            );
        }
        let _ = self.connection.flush();
        self.panel_shape_size = Some((width, height));
    }

    pub(crate) fn shape<'a>(
        &mut self,
        pig: ShapeSprite<'_>,
        (input_x, input_y): (f32, f32),
        interactive: impl Iterator<Item = crate::desktop_visuals::Rect> + Clone,
        overlays: impl IntoIterator<Item = crate::desktop_visuals::Rect>,
        hand: Option<ShapeSprite<'_>>,
        visitors: impl Iterator<Item = ShapeSprite<'a>> + Clone,
    ) {
        let (input_x, input_y) = (self.pixels(input_x) as i16, self.pixels(input_y) as i16);
        let geometry = |r: &Rectangle| (r.x, r.y, r.width, r.height);
        let scale = self.scale_factor;
        let pixels = |value: f32| (value * scale).round() as i32;
        let overlay_rows = |(x, y, width, height): crate::desktop_visuals::Rect| {
            let (width, height) = (pixels(width), pixels(height));
            let (x, y) = (pixels(x) as i16, pixels(y) as i16);
            let radius = pixels(15.).min(height / 2).min(width / 2);
            rounded_rows(width, height, radius)
                .into_iter()
                .map(move |row| Rectangle {
                    x: row.x + x,
                    y: row.y + y,
                    ..row
                })
        };
        let input = pig
            .rows
            .iter()
            .map(|row| Rectangle {
                x: row.x + input_x,
                y: row.y + input_y,
                ..*row
            })
            .chain(interactive.flat_map(overlay_rows))
            .chain(visitors.clone().map(|visitor| {
                let (x, y, width, height) = visitor.rect;
                Rectangle {
                    x: pixels(x) as i16,
                    y: pixels(y) as i16,
                    width: pixels(width) as u16,
                    height: pixels(height) as u16,
                }
            }));
        let mut dirty = false;
        if !input
            .clone()
            .map(|r| geometry(&r))
            .eq(self.last_input.iter().map(geometry))
        {
            self.last_input = input.collect();
            let _ = shape::rectangles(
                &self.connection,
                shape::SO::SET,
                shape::SK::INPUT,
                ClipOrdering::UNSORTED,
                self.id,
                0,
                0,
                &self.last_input,
            );
            dirty = true;
        }
        if self.needs_bounding_shape {
            let mut visible = pig.project(self.scale_factor);
            visible.extend(overlays.into_iter().flat_map(overlay_rows));
            if let Some(hand) = hand {
                visible.extend(hand.project(self.scale_factor));
            }
            visible.extend(visitors.flat_map(|visitor| visitor.project(self.scale_factor)));
            if !visible
                .iter()
                .map(geometry)
                .eq(self.last_shape.iter().map(geometry))
            {
                self.last_shape = visible;
                let _ = shape::rectangles(
                    &self.connection,
                    shape::SO::SET,
                    shape::SK::BOUNDING,
                    ClipOrdering::UNSORTED,
                    self.id,
                    0,
                    0,
                    &self.last_shape,
                );
                dirty = true;
            }
        }
        if dirty {
            let _ = self.connection.flush();
        }
    }

    pub(crate) fn pixels(&self, value: f32) -> i32 {
        (value * self.scale_factor).round() as i32
    }
}

pub(crate) struct ShapeSprite<'a> {
    pub rows: &'a [Rectangle],
    pub rect: crate::desktop_visuals::Rect,
    pub pivot: (f32, f32),
    pub motion: Transform,
}

impl ShapeSprite<'_> {
    fn project(self, scale: f32) -> Vec<Rectangle> {
        let (x, y, width, height) = self.rect;
        let (x, y) = (x * scale, y * scale);
        let motion = self.motion;
        let (sin, cos) = motion.degrees.to_radians().sin_cos();
        let pivot = (width * self.pivot.0 * scale, height * self.pivot.1 * scale);
        self.rows
            .iter()
            .map(|row| {
                let project = |px, py| {
                    let dx = (px - pivot.0) * motion.sx;
                    let dy = (py - pivot.1) * motion.sy;
                    (
                        x + pivot.0 + cos * dx - sin * dy,
                        y + pivot.1 + sin * dx + cos * dy,
                    )
                };
                let (left, top) = (f32::from(row.x), f32::from(row.y));
                let (right, bottom) = (left + f32::from(row.width), top + f32::from(row.height));
                let (x, y) = project(left, top);
                let (left, top, right, bottom) = [
                    project(right, top),
                    project(left, bottom),
                    project(right, bottom),
                ]
                .into_iter()
                .fold((x, y, x, y), |(left, top, right, bottom), (x, y)| {
                    (left.min(x), top.min(y), right.max(x), bottom.max(y))
                });
                Rectangle {
                    x: left.floor() as i16,
                    y: top.floor() as i16,
                    width: (right.ceil() - left.floor()) as u16,
                    height: (bottom.ceil() - top.floor()) as u16,
                }
            })
            .collect()
    }
}

pub(crate) fn rounded_rows(width: i32, height: i32, radius: i32) -> Vec<Rectangle> {
    let radius = radius.min(height / 2).min(width / 2).max(0);
    let mut rows = Vec::with_capacity(2 * radius as usize + 1);
    for row in 0..radius {
        let dy = (radius - row) as f32 - 0.5;
        let inset = (radius as f32 - ((radius * radius) as f32 - dy * dy).sqrt()).ceil() as i16;
        let width = (width - 2 * i32::from(inset)).max(0) as u16;
        for y in [row, height - 1 - row] {
            rows.push(Rectangle {
                x: inset,
                y: y as i16,
                width,
                height: 1,
            });
        }
    }
    rows.push(Rectangle {
        x: 0,
        y: radius as i16,
        width: width.max(0) as u16,
        height: (height - 2 * radius).max(0) as u16,
    });
    rows
}

fn rect_property(connection: &RustConnection, root: Window, name: &[u8]) -> Option<Rect> {
    let property = atom(connection, name)?;
    let desktop = atom(connection, b"_NET_CURRENT_DESKTOP")
        .and_then(|property| {
            connection
                .get_property(false, root, property, AtomEnum::CARDINAL, 0, 1)
                .ok()?
                .reply()
                .ok()?
                .value32()?
                .next()
        })
        .unwrap_or_default();
    let reply = connection
        .get_property(
            false,
            root,
            property,
            AtomEnum::CARDINAL,
            desktop.saturating_mul(4),
            4,
        )
        .ok()?
        .reply()
        .ok()?;
    let mut values = reply.value32()?;
    let rect = Rect {
        x: values.next()? as i32,
        y: values.next()? as i32,
        width: i32::try_from(values.next()?).ok()?,
        height: i32::try_from(values.next()?).ok()?,
    };
    (rect.width > 0 && rect.height > 0).then_some(rect)
}

pub(crate) fn image_rows(image: &image::DynamicImage, extent: u32) -> Vec<Rectangle> {
    let image = image
        .resize(extent, extent, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let pad_x = (extent - image.width()) / 2;
    let pad_y = (extent - image.height()) / 2;
    let mut rows = Vec::new();
    for y in 0..image.height() {
        let mut run = None;
        for x in 0..=image.width() {
            if x < image.width() && image.get_pixel(x, y)[3] >= 16 {
                run.get_or_insert(x);
            } else if let Some(start) = run.take() {
                rows.push(Rectangle {
                    x: (pad_x + start) as i16,
                    y: (pad_y + y) as i16,
                    width: (x - start) as u16,
                    height: 1,
                });
            }
        }
    }
    rows
}

fn atom(connection: &RustConnection, name: &[u8]) -> Option<Atom> {
    Some(connection.intern_atom(false, name).ok()?.reply().ok()?.atom)
}

fn descendants(
    connection: &RustConnection,
    children: Vec<Window>,
    find: &impl Fn(Window) -> Option<Window>,
    depth: usize,
) -> Option<Window> {
    for child in children {
        if let Some(found) = find(child) {
            return Some(found);
        }
        if depth > 0
            && let Some(tree) = connection
                .query_tree(child)
                .ok()
                .and_then(|reply| reply.reply().ok())
            && let Some(found) = descendants(connection, tree.children, find, depth - 1)
        {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_mask_retains_separate_runs_and_excludes_transparent_pixels() {
        let mut image = image::RgbaImage::new(4, 2);
        image.put_pixel(0, 0, image::Rgba([0, 0, 0, 255]));
        image.put_pixel(2, 0, image::Rgba([0, 0, 0, 255]));
        image.put_pixel(3, 0, image::Rgba([0, 0, 0, 255]));
        let rows = image_rows(&image::DynamicImage::ImageRgba8(image), 4);
        let runs: Vec<_> = rows
            .iter()
            .map(|rect| (rect.x, rect.y, rect.width))
            .collect();
        assert_eq!(runs, [(0, 1, 1), (2, 1, 2)]);
    }
}
