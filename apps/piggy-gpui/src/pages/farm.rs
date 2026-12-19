//! Both farm views share one save, with explicit canvas-local coordinates.
use crate::*;
use chrono::{Datelike, Timelike};
use gpui::prelude::*;
use piggy_core::farm::{CROPS, FERTILIZERS, Farm, PLOT_PRICE, PestKind, raining};
mod actions;
mod controls;
mod drawer;
mod scene;
#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Plots,
    Seeds,
    Barn,
    Tools,
}

#[derive(Default)]
pub(crate) struct FarmUi {
    tab: Tab,
    seed: usize,
    quantity: u32,
    drawer_page: usize,
    confirm: Option<usize>,
    drawer_big: bool,
    hand: Hand,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Hand {
    #[default]
    Auto,
    Seed(usize),
    Care,
    Fert(usize),
    Shovel,
}

impl FarmUi {
    pub(crate) fn tab_index(&self) -> usize {
        self.tab as usize
    }
}
fn countdown(ms: i64) -> String {
    let seconds = (ms.max(0) as u64).div_ceil(1000);
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .flex_none()
}
fn art(name: &str, w: f32, h: f32) -> AnyElement {
    // Img derives its aspect ratio from the source, even on a sized parent.
    // Paint at the design bounds so wood frames can stretch without moving controls.
    let image = crate::pages::ext_art::load(&format!("farm/{name}"));
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if let Some(image) = image {
                let _ = window.paint_image(bounds, Default::default(), image, 0, false);
            }
        },
    )
    .w(px(w))
    .h(px(h))
    .flex_none()
    .into_any_element()
}
fn farm_art(name: &str, edge: f32) -> AnyElement {
    art(name, edge, edge)
}
fn sprite(name: &str, x: f32, y: f32, w: f32, h: f32) -> Div {
    at(x, y, w, h).child(art(name, w, h))
}
fn row() -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.))
        .flex_none()
}

fn light_at(hour: u32) -> &'static str {
    match hour {
        5..=7 => "dawn",
        8..=16 => "day",
        17..=19 => "dusk",
        _ => "night",
    }
}

impl PiggyPanel {
    pub(crate) fn render_farm_window(&self, cx: &mut Context<Self>, big: bool) -> AnyElement {
        let Some(save) = &self.save else {
            return div().child("存档不可用").into_any_element();
        };
        let now = now_ms();
        let mut farm = save.farm.clone();
        farm.settle_helper(now);
        let date = chrono::Local::now();
        let light = light_at(date.hour());
        let weather = if raining(now) { "rain" } else { "sunny" };
        let kind = if big { "big" } else { "small" };
        let (w, h) = if big { (900., 600.) } else { (292., 520.) };
        let bg = format!("bg-{kind}-{light}-{weather}.webp");
        let mut canvas = div()
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_none()
            .overflow_hidden()
            .text_size(px(13.))
            .line_height(px(17.))
            .text_color(rgb(0x593416))
            .bg(rgb(0x93bf51))
            .when(!big, |d| d.rounded(px(18.)))
            .child(if big {
                sprite(&bg, 0., 0., w, h)
            } else {
                sprite(&bg, -51., 0., 394., 427.)
            });
        let (x, y, edge) = if big {
            (97., 229., 80.)
        } else {
            (116., 96., 54.)
        };
        canvas = canvas
            .child(
                at(x + 4., y + edge - 11., edge - 8., 12.)
                    .rounded_full()
                    .bg(gpui::rgba(0x41281445)),
            )
            .child(at(x, y, edge, edge).child(self.pig_portrait(edge)));
        if big {
            // The top edge doubles as a drag handle on client-decorated windows.
            canvas = canvas.child(
                at(30., 101., 840., 16.)
                    .cursor_move()
                    .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                        window.start_window_move()
                    }),
            );
        }
        let mut plots: Vec<_> = (0..if big { 18 } else { 6 }).collect();
        plots.sort_by_key(|i| i / 3 + i % 3);
        for i in plots {
            canvas = canvas.child(self.draw_plot(&farm, i, now, big, cx));
        }
        let season = match date.month() {
            3..=5 => "春",
            6..=8 => "夏",
            9..=11 => "秋",
            _ => "冬",
        };
        let sky = if weather == "rain" {
            "rain"
        } else if light == "night" {
            "night"
        } else {
            "sunny"
        };
        canvas = canvas
            .child(self.scoreboard(&farm, season, sky, big, cx))
            .child(self.toolbar(&farm, now, big, cx));
        if self.farm_ui.tab != Tab::Plots && self.farm_ui.drawer_big == big {
            canvas = canvas.child(self.farm_drawer(&farm, big, cx));
        } else if let Some(message) = &self.notice {
            canvas = canvas.child(
                at(8., if big { 470. } else { 386. }, w - 16., 24.)
                    .flex()
                    .justify_center()
                    .child(
                        row()
                            .rounded_full()
                            .px(px(10.))
                            .bg(gpui::rgba(0x39220be8))
                            .text_color(rgb(0xfff6cd))
                            .text_size(px(12.))
                            .truncate()
                            .child(message.clone()),
                    ),
            );
        }
        canvas.into_any_element()
    }

    fn draw_plot(
        &self,
        farm: &Farm,
        i: usize,
        now: i64,
        big: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (x, y, w, h) = if big {
            let pos = scene::big_spot(i);
            (
                pos.left * 900.,
                pos.top * 600.,
                pos.width * 900.,
                pos.height * 600.,
            )
        } else {
            (
                13. + (i % 2) as f32 * 136.,
                163. + (i / 2) as f32 * 81.,
                130.,
                59.,
            )
        };
        let locked = i >= farm.unlocked;
        let view = farm.view(i, now);
        let dry = view
            .as_ref()
            .is_some_and(|v| v.pests.contains(&PestKind::Dry));
        let kind = if big { "big" } else { "small" };
        let soil = if locked {
            "wild"
        } else if dry {
            "dry"
        } else {
            "farmed"
        };
        let mut plot =
            at(x, y, w, h).child(sprite(&format!("{kind}-plot-{soil}.webp"), 0., 0., w, h));
        let mut title = format!("第 {} 块地", i + 1);
        let mut desc = if locked {
            format!("开垦需要 {PLOT_PRICE} 金币")
        } else {
            format!("播种{}", CROPS[self.farm_ui.seed].label)
        };
        if locked {
            let size = if i == farm.unlocked { 43. } else { 29. };
            plot = plot.child(sprite(
                "big-sign-expand.webp",
                (w - size) / 2.,
                h * 0.55 - size,
                size,
                size,
            ));
        } else if let (Some(p), Some(v)) = (&farm.plots[i], view.as_ref()) {
            let name = scene::crop_art(&p.crop, v.stage, v.ripe, v.withered);
            let size = if big { 67. } else { 70. };
            if let Some(c) = CROPS.iter().find(|c| c.key == p.crop) {
                title = format!("{} · 第{}季", c.label, p.season);
                desc = if v.withered {
                    "已枯萎，点击清理".into()
                } else if v.ripe {
                    format!("成熟 · 可收获 {} 个", v.yield_n)
                } else {
                    format!("距成熟 {}", countdown(v.remaining_ms))
                };
                if !v.ripe && !v.withered {
                    let ratio = 1. - v.remaining_ms as f32 / (c.hours * 3600000) as f32;
                    plot = plot.child(
                        at(w * 0.5 - 21., h * 0.78, 42., 4.)
                            .rounded_full()
                            .bg(rgb(0x563214))
                            .child(
                                div()
                                    .rounded_full()
                                    .w(px(42. * ratio.clamp(0., 1.)))
                                    .h(px(4.))
                                    .bg(rgb(0xc6eb69)),
                            ),
                    );
                }
            }
            plot = plot.child(sprite(&name, (w - size) / 2., h * 0.62 - size, size, size));
            if v.ripe {
                plot = plot.child(
                    at(w * 0.69, 4., 23., 19.)
                        .rounded_full()
                        .bg(rgb(0xffdf57))
                        .border_1()
                        .border_color(rgb(0x966327))
                        .text_center()
                        .text_size(px(11.))
                        .child("收"),
                );
            }
            for (j, pest) in v.pests.iter().enumerate() {
                let icon = match pest {
                    PestKind::Dry => "plot-bubble-water.webp",
                    PestKind::Bug => "bug.webp",
                    PestKind::Weed => "weed.webp",
                };
                plot = plot.child(sprite(icon, 12. + j as f32 * 18., h * 0.36, 23., 23.));
            }
        }
        let hover = format!("{kind}-plot-hover.webp");
        plot.child(
            at(0., 0., w, h)
                .id(("plot", i))
                .occlude()
                .cursor_pointer()
                .child(
                    sprite(&hover, 0., 0., w, h)
                        .opacity(0.)
                        .group_hover("plot", |s| s.opacity(0.5)),
                )
                .group("plot")
                .tooltip(super::hover::Preview::new(title, vec![desc]).tooltip())
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    cx.stop_propagation();
                    let position = event.position();
                    let target = if big {
                        scene::plot_at(position.x.into(), position.y.into())
                    } else {
                        Some(i)
                    };
                    if let Some(index) = target {
                        this.use_plot(index, big, cx);
                    }
                })),
        )
        .into_any_element()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_countdown_uses_milliseconds_and_full_hours() {
        assert_eq!(countdown(14 * 3_600_000), "14:00:00");
        assert_eq!(countdown(1), "00:00:01");
        assert_eq!(countdown(-1), "00:00:00");
    }
}
