use super::*;
use crate::desktop_shape::{self, Rectangle, ShapeSprite};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Art {
    Table,
    Stool,
    Hanky,
    Biu,
    Crumb,
    Star,
    Food(usize),
    Body,
}

struct Texture {
    image: Arc<gpui::RenderImage>,
    rows: Vec<Rectangle>,
}

impl Art {
    fn bytes(self) -> &'static [u8] {
        macro_rules! png {
            ($id:literal) => {
                include_bytes!(concat!("../../../assets/pigs/scene/", $id, ".png"))
            };
        }
        match self {
            Self::Table => png!("eat-table"),
            Self::Stool => png!("eat-stool"),
            Self::Hanky => png!("eat-handkerchief"),
            Self::Biu => png!("eat-biu"),
            Self::Crumb => png!("eat-crumb"),
            Self::Star => png!("play-star"),
            _ => unreachable!("dynamic sprites have independent textures"),
        }
    }

    fn aspect(self) -> f32 {
        match self {
            Self::Table => 1.25,
            Self::Stool => 1.65,
            Self::Hanky => 320. / 280.,
            _ => 1.,
        }
    }

    fn texture(self, meal: &Meal) -> (&Arc<gpui::RenderImage>, &[Rectangle]) {
        static CACHE: [OnceLock<Texture>; 6] = [const { OnceLock::new() }; 6];
        let index = match self {
            Self::Table => 0,
            Self::Stool => 1,
            Self::Hanky => 2,
            Self::Biu => 3,
            Self::Crumb => 4,
            Self::Star => 5,
            Self::Food(i) => return (&meal.images[i], &meal.rows[i]),
            Self::Body => unreachable!("the host supplies its own skin"),
        };
        let texture = CACHE[index].get_or_init(|| {
            let src = image::load_from_memory(self.bytes()).expect("embedded dining art");
            Texture {
                rows: desktop_shape::image_rows(&src, 256),
                image: render_image(src.into_rgba8()),
            }
        });
        (&texture.image, &texture.rows)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Prop {
    pub art: Art,
    pub cx: f32,
    pub cy: f32,
    w: f32,
    h: f32,
    alpha: f32,
    tilt: f32,
}

impl Prop {
    pub fn actor(cx: f32, cy: f32, w: f32, h: f32, tilt: f32) -> Self {
        Self {
            art: Art::Body,
            cx,
            cy,
            w,
            h,
            alpha: 1.,
            tilt,
        }
    }

    pub fn new(art: Art, cx: f32, cy: f32, w: f32, alpha: f32) -> Self {
        Self {
            art,
            cx,
            cy,
            w,
            h: w / art.aspect(),
            alpha,
            tilt: 0.,
        }
    }

    fn rotate(mut self, degrees: f32) -> Self {
        self.tilt = degrees;
        self
    }

    pub fn anchor(self, (u, v): (f32, f32)) -> (f32, f32) {
        let (s, c) = self.tilt.to_radians().sin_cos();
        let (dx, dy) = ((u - 0.5) * self.w, (v - 0.5) * self.h);
        (self.cx + c * dx - s * dy, self.cy + s * dx + c * dy)
    }

    pub fn bounds(self) -> Rect {
        let (s, c) = self.tilt.to_radians().sin_cos();
        let w = self.w * c.abs() + self.h * s.abs();
        let h = self.h * c.abs() + self.w * s.abs();
        (self.cx - w * 0.5, self.cy - h * 0.5, w, h)
    }

    pub fn fit(&mut self, layout: PetLayout) {
        let (x, y, w, h) = self.bounds();
        self.cx += x.clamp(1., layout.host_width - w - 1.) - x;
        self.cy += y.clamp(1., layout.height - h - 1.) - y;
    }

    fn pose(self, side: f32) -> (f32, f32, Transform) {
        (
            self.cx - side * 0.5,
            self.cy - side * 0.5,
            Transform {
                sx: self.w / side,
                sy: self.h / side,
                degrees: self.tilt,
                ..Default::default()
            },
        )
    }

    fn render(self, layout: PetLayout, meal: &Meal) -> Div {
        let rect = (
            self.cx - self.w * 0.5,
            self.cy - self.h * 0.5,
            self.w,
            self.h,
        );
        body_layer(
            self.art.texture(meal).0.clone(),
            rect,
            layout,
            Transform {
                degrees: self.tilt,
                ..Default::default()
            },
            (0.5, 0.5),
            self.alpha,
        )
    }
}

impl Frame {
    pub fn pose(&self, pig: f32) -> (f32, f32, Transform) {
        self.body.pose(pig)
    }
    pub fn hit(&self) -> Rect {
        self.body.bounds()
    }
    pub fn shadow(&self) -> render::shadow::Contact {
        self.shadow
    }

    pub fn dress_bounds(&self, mask: &SkinMask) -> Rect {
        let b = self.body;
        let n = mask.extent as f32;
        (
            b.cx + (mask.left / n - 0.5) * b.w,
            b.cy + (mask.top / n - 0.5) * b.h,
            (mask.right - mask.left) * b.w / n,
            (mask.bottom - mask.top) * b.h / n,
        )
    }

    pub fn targets(&self) -> [Option<Rect>; 4] {
        let mut hits = [None; 4];
        for p in &self.props {
            let index = match p.art {
                Art::Table => 0,
                Art::Stool => 1,
                Art::Food(_) => 2,
                Art::Hanky => 3,
                _ => continue,
            };
            hits[index] = Some(p.bounds());
        }
        hits
    }

    pub fn layers<'a>(
        &'a self,
        layout: PetLayout,
        meal: &'a Meal,
        front: bool,
    ) -> impl Iterator<Item = Div> + 'a {
        self.props
            .iter()
            .filter(move |p| matches!(p.art, Art::Stool | Art::Table) != front)
            .map(move |p| p.render(layout, meal))
    }

    pub fn shapes<'a>(
        &'a self,
        meal: &'a Meal,
        scale: f32,
    ) -> impl Iterator<Item = ShapeSprite<'a>> + 'a {
        // image_rows uses a square, letterboxed canvas, as does ObjectFit::Contain.
        let side = 256. / scale;
        self.props.iter().map(move |p| {
            let (x, y, mut motion) = p.pose(side);
            motion.sy = motion.sx;
            ShapeSprite {
                rows: p.art.texture(meal).1,
                rect: (x, y, side, side),
                pivot: (0.5, 0.5),
                motion,
            }
        })
    }
}

pub(super) fn serve(
    props: &mut Vec<Prop>,
    meal: &Meal,
    age: f32,
    (cx, base): (f32, f32),
    pig: f32,
    (x, y): (f32, f32),
) {
    let n = meal.times.partition_point(|at| *at <= age);
    let dt = if n > 0 { age - meal.times[n - 1] } else { 1. };
    let t = ((age - 1.05) / 0.4).clamp(0., 1.);
    let kick = (1. - ease(dt / 0.24)) * (TAU * dt / 0.16).sin();
    let diameter = pig * 0.37;
    let w = diameter * pop(t) * (1. + 0.105 * kick);
    let cy = base - 0.43 * w;
    if n < 4 && w > 0.01 {
        let i = if dt < 0.16 { n - 1 } else { n };
        let (u, v) = meal.contacts[i];
        let reach = ease(1. - (age - meal.times[i]).abs() / 0.16);
        let dx = x - cx - (u - 0.5) * diameter;
        let dy = y - base - (v - 0.93) * diameter;
        props.push(
            Prop::new(
                Art::Food(n),
                cx + dx * reach - 0.018 * pig * kick,
                cy + dy * reach,
                w,
                1.,
            )
            .rotate(7. * kick),
        );
    }
    if t > 0. && t < 1. {
        props.push(Prop::new(
            Art::Biu,
            cx,
            cy,
            pig * (0.32 + 0.415 * ease(t / 0.55)),
            ease(t / 0.24) * ease((1. - t) / 0.45),
        ));
    }
    if dt >= 0.37 {
        return;
    }

    let progress = dt / 0.37;
    let count = 2 + ((meal.seed.rotate_left(n as u32).wrapping_add(n as u64)) % 3) as usize;
    for i in 0..count {
        let delta = i as f32 / (count - 1) as f32;
        let rise = 0.20 + 0.12 * ((i + n) % 3) as f32 * 0.5;
        let art = if i == 1 { Art::Star } else { Art::Crumb };
        let size = if i == 1 { 0.092 } else { 0.064 };
        props.push(
            Prop::new(
                art,
                x + (delta - 0.54) * 0.51 * progress * pig,
                y + pig * progress * (progress * 0.86 - rise * 3.6),
                pig * size * (1. - 0.46 * progress),
                ease((1. - progress) / 0.42),
            )
            .rotate((delta - 0.5) * 400. * progress),
        );
    }
}

pub(super) fn wipe(props: &mut Vec<Prop>, (x, y): (f32, f32), t: f32, wave: f32, pig: f32) {
    let alpha = ease(t / 0.17) * ease((1. - t) / 0.19);
    props.push(
        Prop::new(
            Art::Hanky,
            x + pig * (0.059 * wave - 0.14 * (1. - alpha)),
            y + pig * (0.06 + 0.09 * (1. - alpha) - 0.025 * wave * wave),
            0.28 * pig,
            alpha,
        )
        .rotate(-9. + 17. * wave),
    );
    for (at, dx, dy) in [(0.38, -0.185, -0.085), (0.74, 0.16, 0.012)] {
        let k = (t - at) / 0.23;
        if (0. ..1.).contains(&k) {
            props.push(Prop::new(
                Art::Star,
                x + dx * pig,
                y + (dy - k * 0.08) * pig,
                pig * 0.091,
                (PI * k).sin(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_extents_and_transparent_gutters() {
        for (art, w, h) in [
            (Art::Table, 500, 400),
            (Art::Stool, 396, 240),
            (Art::Hanky, 320, 280),
            (Art::Biu, 320, 320),
            (Art::Crumb, 128, 128),
        ] {
            let src = image::load_from_memory(art.bytes()).unwrap().into_rgba8();
            assert_eq!(src.dimensions(), (w, h));
            assert!(src.pixels().any(|p| p[3] > 200));
            assert!(
                src.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || x > 0 && y > 0 && x < w - 1 && y < h - 1)
            );
        }
    }
}
