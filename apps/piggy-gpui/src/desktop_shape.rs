//! Alpha masks and transformed sprite bounds in device pixels.
use piggy_core::motion::desktop::Transform;
#[cfg(target_os = "linux")]
pub(crate) use x11rb::protocol::xproto::Rectangle;

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Rectangle {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
}

pub(crate) struct ShapeSprite<'a> {
    pub rows: &'a [Rectangle],
    pub rect: crate::desktop_visuals::Rect,
    pub pivot: (f32, f32),
    pub motion: Transform,
}

impl ShapeSprite<'_> {
    pub(crate) fn project(self, scale: f32) -> Vec<Rectangle> {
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
