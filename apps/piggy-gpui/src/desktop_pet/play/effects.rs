use super::*;

#[derive(Clone, Copy)]
pub(super) struct Particle {
    pub art: Art,
    pub rect: Rect,
    pub alpha: f32,
}

impl Particle {
    fn at(art: Art, x: f32, y: f32, d: f32, alpha: f32) -> Self {
        Self {
            art,
            rect: (x - d * 0.5, y - d * 0.5, d, d),
            alpha,
        }
    }

    pub fn fit(&mut self, layout: PetLayout) {
        let (x, y, w, h) = &mut self.rect;
        *x = x.clamp(1., layout.host_width - *w - 1.);
        *y = y.clamp(1., layout.height - *h - 1.);
    }
}

pub(super) fn cheer(out: &mut Vec<Particle>, host: Actor, t: f32) {
    out.push(Particle::at(
        Art::Heart,
        host.cx + 0.2 * host.size,
        host.center().1 - (0.48 + 0.28 * t) * host.size,
        0.24 * host.size,
        hop(t),
    ));
}

pub(super) fn orbit(out: &mut Vec<Particle>, x: f32, floor: f32, u: f32, t: f32) {
    for (i, art) in [Art::Star, Art::Heart, Art::Star, Art::Heart, Art::Star]
        .into_iter()
        .enumerate()
    {
        let p = (t * 2.5 + i as f32 * 0.4).fract();
        let side = (i as f32 - 2.) * 0.42;
        let a = hop(p) * ease(t * 9.).min(ease((1. - t) * 9.));
        out.push(Particle::at(
            art,
            x + (side + 0.08 * (PI * p).sin()) * u,
            floor - (0.86 + 0.47 * p + 0.14 * (1. - side.abs())) * u,
            (0.105 + 0.095 * a) * u,
            a,
        ));
    }
}

pub(super) fn burst(out: &mut Vec<Particle>, x: f32, y: f32, u: f32, impact: f32, bump: bool) {
    if !(-0.052..0.52).contains(&impact) {
        return;
    }
    let p = (impact + 0.052) / 0.572;
    let a = ease(p * 9.) * (1. - ease((p - 0.36) / 0.64));
    let size = if bump { u } else { u * 0.78 };
    out.push(Particle::at(
        Art::Ring,
        x,
        y,
        size * (0.30 + 0.62 * ease(p)),
        a,
    ));
    if bump {
        out.push(Particle::at(
            Art::Impact,
            x,
            y,
            size * (0.43 + 0.35 * hop(p)),
            a,
        ));
    }
    for (side, art) in [(-1., Art::Star), (0., Art::Heart), (1., Art::Heart)] {
        let fly = 1. - (1. - p).powi(3);
        out.push(Particle::at(
            art,
            x + side * (0.15 + fly * 0.29) * size,
            y - (0.34 + 0.53 * fly - 0.18 * side.abs() + 0.07 * hop(p)) * size,
            (if side == 0. { 0.28 } else { 0.20 }) * size,
            a,
        ));
    }
}

pub(super) fn sweat(out: &mut Vec<Particle>, friend: Actor, u: f32, t: f32) {
    let age = t * 1.45;
    for (start, dx, d) in [
        (0., -0.22, 0.30),
        (0.14, -0.47, 0.21),
        (0.36, -0.12, 0.24),
        (0.56, 0.32, 0.23),
    ] {
        let p = ((age - start) / 0.58).clamp(0., 1.);
        let a = ease(5. * p) * (1. - ease((p - 0.62) / 0.38));
        out.push(Particle::at(
            Art::Sweat,
            friend.cx + dx * u,
            friend.center().1 - (0.53 + 0.20 * hop(p) - 0.15 * p) * u,
            d * u,
            a,
        ));
    }
}
