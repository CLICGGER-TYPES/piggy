//! Both farm views share one save, with explicit canvas-local coordinates.
use crate::*;
use chrono::Timelike;
use gpui::prelude::*;
use piggy_core::farm::{CROPS, Farm, PestKind, raining};
mod actions;
mod controls;
mod drawer;
mod helpers_anim;
mod scene;
mod stage;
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
    category: drawer::Category,
    focus: usize,
    barn: usize,
    confirm: Option<usize>,
    drawer_big: bool,
    hand: Hand,
    selected: usize,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Hand {
    #[default]
    Auto,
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
    let radius = if name.starts_with("bg-") { 16. } else { 0. };
    super::game_ui::texture(&format!("farm/{name}"), radius)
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

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Self::Plots => "地块",
            Self::Seeds => "商店",
            Self::Barn => "仓库",
            Self::Tools => "帮手",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Plots => "sprout.webp",
            Self::Seeds => "tab-icon-seed.webp",
            Self::Barn => "tool-seedbag.webp",
            Self::Tools => "tool-gloves.webp",
        }
    }
}

impl FarmUi {
    fn visible_tab(&self, big: bool) -> Tab {
        if self.drawer_big == big {
            self.tab
        } else {
            Tab::Plots
        }
    }
}

fn card() -> Div {
    div()
        .rounded(px(14.))
        .border_1()
        .border_color(rgb(theme::BORDER))
        .bg(rgb(theme::BG))
}

fn chip() -> Div {
    row()
        .rounded_full()
        .px(px(8.))
        .border_1()
        .border_color(rgb(theme::BORDER))
        .bg(rgb(theme::SAND))
        .text_size(px(11.))
}

impl PiggyPanel {
    pub(crate) fn render_farm_window(&self, cx: &mut Context<Self>, big: bool) -> AnyElement {
        let Some(save) = &self.save else {
            return div().child("存档不可用").into_any_element();
        };
        let now = now_ms();
        let mut farm = save.farm.clone();
        farm.settle_helper(now);
        let tab = self.farm_ui.visible_tab(big);
        let (w, h) = if big {
            (super::game_ui::FARM_WIDTH, super::game_ui::FARM_HEIGHT)
        } else {
            (theme::PANEL_WIDTH, theme::PANEL_HEIGHT)
        };
        let rim = at(0., 0., w, h)
            .rounded(px(theme::RADIUS_CARD))
            .border_2()
            .border_color(rgb(0xcfbfa2));
        let canvas = div()
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_none()
            .overflow_hidden()
            .text_size(px(13.))
            .line_height(px(17.))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(theme::TEXT))
            .bg(rgb(theme::BG))
            .rounded(px(theme::RADIUS_CARD))
            .child(self.farm_header(&farm, now, big, cx));
        if big {
            let content = if tab == Tab::Plots {
                self.plot_details(&farm, now, true, cx).into_any_element()
            } else {
                self.farm_drawer(&farm, true, cx)
            };
            return canvas
                .child(self.farm_stage(&farm, now, true, cx))
                .child(
                    card()
                        .absolute()
                        .left(px(16.))
                        .top(px(534.))
                        .w(px(556.))
                        .h(px(52.))
                        .bg(rgb(theme::SAND))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(self.toolbar(&farm, now, true, cx)),
                )
                .child(
                    card()
                        .absolute()
                        .left(px(584.))
                        .top(px(66.))
                        .w(px(300.))
                        .h(px(520.))
                        .bg(rgb(theme::SAND))
                        .rounded(px(20.)),
                )
                .child(self.farm_tabs(tab, true, cx))
                .child(at(598., 112., 272., 468.).child(content))
                .child(rim)
                .into_any_element();
        }
        // Only mount one interactive surface. In particular no plot hitboxes
        // or animated crowns survive behind the opaque drawer.
        let body = if tab == Tab::Plots {
            div()
                .size_full()
                .child(self.farm_stage(&farm, now, false, cx))
                .child(at(14., 306., 264., 96.).child(self.plot_details(&farm, now, false, cx)))
                .child(at(14., 410., 264., 34.).child(self.toolbar(&farm, now, false, cx)))
        } else {
            let title = row()
                .w_full()
                .h(px(30.))
                .justify_between()
                .child(
                    row()
                        .text_size(px(15.))
                        .child(farm_art(tab.icon(), 20.))
                        .child(tab.label()),
                )
                .child(
                    card()
                        .id("close-farm-drawer")
                        .size(px(26.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(theme::SAND)))
                        .child("×")
                        .on_click(
                            cx.listener(|this, _, _, cx| this.show_store(Tab::Plots, false, cx)),
                        ),
                );
            card()
                .absolute()
                .left(px(10.))
                .top(px(72.))
                .w(px(272.))
                .h(px(376.))
                .border_color(rgb(0xcfbfa2))
                .shadow_sm()
                .occlude()
                .child(at(13., 4., 244., 30.).child(title))
                .child(at(13., 36., 244., 328.).child(self.farm_drawer(&farm, false, cx)))
        };
        canvas
            .child(body)
            .child(self.farm_tabs(tab, false, cx))
            .child(rim)
            .into_any_element()
    }

    fn farm_header(&self, farm: &Farm, now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        let exp = (farm.exp as f32 / (farm.level.max(1) as f32 * 100.)).min(1.);
        let track = if big { 54. } else { 29. };
        let level = chip()
            .px(px(5.))
            .h(px(if big { 24. } else { 20. }))
            .child(format!("Lv.{}", farm.level))
            .child(
                div()
                    .w(px(track))
                    .h(px(6.))
                    .rounded_full()
                    .bg(rgb(theme::BORDER))
                    .child(
                        div()
                            .w(px(track * exp))
                            .h_full()
                            .rounded_full()
                            .bg(rgb(0x78ba28)),
                    ),
            );
        let (icon, sky) = if raining(now) {
            ("weather-rain.webp", "雨天免旱")
        } else if matches!(chrono::Local::now().hour(),0..=4|19..=23) {
            ("weather-night.webp", "晴夜")
        } else {
            ("weather-sunny.webp", "晴天")
        };
        let weather = chip()
            .h(px(if big { 26. } else { 20. }))
            .bg(rgb(theme::PRIMARY_SOFT))
            .border_color(rgb(0x8ddecf))
            .text_color(rgb(theme::PRIMARY_ACTIVE))
            .child(farm_art(icon, 15.))
            .child(sky);
        let coins = chip()
            .h(px(if big { 26. } else { 20. }))
            .bg(rgb(0xfff7cf))
            .border_color(rgb(0xf3cf61))
            .text_color(rgb(0x795000))
            .child(farm_art("coin.webp", 15.))
            .child(self.view.coins.to_string());
        let heading = chip()
            .px(px(5.))
            .h(px(31.))
            .text_size(px(if big { 16. } else { 14. }))
            .bg(rgb(theme::PRIMARY_SOFT))
            .border_color(rgb(0x8ddecf))
            .child(farm_art("sprout.webp", 19.))
            .child(if big { "阳光大农场" } else { "小菜园" });
        let close = card()
            .id("exit-farm")
            .rounded_full()
            .size(px(30.))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(18.))
            .hover(|s| s.bg(rgb(theme::SAND)));
        let message = self.notice.clone().map(|text| {
            row()
                .min_w_0()
                .flex_shrink()
                .overflow_hidden()
                .text_color(rgb(theme::PRIMARY_ACTIVE))
                .text_size(px(11.))
                .child(div().truncate().child(text))
        });
        if big {
            return row()
                .w_full()
                .h(px(54.))
                .justify_between()
                .px(px(16.))
                .bg(rgb(theme::BG_CONTENT))
                .border_b_1()
                .border_color(rgb(theme::BORDER))
                .child(row().gap(px(8.)).child(heading).child(level).child(weather))
                .children(message)
                .child(
                    row().gap(px(8.)).child(coins).child(
                        close
                            .child("×")
                            .on_click(cx.listener(|_, _, window, _| window.remove_window())),
                    ),
                );
        }
        div()
            .child(
                at(14., 11., 264., 31.)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(close.child("‹").on_click(cx.listener(Self::back_click)))
                    .child(heading)
                    .child(level)
                    .child(
                        row()
                            .id("farm-pop")
                            .w(px(68.))
                            .h(px(30.))
                            .rounded_full()
                            .cursor_pointer()
                            .text_size(px(12.))
                            .bg(rgb(theme::PRIMARY))
                            .border_b_4()
                            .border_color(rgb(theme::PRIMARY_ACTIVE))
                            .text_color(rgb(theme::BG))
                            .hover(|s| s.bg(rgb(theme::PRIMARY_HOVER)))
                            .child("大农场 ↗")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_store(Tab::Plots, true, cx);
                                cx.defer(|cx| {
                                    crate::desktop::open_extension_game(AppKey::Farm, cx)
                                });
                            })),
                    ),
            )
            .child(
                at(14., 47., 264., 21.)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(4.))
                    .child(message.unwrap_or(weather))
                    .child(coins),
            )
    }

    fn farm_tabs(&self, tab: Tab, big: bool, cx: &mut Context<Self>) -> Div {
        let (tabs, items) = if big {
            (
                at(598., 75., 272., 32.)
                    .bg(rgb(theme::BG_CONTENT))
                    .rounded_full()
                    .px(px(3.)),
                &[Tab::Plots, Tab::Seeds, Tab::Barn, Tab::Tools][..],
            )
        } else {
            (
                at(14., 454., 264., 54.),
                &[Tab::Tools, Tab::Barn, Tab::Seeds][..],
            )
        };
        tabs.flex()
            .items_center()
            .justify_between()
            .children(items.iter().map(|&item| {
                let active = tab == item;
                let button = card()
                    .id(("farm-tab", item as usize))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .when(!big, |b| b.hover(|s| s.border_color(rgb(theme::PRIMARY))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_store(if active && !big { Tab::Plots } else { item }, big, cx)
                    }));
                if big {
                    button
                        .w(px(65.))
                        .h(px(27.))
                        .rounded_full()
                        .border_0()
                        .bg(rgb(theme::BG_CONTENT))
                        .when(active, |b| {
                            b.bg(rgb(theme::PRIMARY)).text_color(rgb(theme::BG))
                        })
                        .when(!active, |b| b.hover(|s| s.bg(rgb(theme::PRIMARY_SOFT))))
                        .child(item.label())
                } else {
                    button
                        .w(px(84.))
                        .h_full()
                        .gap(px(3.))
                        .text_size(px(12.))
                        .when(active, |b| {
                            b.bg(rgb(theme::PRIMARY_SOFT))
                                .border_color(rgb(theme::PRIMARY))
                                .text_color(rgb(theme::PRIMARY_ACTIVE))
                        })
                        .child(farm_art(item.icon(), 20.))
                        .child(if item == Tab::Tools {
                            "工具"
                        } else {
                            item.label()
                        })
                }
            }))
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
