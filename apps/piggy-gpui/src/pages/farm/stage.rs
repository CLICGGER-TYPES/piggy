use super::scene::{Spot, background, big_spot, crop_art, plot_at, small_spot};
use super::*;
use gpui::{Animation, AnimationExt};
use std::f32::consts::TAU;

const BIG_ORIGIN: (f32, f32) = (16., 66.);
const SMALL_ORIGIN: (f32, f32) = (14., 78.);

fn target(big: bool, x: f32, y: f32) -> Option<usize> {
    if big {
        plot_at(x - BIG_ORIGIN.0, y - BIG_ORIGIN.1)
    } else {
        (0..6).find(|&i| {
            let s = small_spot(i);
            (x - SMALL_ORIGIN.0 - s.x).abs() <= s.width / 2.
                && (y - SMALL_ORIGIN.1 - s.y).abs() <= s.height / 2.
        })
    }
}

fn rear_neighbor(big: bool, i: usize) -> Option<usize> {
    if big {
        (i >= 4 && !i.is_multiple_of(3)).then(|| i - 4)
    } else {
        i.checked_sub(2)
    }
}

// Equal x coordinates recur every two diagonals. Reserve a complete crown
// above the front crop without covering the stem immediately behind it.
fn plant_size(stage: u8, big: bool, constrained: bool, badge: bool) -> f32 {
    let size: f32 = match stage {
        0 => 30.,
        1 => 43.,
        2 => 52.,
        6 => 48.,
        _ => 65.,
    };
    let limit = match (big, constrained, badge) {
        (true, false, _) => 65.,
        (_, true, true) => 39.,
        (true, true, false) => 55.,
        (false, false, true) => 46.,
        (false, _, false) => 56.,
    };
    size.min(limit)
}

fn root_offset(big: bool) -> f32 {
    if big { 9. } else { 11. }
}

// Only the pointed tail overlaps the top leaves on the shallow wooden beds.
fn tip_overlap(big: bool) -> f32 {
    if big { 0. } else { 3. }
}

fn pest_key(kind: PestKind) -> &'static str {
    match kind {
        PestKind::Dry => "water",
        PestKind::Bug => "bug",
        PestKind::Weed => "weed",
    }
}

fn crown(pest: Option<PestKind>, x: f32, y: f32, i: usize, animate: bool) -> AnyElement {
    let (fill, edge) = match pest {
        Some(PestKind::Dry) => (0xf1fbff, 0x64afdf),
        Some(_) => (0xf7ffe4, 0x7fb035),
        None => (0xfff6c9, 0xd5a125),
    };
    let body = if let Some(kind) = pest {
        let key = pest_key(kind);
        art(
            &format!("status-icon-{key}.webp"),
            if key == "water" { 9. } else { 12. },
            12.,
        )
    } else {
        div()
            .text_size(px(11.))
            .line_height(px(13.))
            .text_color(rgb(0x815400))
            .child("收")
            .into_any_element()
    };
    let bubble = at(x - 10., y, 20., 17.)
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(fill))
        .border_1()
        .border_color(rgb(edge))
        .child(body)
        .child(
            at(7., 13., 5., 5.)
                .rounded_full()
                .bg(rgb(fill))
                .border_1()
                .border_color(rgb(edge)),
        );
    if !animate {
        return bubble.into_any_element();
    }
    bubble
        .with_animation(
            ("crop-crown", i),
            Animation::new(Duration::from_millis(2450)).repeat(),
            move |b, t| b.top(px(y - 0.8 * (1. + (t * TAU + i as f32 * 1.9).sin()))),
        )
        .into_any_element()
}

fn bed(p: Spot, big: bool, state: &str) -> Div {
    let prefix = if big { "big" } else { "small" };
    sprite(
        &format!("{prefix}-plot-{state}.webp"),
        p.x - p.width / 2.,
        p.y - p.height / 2.,
        p.width,
        p.height,
    )
}

impl PiggyPanel {
    pub(super) fn farm_stage(
        &self,
        farm: &Farm,
        now: i64,
        big: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ((x, y), w, h) = if big {
            (BIG_ORIGIN, 556., 458.)
        } else {
            (SMALL_ORIGIN, 264., 220.)
        };
        let bg = background(big, chrono::Local::now().hour(), raining(now));
        let mut stage = at(x, y, w, h)
            .rounded(px(16.))
            .overflow_hidden()
            .child(sprite(&bg, 0., 0., w, h));
        let mut plants = Vec::new();
        let mut crowns = Vec::new();
        let mut order: Vec<usize> = (0..if big { 18 } else { 6 }).collect();
        if big {
            order.sort_by_key(|i| i / 3 + i % 3);
        }
        for i in order {
            let p = if big { big_spot(i) } else { small_spot(i) };
            if i >= farm.unlocked {
                stage = stage.child(bed(p, big, "wild"));
                plants.push(sprite(
                    "big-sign-expand.webp",
                    p.x - 16.,
                    p.y - 25.,
                    32.,
                    33.,
                ));
                if i == farm.unlocked
                    && let Some(price) = farm.plot_price()
                {
                    plants.push(
                        at(p.x - 26., p.y - 34., 52., 17.)
                            .rounded_full()
                            .bg(rgb(0xfff7d4))
                            .border_1()
                            .border_color(rgb(0xd6ad43))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(3.))
                            .text_size(px(10.))
                            .child(farm_art("coin.webp", 11.))
                            .child(price.to_string()),
                    );
                }
                continue;
            }
            let view = farm.view(i, now);
            let dry = view
                .as_ref()
                .is_some_and(|v| v.pests.contains(&PestKind::Dry));
            stage = stage.child(bed(p, big, if dry { "dry" } else { "farmed" }));
            if self.farm_ui.selected == i {
                stage = stage.child(bed(p, big, "hover"));
            }
            let Some(v) = view else {
                if !big || self.farm_ui.selected == i {
                    plants.push(
                        at(p.x - 11., p.y - 11., 22., 22.)
                            .rounded_full()
                            .bg(gpui::rgba(0xfffbf2dd))
                            .flex()
                            .justify_center()
                            .items_center()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child("+"),
                    );
                }
                continue;
            };
            let Some(plot) = farm.plots[i].as_ref() else {
                continue;
            };
            let badge = v.ripe || !v.pests.is_empty();
            let behind = rear_neighbor(big, i).is_some_and(|j| !big || farm.plots[j].is_some());
            let size = plant_size(v.stage, big, behind, badge);
            let height = if v.stage == 0 { size * 0.61 } else { size };
            let root = p.y + root_offset(big);
            plants.push(sprite(
                &crop_art(&plot.crop, v.stage),
                p.x - size / 2.,
                root - height,
                size,
                height,
            ));
            for pest in [PestKind::Bug, PestKind::Weed] {
                if v.pests.contains(&pest) {
                    let dx = if pest == PestKind::Bug { 16. } else { -32. };
                    plants.push(sprite(
                        &format!("{}.webp", pest_key(pest)),
                        p.x + dx,
                        root - 16.,
                        17.,
                        17.,
                    ));
                }
            }
            if badge {
                let visible = match v.stage {
                    1 => 0.67,
                    2 => 0.89,
                    _ => 1.,
                };
                let head = root - height * visible + tip_overlap(big);
                crowns.push(crown(
                    if v.ripe {
                        None
                    } else {
                        v.pests.first().copied()
                    },
                    p.x,
                    head - 17.,
                    i,
                    self.view.anim_intensity > 0,
                ));
            }
        }
        stage
            .children(plants)
            .children(crowns)
            .children(helpers_anim::patrol(
                farm,
                big,
                self.view.anim_intensity > 0,
            ))
            .child(
                at(0., 0., w, h)
                    .rounded(px(16.))
                    .border_2()
                    .border_color(rgb(0xcfbfa2)),
            )
            .id("farm-field")
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                let pos = event.position();
                if let Some(index) = target(big, pos.x.into(), pos.y.into()) {
                    this.farm_ui.selected = index;
                    this.use_plot(index, big, cx);
                }
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_account_for_stage_origin_in_both_windows() {
        for big in [false, true] {
            let (x, y) = if big { BIG_ORIGIN } else { SMALL_ORIGIN };
            for i in 0..if big { 18 } else { 6 } {
                let p = if big { big_spot(i) } else { small_spot(i) };
                assert_eq!(target(big, p.x + x, p.y + y), Some(i));
                if let Some(behind) = rear_neighbor(big, i) {
                    let q = if big {
                        big_spot(behind)
                    } else {
                        small_spot(behind)
                    };
                    assert!((p.x - q.x).abs() < 0.01);
                    let crown_top = p.y + root_offset(big) - plant_size(5, big, true, true) - 19.
                        + tip_overlap(big);
                    let rear_edge = q.y + if big { root_offset(big) } else { q.height / 2. };
                    assert!(crown_top >= rear_edge);
                }
                assert!(p.y + root_offset(big) - plant_size(5, big, false, true) - 19. > 0.);
            }
        }
    }
}
