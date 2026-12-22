//! Work-area coordinates and velocities are in logical pixels, independent of the window scale.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const SAMPLE_TAIL: Duration = Duration::from_millis(110);
const IDLE: Duration = Duration::from_millis(80);
const THROW_MIN: f32 = 180.;
const THROW_MAX: f32 = 2200.;
const HZ: u32 = 120;
const STEP: f32 = 1. / HZ as f32;
const MAX_STEPS: u32 = HZ * 3500 / 1000;
const GRAVITY: f32 = 2400.;
const AIR_DRAG: f32 = 0.12;
const RESTITUTION: f32 = 0.52;
const FLOOR_FRICTION: f32 = 0.82;
const LAND_VY: f32 = 520.;
const DIZZY_IMPACT: f32 = 1250.;
const WALL_DIZZY: f32 = 1100.;
const STRONG_IMPACT: f32 = 600.;

#[derive(Default)]
pub(super) struct VelocitySamples(VecDeque<(Instant, f32, f32)>);

impl VelocitySamples {
    pub(super) fn push(&mut self, now: Instant, x: f32, y: f32) {
        // Polls and button-up events at an unchanged position must not restart the idle timer.
        if let Some(&(last, px, py)) = self.0.back() {
            if now < last || (x == px && y == py) {
                return;
            }
            if now == last {
                self.0.pop_back();
            }
        }
        while self
            .0
            .front()
            .is_some_and(|&(t, ..)| now.duration_since(t) > SAMPLE_TAIL)
        {
            self.0.pop_front();
        }
        self.0.push_back((now, x, y));
    }

    pub(super) fn velocity(&self, now: Instant) -> (f32, f32) {
        let Some(&(end, x, y)) = self.0.back() else {
            return (0., 0.);
        };
        if now.saturating_duration_since(end) > IDLE {
            return (0., 0.);
        }
        let Some(&(start, sx, sy)) = self
            .0
            .iter()
            .find(|&&(t, ..)| now.saturating_duration_since(t) <= SAMPLE_TAIL)
        else {
            return (0., 0.);
        };
        let dt = end.duration_since(start).as_secs_f32();
        if dt < 0.001 {
            return (0., 0.);
        }
        ((x - sx) / dt, (y - sy) / dt)
    }
}

pub(super) struct ThrowFlight {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) vx: f32,
    pub(super) vy: f32,
    pub(super) landed: bool,
    pub(super) pending_dizzy: bool,
    bounds: [f32; 4],
    strong_hits: u32,
    squash: f32,
    steps: u32,
    elapsed: f64,
}

impl ThrowFlight {
    /// The caller has already inset [left, top, right, bottom] for the visible body.
    pub(super) fn new(x: f32, y: f32, mut vx: f32, mut vy: f32, bounds: [f32; 4]) -> Option<Self> {
        let [left, top, right, floor] = bounds;
        let speed = vx.hypot(vy);
        if ![x, y, speed, left, top, right, floor]
            .into_iter()
            .all(f32::is_finite)
            || speed < THROW_MIN
            || left >= right
            || top >= floor
        {
            return None;
        }
        let scale = (THROW_MAX / speed).min(1.);
        vx *= scale;
        vy *= scale;
        let y = y.clamp(top, floor);
        if y >= floor - 2. && vy > -60. && vy.abs() < vx.abs() * 0.8 {
            vy = -(speed * 0.3).clamp(260., 900.);
            // Keep the kick while respecting the launch speed limit on fast horizontal flicks.
            let max_x = (THROW_MAX.powi(2) - vy.powi(2)).sqrt();
            vx = vx.clamp(-max_x, max_x);
        }
        Some(Self {
            x: x.clamp(left, right),
            y,
            vx,
            vy,
            bounds,
            landed: false,
            pending_dizzy: false,
            strong_hits: 0,
            squash: 0.,
            steps: 0,
            elapsed: 0.,
        })
    }

    pub(super) fn pose(&self) -> (f32, f32, f32) {
        let height = self.bounds[3] - self.y;
        let tilt = (self.vx * 0.012).clamp(-20., 20.).to_radians();
        (height, tilt, self.squash)
    }

    /// Coalesce multiple impacts within a render frame into one sound. The cap also
    /// bounds catch-up work after a stalled frame or a sleeping display.
    pub(super) fn advance(&mut self, dt_seconds: f32) -> bool {
        if self.landed || !dt_seconds.is_finite() || dt_seconds <= 0. {
            return false;
        }
        self.elapsed += f64::from(dt_seconds);
        let target = ((self.elapsed * f64::from(HZ)) as u32).min(MAX_STEPS);
        let mut hit = false;
        while self.steps < target && !self.landed {
            self.steps += 1;
            hit |= self.step();
        }
        if self.steps == MAX_STEPS && !self.landed {
            self.contact(self.vy.abs(), DIZZY_IMPACT);
            self.land();
            hit = true;
        }
        hit
    }

    fn step(&mut self) -> bool {
        let [left, top, right, floor] = self.bounds;
        let drag = (-AIR_DRAG * STEP).exp();
        self.squash = (self.squash - STEP / 0.14).max(0.);
        self.vx *= drag;
        self.vy = self.vy * drag + GRAVITY * STEP;
        self.x += self.vx * STEP;
        self.y += self.vy * STEP;
        let mut hit = false;
        if (self.x <= left && self.vx < 0.) || (self.x >= right && self.vx > 0.) {
            self.x = self.x.clamp(left, right);
            self.contact(self.vx.abs(), WALL_DIZZY);
            self.vx *= -RESTITUTION;
            hit = true;
        }
        if self.y <= top && self.vy < 0. {
            self.y = top;
            self.contact(-self.vy, WALL_DIZZY);
            self.vy *= -RESTITUTION;
            hit = true;
        } else if self.y >= floor {
            self.y = floor;
            self.contact(self.vy, DIZZY_IMPACT);
            if self.vy >= LAND_VY {
                self.vy *= -RESTITUTION;
                self.vx *= FLOOR_FRICTION;
            } else {
                self.land();
            }
            hit = true;
        }
        hit
    }

    fn contact(&mut self, impact: f32, threshold: f32) {
        self.strong_hits += u32::from(impact >= STRONG_IMPACT);
        self.pending_dizzy |= impact >= threshold || self.strong_hits >= 3;
        self.squash = self.squash.max(((0.04 + impact / 9000.) / 0.18).min(1.));
    }

    fn land(&mut self) {
        self.landed = true;
        self.y = self.bounds[3];
        self.vx = 0.;
        self.vy = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: [f32; 4] = [-1000., -500., 1000., 800.];

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn samples_follow_recent_screen_motion_but_ignore_a_paused_release() {
        let mut samples = VelocitySamples::default();
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        samples.push(t, -400., 200.);
        samples.push(at(120), 80., 60.);
        samples.push(at(160), 100., 50.);
        samples.push(at(200), 120., 40.);
        let (vx, vy) = samples.velocity(at(210));
        close(vx, 500.);
        close(vy, -250.);
        samples.push(at(285), 120., 40.);
        assert_eq!(samples.velocity(at(285)), (0., 0.));
        samples.push(at(500), 900., 900.);
        assert_eq!(samples.velocity(at(500)), (0., 0.));
    }

    #[test]
    fn launch_threshold_cap_and_floor_kick() {
        assert!(ThrowFlight::new(0., 0., 179., 0., AREA).is_none());
        assert!(ThrowFlight::new(0., 0., 200., 0., [0.; 4]).is_none());
        let f = ThrowFlight::new(0., 0., 3000., -4000., AREA).unwrap();
        close(f.vx, 1320.);
        close(f.vy, -1760.);
        close(f.pose().0, 800.);
        let f = ThrowFlight::new(0., 798., -180., 0., AREA).unwrap();
        close(f.vy, -260.);
        let mut f = ThrowFlight::new(0., 800., 6000., 0., AREA).unwrap();
        close(f.vy, -900.);
        close(f.vx.hypot(f.vy), THROW_MAX);
        close(f.pose().1, 20_f32.to_radians());
        assert!(!f.advance(STEP));
        assert!(f.y < 800.);
        let f = ThrowFlight::new(0., 800., 300., 800., AREA).unwrap();
        close(f.vy, 800.);
    }

    #[test]
    fn fixed_ticks_are_independent_of_presentation_rate() {
        let mut a = ThrowFlight::new(0., 0., 540., 250., AREA).unwrap();
        let mut b = ThrowFlight::new(0., 0., 540., 250., AREA).unwrap();
        for _ in 0..30 {
            a.advance(STEP * 2.);
        }
        b.advance(0.5);
        assert_eq!(a.steps, 60);
        close(a.x, b.x);
        close(a.y, b.y);
        assert!(a.vx < 540. && a.vy > 250.);
    }

    #[test]
    fn sides_ceiling_and_floor_reflect_normal_speed_and_squash() {
        let drag = (-AIR_DRAG * STEP).exp();
        for sign in [-1., 1.] {
            let mut f = ThrowFlight::new(999. * sign, 0., 1150. * sign, 0., AREA).unwrap();
            assert!(f.advance(STEP));
            close(f.x, 1000. * sign);
            close(f.vx, -sign * 1150. * drag * RESTITUTION);
            assert!(f.pending_dizzy && !f.landed);
            assert!(f.pose().2 > 0.);
            f.advance(0.15);
            close(f.pose().2, 0.);
        }
        let mut f = ThrowFlight::new(0., -499., 250., -900., AREA).unwrap();
        assert!(f.advance(STEP));
        close(f.y, -500.);
        close(f.vy, (900. * drag - GRAVITY * STEP) * RESTITUTION);
        close(f.vx, 250. * drag);
        assert!(!f.pending_dizzy);
        let mut f = ThrowFlight::new(0., 799., 250., 1300., AREA).unwrap();
        assert!(f.advance(STEP));
        close(f.vy, -(1300. * drag + GRAVITY * STEP) * RESTITUTION);
        close(f.vx, 250. * drag * FLOOR_FRICTION);
        assert!(f.pending_dizzy && !f.landed);
        f.advance(2.);
        assert!(f.landed && f.pending_dizzy);
        assert!(!f.advance(STEP));
        assert_eq!((f.vx, f.vy, f.y), (0., 0., 800.));
    }

    #[test]
    fn three_subthreshold_impacts_accumulate_but_gentle_arc_stays_clear() {
        let mut f = ThrowFlight::new(999., 799., 1000., 1190., AREA).unwrap();
        f.advance(STEP);
        assert_eq!(f.strong_hits, 2);
        assert!(!f.pending_dizzy);
        f.advance(1.);
        assert_eq!(f.strong_hits, 3);
        assert!(f.pending_dizzy && f.landed);
        let mut gentle = ThrowFlight::new(200., 800., 320., 0., AREA).unwrap();
        gentle.advance(0.5);
        assert!(gentle.landed && !gentle.pending_dizzy);
    }

    #[test]
    fn timeout_forces_landing_even_after_a_stall() {
        let mut f = ThrowFlight::new(0., 0., 300., -400., [0., 0., 4000., 30000.]).unwrap();
        f.advance(3.49);
        assert!(!f.landed);
        assert!(f.advance(0.02));
        assert_eq!(f.steps, MAX_STEPS);
        assert!(f.landed);
        assert_eq!((f.y, f.vx, f.vy), (30000., 0., 0.));
    }
}
