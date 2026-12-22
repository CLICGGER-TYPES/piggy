//! A field-local animation. Helpers are decorative children of the plot click target.
use super::scene::{big_spot, small_spot};
use super::*;
use piggy_core::farm::HELPER_TIERS;
use std::f32::consts::TAU;

// Adjacent plots, including the return leg. Skip plots that haven't been bought.
const SMALL: [usize; 6] = [0, 1, 3, 5, 4, 2];
const BIG: [usize; 18] = [0, 1, 2, 5, 4, 7, 8, 11, 10, 13, 14, 17, 16, 15, 12, 9, 6, 3];
const WORK: f32 = 1.9;
const LEG: f32 = WORK + 2.6;
const TOOLS: [&str; 3] = ["tool-can.webp", "tool-sickle.webp", "fert-1.webp"];

#[derive(gpui::IntoElement)]
pub(super) struct Patrol {
    route: Vec<usize>,
    count: usize,
    big: bool,
    animate: bool,
}

pub(super) fn patrol(farm: &Farm, big: bool, animate: bool) -> Option<Patrol> {
    if !farm.helper.hired || farm.unlocked == 0 {
        return None;
    }
    let order = if big { &BIG[..] } else { &SMALL[..] };
    Some(Patrol {
        route: order
            .iter()
            .copied()
            .filter(|&i| i < farm.unlocked)
            .collect(),
        // The existing save represents the three hires as zero-based helper tiers.
        count: (usize::from(farm.helper.level) + 1).min(HELPER_TIERS.len()),
        big,
        animate,
    })
}

struct Pose {
    x: f32,
    y: f32,
    tilt: f32,
    tool: Option<&'static str>,
}

impl Patrol {
    fn pose(&self, index: usize, seconds: f32) -> Pose {
        let n = self.route.len();
        let t = if self.animate {
            seconds + index as f32 * 1.35
        } else {
            0.
        };
        let step = (t / LEG) as usize + n * index / self.count;
        let spot = if self.big { big_spot } else { small_spot };
        let from = spot(self.route[step % n]);
        let to = spot(self.route[(step + 1) % n]);
        let p = ((t % LEG - WORK) / (LEG - WORK)).max(0.);
        let progress = p * p * (3. - 2. * p);
        let stride = (p * TAU * 4.).sin();
        let dx = to.x - from.x;
        let dy = to.y - from.y;
        Pose {
            x: from.x + dx * progress + if self.big { 29. } else { 34. },
            y: from.y + dy * progress + 5. - stride.abs() * 2.4,
            tilt: 0.09 * stride + dx.signum() * (p * TAU * 0.5).sin() * 0.13,
            tool: (p == 0. && self.animate).then_some(TOOLS[step % TOOLS.len()]),
        }
    }

    fn helper(&self, index: usize, seconds: f32) -> Div {
        let pose = self.pose(index, seconds);
        let size = if self.big { 36. } else { 30. };
        let pig = crate::pages::ext_art::load("farm/tab-icon-helper.webp");
        let mut body = at(pose.x - size / 2., pose.y - size / 2., size, size)
            .child(
                at(3., size - 6., size - 6., 6.)
                    .rounded_full()
                    .bg(gpui::rgba(0x5b321c55)),
            )
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Some(image) = pig {
                            let sprite = gpui::ObjectFit::Contain.get_bounds(bounds, image.size(0));
                            let _ = window.paint_image_rotated(
                                sprite,
                                image,
                                bounds.center(),
                                gpui::Radians(pose.tilt),
                            );
                        }
                    },
                )
                .size_full(),
            );
        if let Some(tool) = pose.tool {
            body = body.child(
                at(size - 10., -16. + (seconds * 5.).sin(), 21., 21.)
                    .rounded_full()
                    .bg(rgb(0xfff9e9))
                    .border_1()
                    .border_color(rgb(0xaf894d))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(farm_art(tool, 16.)),
            );
        }
        body
    }
}

impl gpui::RenderOnce for Patrol {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // GPUI releases this state and cancels its task when the stage unmounts.
        let seconds = if self.animate {
            let clock = window.use_state(cx, |_, cx| {
                let tick = cx.spawn(async move |clock, cx| {
                    loop {
                        Timer::after(Duration::from_millis(100)).await;
                        if clock.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                    }
                });
                (Instant::now(), tick)
            });
            clock.read(cx).0.elapsed().as_secs_f32()
        } else {
            0.
        };
        div()
            .absolute()
            .size_full()
            .children((0..self.count).map(|i| self.helper(i, seconds)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hires_and_upgrades_add_one_helper_on_both_fields() {
        let mut farm = Farm::default();
        let mut coins = 20_000;
        assert!(patrol(&farm, false, true).is_none());
        for count in 1..=3 {
            farm.hire_helper(&mut coins, 1).unwrap();
            for big in [false, true] {
                let group = patrol(&farm, big, true).unwrap();
                assert_eq!(group.count, count);
                assert!(group.route.iter().all(|&i| i < farm.unlocked));
                assert!(group.pose(0, 0.).tool.is_some());
                assert!(group.pose(0, WORK + 1.).tool.is_none());
            }
        }
    }

    #[test]
    fn patrols_walk_continuously_inside_each_field_including_the_return_leg() {
        let mut farm = Farm::default();
        farm.helper.hired = true;
        farm.helper.level = 2;
        for (big, w, h, unlocked) in [
            (false, 264., 220., 6),
            (true, 556., 458., 9),
            (true, 556., 458., 18),
        ] {
            farm.unlocked = unlocked;
            let group = patrol(&farm, big, true).unwrap();
            for i in 0..group.count {
                let mut previous = group.pose(i, 0.);
                let mut distance = 0.;
                for tick in 1..=(group.route.len() * 45) {
                    let pose = group.pose(i, tick as f32 * 0.1);
                    assert!((18. ..=w - 29.).contains(&pose.x));
                    assert!((35. ..=h - 18.).contains(&pose.y));
                    let delta = (pose.x - previous.x).hypot(pose.y - previous.y);
                    assert!(delta < 11.);
                    distance += delta;
                    previous = pose;
                }
                assert!(distance > 300.);
            }
        }
    }
}
