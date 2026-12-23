//! The choreography uses one clock and one coordinate system for painting,
//! window regions and clicks. The resident sprite stays in the normal cache.
use super::*;
mod art;
mod effects;

pub(super) const DURATION: Duration = Duration::from_millis(7300);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Slide,
    Dive,
    Close,
    Shower,
    Exit,
    Shake,
    Dry,
    Shine,
}
use Scene::*;

fn cue(age: Duration) -> Option<(Scene, f32)> {
    let mut start = 0;
    for (scene, end) in [
        (Slide, 550),
        (Dive, 1050),
        (Close, 1500),
        (Shower, 3400),
        (Exit, 4100),
        (Shake, 4850),
        (Dry, 6000),
        (Shine, DURATION.as_millis() as u64),
    ] {
        if age < Duration::from_millis(end) {
            return Some((
                scene,
                (age.as_secs_f32() * 1000. - start as f32).max(0.) / (end - start) as f32,
            ));
        }
        start = end;
    }
    None
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn wave(cycles: f32) -> f32 {
    (std::f32::consts::TAU * cycles).sin()
}
fn bell(t: f32) -> f32 {
    wave(t.clamp(0., 1.) * 0.5)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Art {
    Nozzle,
    Back,
    Front,
    Curtain,
    Towel,
    Bubble,
    Drop,
    Star,
}
use Art::*;

#[derive(Clone, Copy, Debug)]
struct Layer {
    art: Art,
    rect: Rect,
    degrees: f32,
    alpha: f32,
}
fn centered(x: f32, y: f32, w: f32, h: f32) -> Rect {
    (x - w * 0.5, y - h * 0.5, w, h)
}

#[derive(Clone, Copy)]
struct Body {
    x: f32,
    feet: f32,
    size: f32,
    squash: f32,
    tilt: f32,
}
impl Body {
    fn rect(self) -> Rect {
        let w = self.size * (1. + self.squash);
        let h = self.size * (1. - self.squash);
        (self.x - w * 0.5, self.feet - h, w, h)
    }
}

pub(super) struct Frame {
    body: Body,
    back: Vec<Layer>,
    front: Vec<Layer>,
    pub hit: Rect,
    pub shadow: Option<(f32, f32, f32, f32)>,
}

impl Frame {
    pub fn sample(age: Duration, layout: PetLayout, pig: f32) -> Option<Self> {
        let (scene, t) = cue(age)?;
        let home = layout.host_width * 0.5;
        // Fit two actors side by side even at 250% with tiny speech bubbles.
        let u = pig.min((layout.host_width - 6.) / 2.50);
        let left = home - 0.49 * u;
        let right = home + 0.68 * u;
        // On X11 the compositor may shift the sprite to keep the surface on
        // the monitor. Ease away from a screen edge only while performing.
        let weight = match scene {
            Slide => ease(t * 1.6),
            Shine => ease((1. - t) * 2.8),
            _ => 1.,
        };
        let floor = mix(
            layout.baseline,
            layout
                .baseline
                .clamp(1.12 * pig + 0.92 * u + 2., layout.height - 0.24 * pig - 2.),
            weight,
        )
        .clamp(pig, layout.height - 0.05);
        let mut body = Body {
            x: home,
            feet: floor,
            size: pig,
            squash: 0.,
            tilt: 0.,
        };
        let mut shadow = Some((home, floor, pig, 0.));
        let mut curtain = 0.;
        let mut sway = 0.;
        let mut bounce = 0.;
        let mut slide = 1.;
        let mut splash = None;
        match scene {
            Slide => {
                slide = ease(t);
                body.x = mix(home, right, slide);
                body.size = mix(pig, u, slide);
                shadow = Some((body.x, floor, body.size, 0.));
            }
            Dive => {
                let f = ((t - 0.19) / 0.68).clamp(0., 1.);
                let arc = 4. * f * (1. - f);
                body.x = mix(right, left, ease(f));
                body.size = u * (1. - 0.1 * f);
                body.feet -= u * (0.72 * arc + 0.13 * f);
                body.tilt = -13. * bell(f);
                body.squash = 0.16 * bell(t / 0.19) - 0.08 * arc + 0.12 * bell((t - 0.87) / 0.13);
                shadow = (f < 0.60).then_some((right, floor, u, arc * u * 1.55));
                if t >= 0.87 {
                    splash = Some((t - 0.87) * 0.5);
                }
            }
            Close | Shower | Exit => {
                shadow = None;
                body.x = left;
                body.size = 0.9 * u;
                body.feet -= u * 0.13;
                match scene {
                    Close => {
                        curtain = ease(t);
                        splash = Some(0.065 + 0.45 * t);
                    }
                    Shower => {
                        curtain = 1.;
                        let envelope = bell(t).min(0.35) / 0.35;
                        sway = wave(3.5 * t) * envelope;
                        bounce = wave(7. * t) * envelope;
                        body.x += u * 0.083 * sway;
                        body.feet += 0.035 * u * bounce;
                        body.squash = bounce * 0.04;
                        body.tilt = 8. * sway;
                    }
                    _ => {
                        curtain = 1. - ease(t / 0.4);
                        let f = ((t - 0.4) / 0.60).clamp(0., 1.);
                        let arc = 4. * f * (1. - f);
                        body.x = mix(left, home, ease(f)) + 0.22 * u * arc;
                        body.size = mix(0.90 * u, pig, ease(f));
                        body.feet = floor - u * (0.13 * (1. - f) + 0.72 * arc);
                        body.tilt = 12. * bell(f);
                        body.squash = 0.13 * bell((t - 0.25) / 0.15) - 0.07 * arc;
                        slide = 1. - ease((f - 0.23) / 0.77);
                        if f > 0.4 {
                            shadow = Some((home, floor, pig, arc * pig * 1.55));
                        }
                    }
                }
            }
            Shake => {
                let shake = wave(5.5 * t) * bell(t).sqrt();
                body.x += 0.065 * pig * shake;
                body.tilt = 8. * shake;
                body.squash = 0.13 * bell(t * 5.) + 0.048 * wave(11. * t) * bell(t);
            }
            Dry => {
                body.tilt = 4. * wave(t * 2.) * bell(t);
                body.squash = 0.055 * wave(t * 4.) * bell(t);
            }
            Shine => {
                body.feet -= pig * 0.046 * bell(t * 2.);
                body.squash = -0.035 * bell(t * 2.);
            }
        }
        let mut frame = Self {
            body,
            back: vec![],
            front: vec![],
            hit: body.rect(),
            shadow,
        };
        if matches!(scene, Slide | Dive | Close | Shower | Exit) {
            let size = u * 1.38 * (0.32 + 0.68 * slide);
            let x = mix(2., left - 0.69 * u, slide) + size * 0.5;
            let y = (floor - size * 0.945).min(layout.height - size - 1.);
            let alpha = ease(slide * 4.);
            let tub = (x - size * 0.5, y, size, size);
            frame.back.push(Layer {
                art: Back,
                rect: tub,
                degrees: 0.,
                alpha,
            });
            let w = size * (0.085 + 0.745 * curtain) * (1. - 0.045 * bounce);
            let h = size * (0.60 + 0.022 * bounce);
            let fabric = Layer {
                art: Curtain,
                rect: (
                    x + size * (0.415 + sway * 0.041) - w,
                    y + size * 0.105,
                    w,
                    h,
                ),
                degrees: -3.2 * sway,
                alpha,
            };
            if curtain > 0. {
                frame.front.push(fabric);
            } else {
                frame.back.push(fabric);
            }
            if curtain > 0.5 {
                frame.hit = fabric.rect;
            }
            frame.front.push(Layer {
                art: Front,
                rect: tub,
                degrees: 0.,
                alpha,
            });
            if curtain > 0. {
                frame.front.push(Layer {
                    art: Nozzle,
                    rect: tub,
                    degrees: 0.,
                    alpha,
                });
            }
            if scene == Shower {
                frame.shower(t, tub);
            }
            if let Some(age) = splash {
                frame.splash(age / 0.47, tub);
            }
        }
        match scene {
            Shake => frame.shake(t, home, floor, pig),
            Dry => frame.dry(t, home, floor, pig),
            Shine => frame.shine(t, home, floor, pig),
            _ => {}
        }
        Some(frame)
    }

    pub fn dress_bounds(&self, mask: &SkinMask) -> Rect {
        let (x, y, w, h) = self.body.rect();
        let n = mask.extent as f32;
        (
            x + mask.left * w / n,
            y + mask.top * h / n,
            (mask.right - mask.left) * w / n,
            (mask.bottom - mask.top) * h / n,
        )
    }
    pub fn pose(&self, pig: f32) -> (f32, f32, Transform) {
        let (x, y, w, h) = self.body.rect();
        (
            x + (w - pig) * 0.5,
            y + (h - pig) * 0.5,
            Transform {
                sx: w / pig,
                sy: h / pig,
                degrees: self.body.tilt,
                ..Default::default()
            },
        )
    }
}

#[cfg(test)]
mod tests;
