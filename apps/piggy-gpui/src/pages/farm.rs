//! Both farm views share one save, with explicit canvas-local coordinates.
use crate::*;
use chrono::Datelike;
use gpui::prelude::*;
use piggy_core::farm::{CROPS, Farm, PLOT_PRICE, PestKind, raining};
#[allow(dead_code)]
mod actions;
mod controls;
mod drawer;
#[allow(dead_code)]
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
    selected: usize,
}

#[allow(dead_code)]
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

impl PiggyPanel {
    pub(crate) fn render_farm_window(&self, cx: &mut Context<Self>, big: bool) -> AnyElement {
        let Some(save) = &self.save else {
            return div().child("存档不可用").into_any_element();
        };
        let now = now_ms();
        let mut farm = save.farm.clone();
        farm.settle_helper(now);
        let (w, h) = if big { (900., 600.) } else { (292., 472.) };
        let date = chrono::Local::now();
        let weather = if raining(now) { "rain" } else { "sunny" };
        let season = match date.month() {
            3..=5 => "春",
            6..=8 => "夏",
            9..=11 => "秋",
            _ => "冬",
        };
        let sky = if weather == "rain" { "rain" } else { "sunny" };
        let mut canvas = div()
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_none()
            .overflow_hidden()
            .text_size(px(13.))
            .line_height(px(17.))
            .text_color(rgb(0x593416))
            .bg(rgb(0xfcf8ee))
            .when(!big, |d| d.rounded(px(18.)));
        let stage = if big {
            at(16., 94., 868., 342.)
                .rounded(px(18.))
                .overflow_hidden()
                .border_1()
                .border_color(rgb(0xe5d9bf))
                .bg(rgb(0xfaf3e3))
                .child(sprite("paper-garden-wide.png", 0., 0., 868., 342.))
        } else {
            at(14., 73., 264., 177.)
                .rounded(px(18.))
                .overflow_hidden()
                .border_1()
                .border_color(rgb(0xe5d9bf))
                .bg(rgb(0xfaf3e3))
                .child(sprite("paper-garden-background.png", 0., 0., 264., 177.))
        };
        canvas = canvas.child(stage);
        if big {
            canvas = canvas.child(
                at(30., 101., 840., 16.)
                    .cursor_move()
                    .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                        window.start_window_move()
                    }),
            );
        }
        let mut plots: Vec<_> = (0..if big { 18 } else { 6 }).collect();
        for i in plots.drain(..) {
            canvas = canvas.child(self.draw_plot(&farm, i, now, big, cx));
        }
        canvas = canvas.child(self.scoreboard(&farm, season, sky, big, cx));
        canvas = canvas.child(self.plot_details(&farm, now, big, cx));
        canvas = canvas.child(self.toolbar(&farm, now, big, cx));
        if self.farm_ui.tab != Tab::Plots && self.farm_ui.drawer_big == big {
            canvas = canvas.child(self.farm_drawer(&farm, big, cx));
        } else if let Some(message) = &self.notice {
            canvas = canvas.child(
                at(8., if big { 555. } else { 343. }, w - 16., 24.)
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

    fn plot_details(&self, farm: &Farm, now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        let i = self.farm_ui.selected.min(farm.unlocked.saturating_sub(1));
        let view = farm.view(i, now);
        let (name, state, hint, ratio, action) = if let Some(v) = view {
            let name = farm.plots[i]
                .as_ref()
                .and_then(|p| CROPS.iter().find(|c| c.key == p.crop))
                .map(|c| c.label)
                .unwrap_or("空地");
            let state = if v.ripe {
                "已成熟"
            } else if v.withered {
                "已枯萎"
            } else {
                "生长中"
            };
            let total = farm.plots[i]
                .as_ref()
                .and_then(|p| CROPS.iter().find(|c| c.key == p.crop))
                .map(|c| c.hours as f32 * 3_600_000.)
                .unwrap_or(1.);
            let ratio = (1. - v.remaining_ms as f32 / total).clamp(0., 1.);
            let hint = if v.ripe {
                "成熟作物可以收获".into()
            } else {
                format!("{}种子 ×{}", name, farm.seeds[self.farm_ui.seed])
            };
            let action = if v.ripe {
                "收获"
            } else if !v.pests.is_empty() {
                "照料"
            } else {
                "浇水"
            };
            (name, state, hint, ratio, action)
        } else {
            ("空地", "空地", "先选种子 / 去商店买".into(), 0., "种白萝卜")
        };
        let y = if big { 447. } else { 255. };
        let w = if big { 760. } else { 262. };
        let x = if big { 130. } else { 15. };
        at(x, y, w, if big { 82. } else { 91. })
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(if big { 10. } else { 9. }))
            .rounded(px(16.))
            .bg(rgb(0xfaf3e3))
            .border_1()
            .border_color(rgb(0xe7dac0))
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(div().font_weight(FontWeight::BOLD).child(name))
                    .child(div().text_color(rgb(0x17b3a3)).child(state)),
            )
            .child(
                row().w_full().justify_between().child("生长进度").child(
                    div()
                        .w(px(w - 75.))
                        .h(px(8.))
                        .rounded_full()
                        .bg(rgb(0xe4dac4))
                        .child(
                            div()
                                .w(px((w - 75.) * ratio))
                                .h(px(8.))
                                .rounded_full()
                                .bg(rgb(0x65bd55)),
                        ),
                ),
            )
            .child(
                row().w_full().justify_between().child(hint).child(
                    div()
                        .id("farm-detail-action")
                        .w(px(68.))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(0x17b3a3))
                        .text_color(rgb(0xffffff))
                        .font_weight(FontWeight::BOLD)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.use_plot(i, big, cx)))
                        .child(action),
                ),
            )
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
            (
                183. + (i % 6) as f32 * 118.,
                151. + (i / 6) as f32 * 84.,
                91.,
                64.,
            )
        } else {
            (
                25. + (i % 3) as f32 * 80.,
                91. + (i / 3) as f32 * 63.,
                74.,
                54.,
            )
        };
        let locked = i >= farm.unlocked;
        let view = farm.view(i, now);
        let mut plot = at(x, y, w, h)
            .rounded(px(12.))
            .bg(rgb(if locked { 0x404340 } else { 0x995b38 }))
            .when(!locked, |p| {
                p.child(sprite("paper-soil-patch.png", 0., 0., w, h))
            });
        let mut title = format!("第 {} 块地", i + 1);
        let mut desc = if locked {
            format!("开垦需要 {PLOT_PRICE} 金币")
        } else {
            format!("播种{}", CROPS[self.farm_ui.seed].label)
        };
        if locked {
            let size = if i == farm.unlocked { 43. } else { 29. };
            if i == farm.unlocked {
                plot = plot.child(
                    div()
                        .absolute()
                        .left(px((w - size) / 2.))
                        .top(px((h - size) / 2.))
                        .w(px(size))
                        .h(px(size))
                        .rounded_full()
                        .bg(rgb(0xfff8e3))
                        .border_1()
                        .border_color(rgb(0xa8794a))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_center()
                        .text_size(px(10.))
                        .child(format!("开垦\n{PLOT_PRICE}")),
                );
            } else {
                plot = plot.child(
                    div()
                        .absolute()
                        .right(px(4.))
                        .top(px(4.))
                        .w(px(14.))
                        .h(px(14.))
                        .rounded_full()
                        .bg(rgb(0xf5c64c))
                        .text_center()
                        .text_size(px(10.))
                        .child("锁"),
                );
            }
        } else if let (Some(p), Some(v)) = (&farm.plots[i], view.as_ref()) {
            let name = if v.ripe {
                "paper-scallion-ripe.png"
            } else {
                "paper-scallion-seedling.png"
            };
            let size = if big { 48. } else { 42. };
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
            plot = plot.child(sprite(name, (w - size) / 2., h * 0.62 - size, size, size));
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
        if self.farm_ui.selected == i {
            plot = plot.border_2().border_color(rgb(0x17b3a3));
        }
        plot.child(
            at(0., 0., w, h)
                .id(("plot", i))
                .occlude()
                .cursor_pointer()
                .child(div().size_full())
                .group("plot")
                .tooltip(super::hover::Preview::new(title, vec![desc]).tooltip())
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    cx.stop_propagation();
                    let position = event.position();
                    let _ = position;
                    let target = Some(i);
                    if let Some(index) = target {
                        this.farm_ui.selected = index;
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
