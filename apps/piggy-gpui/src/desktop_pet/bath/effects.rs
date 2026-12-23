use super::*;

impl Frame {
    fn particle(&mut self, art: Art, center: (f32, f32), size: f32, degrees: f32, alpha: f32) {
        if alpha > 0.01 && size > 0. {
            self.front.push(Layer {
                art,
                rect: centered(center.0, center.1, size, size),
                degrees,
                alpha,
            });
        }
    }

    pub(super) fn splash(&mut self, t: f32, (x, y, d, _): Rect) {
        if t >= 1. {
            return;
        }
        for i in 0..10 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let f = i as f32 / 10.;
            let px = x + d * (0.50 + side * (0.17 + 0.25 * t));
            let py = y + d * (0.59 - (0.60 + f) * t * (1. - t));
            self.particle(
                if i % 3 == 0 { Drop } else { Bubble },
                (px, py),
                d * (0.047 + 0.06 * f),
                side * 30.,
                1. - ease(t),
            );
        }
    }

    pub(super) fn shower(&mut self, t: f32, (x, y, d, _): Rect) {
        let alpha = bell(t).min(0.23) / 0.23;
        for i in 0..5 {
            let dx = 0.065 + i as f32 * 0.054;
            for j in 0..3 {
                let f = (5.5 * t + i as f32 * 0.36 + j as f32 / 3.).fract();
                let px = x + d * (0.21 + dx * f + i as f32 * 0.012);
                let py = y + d * (0.245 + 0.24 * f + 0.11 * f * f);
                let w = d * 0.023;
                self.front.push(Layer {
                    art: Drop,
                    rect: centered(px, py, w, w * 2.65),
                    degrees: -(dx / (0.24 + 0.22 * f)).atan().to_degrees(),
                    alpha: alpha * bell(f).sqrt() * 0.85,
                });
            }
        }
        for i in 0..11 {
            let k = i as f32;
            let f = (t * (1.6 + 0.17 * (i % 4) as f32) + k * 0.618).fract();
            let px = x + d * (0.11 + 0.078 * k + 0.038 * wave(f + k));
            let py = y + d * (0.32 - f * 0.57);
            self.particle(
                Bubble,
                (px, py),
                d * (0.065 + 0.023 * (i % 4) as f32) * (0.6 + 0.5 * f),
                0.,
                alpha * bell(f).sqrt(),
            );
        }
    }

    pub(super) fn shake(&mut self, t: f32, x: f32, y: f32, p: f32) {
        for i in 0..22 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let k = ((i * 7) % 11) as f32 / 10.;
            let f = (t - 0.25 * ((i * 5) % 13) as f32 / 13.) / 0.74;
            if !(0.0..1.).contains(&f) {
                continue;
            }
            // Cast a fan from the whole silhouette, including the crown.
            // Lower jets have a shorter flight before gravity takes over.
            let angle = (0.09 + 1.98 * k) + side * 0.04;
            let speed = 0.31 + 0.065 * wave(i as f32 * 0.38);
            let dx = angle.sin() * (0.32 + speed * f);
            let dy = 0.49 + angle.cos() * (0.345 + 0.37 * f) + 0.94 * f * (1. - f) - 0.17 * f * f;
            let size = p * (0.065 + 0.019 * (i % 4) as f32);
            self.particle(
                Drop,
                (x + side * p * dx, y - dy * p),
                size,
                side * (angle.to_degrees() + f * 68.),
                bell(f).sqrt(),
            );
        }
    }

    pub(super) fn dry(&mut self, t: f32, x: f32, y: f32, p: f32) {
        let alpha = ease(t * 9.) * ease((1. - t) * 6.);
        let dx = 0.25 * wave(1.7 * t) + 0.078 * wave(5. * t);
        let dy = 0.88 - 0.48 * ease(t) + 0.064 * wave(4. * t);
        self.front.push(Layer {
            art: Towel,
            rect: centered(x + dx * p, y - p * dy, p * 0.63, p * 0.394),
            degrees: 17. * wave(3.5 * t) - 6.,
            alpha,
        });
    }

    pub(super) fn shine(&mut self, t: f32, x: f32, y: f32, p: f32) {
        for (i, (dx, dy, size)) in [
            (-0.51, 0.75, 0.29),
            (0.43, 0.96, 0.25),
            (-0.20, 1.08, 0.19),
            (0.565, 0.39, 0.29),
            (-0.49, 0.25, 0.21),
            (0.12, 1.045, 0.16),
            (0.27, 0.13, 0.19),
        ]
        .into_iter()
        .enumerate()
        {
            let phase = i as f32;
            let a = ease((t - phase * 0.034) * 9.) * ease((1. - t) * 5.);
            let glow = 0.5 + 0.5 * wave(2.8 * t - phase * 0.39);
            let radius = p * size * (0.56 + 0.54 * glow) * a;
            self.particle(
                Star,
                (x + dx * p, (y - p * (dy + 0.07 * t)).max(radius * 0.65)),
                radius,
                12. * wave(t + phase),
                a * (0.58 + 0.42 * glow),
            );
        }
    }
}
