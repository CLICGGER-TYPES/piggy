use super::{actions::Smart, *};

fn button(key: &'static str, label: &'static str, w: f32) -> gpui::Stateful<Div> {
    row()
        .id(key)
        .w(px(w))
        .h(px(30.))
        .text_size(px(12.))
        .bg(rgb(0xffedbc))
        .border_1()
        .border_color(rgb(0xb77431))
        .rounded(px(11.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xffd278)))
        .child(label)
}
impl PiggyPanel {
    fn launch_big(&self, cx: &mut Context<Self>) -> impl IntoElement {
        button("farm-pop", "大农场", 62.)
            .bg(rgb(0x4f882d))
            .text_color(rgb(0xffffff))
            .hover(|s| s.bg(rgb(0x689b41)))
            .on_click(cx.listener(|_, _, _, cx| {
                cx.defer(|cx| crate::desktop::open_extension_game(AppKey::Farm, cx))
            }))
    }
    fn shortcuts(&self, big: bool, cx: &mut Context<Self>) -> Div {
        let mut buttons = row().gap(px(if big { 7. } else { 4. }));
        for (tab, id, title) in [
            (
                Tab::Seeds,
                "farm-shop",
                if big { "种子商店" } else { "商店" },
            ),
            (
                Tab::Barn,
                "farm-barn",
                if big { "仓库出售" } else { "仓库" },
            ),
            (
                Tab::Tools,
                "farm-gear",
                if big { "农具帮手" } else { "农具" },
            ),
        ] {
            buttons =
                buttons
                    .child(button(id, title, if big { 70. } else { 47. }).on_click(
                        cx.listener(move |this, _, _, cx| this.show_store(tab, big, cx)),
                    ));
        }
        buttons
    }
    fn smart_button(
        &self,
        f: &Farm,
        now: i64,
        big: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let action = Smart::next(f, now, self.farm_ui.seed);
        button("farm-primary", action.label(), if big { 80. } else { 118. })
            .bg(rgb(0x538b26))
            .text_color(rgb(0xffffff))
            .hover(|s| s.bg(rgb(0x609a30)))
            .on_click(cx.listener(move |this, _, _, cx| this.smart(action, big, cx)))
    }
    pub(super) fn scoreboard(
        &self,
        f: &Farm,
        season: &str,
        sky: &str,
        big: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut bar = if big {
            at(8., 0., 884., 102.).child(sprite("ui-big-topbar.webp", 0., 0., 884., 102.))
        } else {
            at(3., 0., 286., 98.).child(sprite("ui-small-scoreboard.webp", 0., -29., 286., 126.))
        };
        let target = u64::from(f.level) * 100;
        let level = format!("Lv.{}   {}/{}", f.level, f.exp, target);
        let exp = div()
            .w(px(111.))
            .h(px(6.))
            .rounded_full()
            .bg(rgb(0xb58043))
            .child(
                div()
                    .w(px(
                        (if big { 111. } else { 88. }) * (f.exp as f32 / target as f32).min(1.)
                    ))
                    .h(px(6.))
                    .rounded_full()
                    .bg(rgb(0x7dad38)),
            );
        let wallet = row()
            .child(farm_art("coin.webp", 18.))
            .child(self.view.coins.to_string());
        let weather = row()
            .child(farm_art(&format!("weather-{sky}.webp"), 21.))
            .child(format!(
                "{} · {}",
                season,
                match sky {
                    "rain" => "雨",
                    "night" => "夜",
                    _ => "晴",
                }
            ));
        if big {
            bar = bar.child(
                at(60., 30., 760., 43.)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.pig_portrait(42.))
                    .child(div().flex().flex_col().gap(px(4.)).child(level).child(exp))
                    .child(weather)
                    .child(wallet)
                    .child(self.shortcuts(true, cx))
                    .child(self.smart_button(f, now_ms(), true, cx))
                    .child(
                        div()
                            .id("farm-close")
                            .cursor_pointer()
                            .child(farm_art("btn-close.webp", 29.))
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            );
        } else {
            bar = bar
                .child(
                    at(15., 26., 255., 30.)
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            button("farm-back", "‹", 27.).on_click(cx.listener(Self::back_click)),
                        )
                        .child(level)
                        .child(self.launch_big(cx)),
                )
                .child(
                    at(21., 58., 244., 21.)
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(11.))
                        .child(exp.w(px(88.)).overflow_hidden())
                        .child(weather)
                        .child(wallet),
                );
        }
        bar
    }

    pub(super) fn toolbar(&self, f: &Farm, now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        let seed = self.farm_ui.seed;
        let crop = &CROPS[seed];
        if !big {
            return at(1., 410., 290., 110.)
                .child(sprite("ui-small-plank.webp", 0., 0., 290., 110.))
                .child(
                    at(16., 16., 258., 35.)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(12.))
                        .child(self.smart_button(f, now, false, cx))
                        .child(
                            row()
                                .id("seed-stock")
                                .cursor_pointer()
                                .child(farm_art(&format!("produce-{}.webp", crop.key), 25.))
                                .child(format!("{} ×{}", crop.label, f.seeds[seed]))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_store(Tab::Seeds, false, cx)
                                })),
                        ),
                )
                .child(
                    at(10., 56., 270., 35.)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(5.))
                        .child(self.shortcuts(false, cx))
                        .child(self.launch_big(cx)),
                );
        }
        let mut tools = row().gap(px(12.));
        for (i, (hand, name, icon)) in [
            (Hand::Auto, "手套".into(), "tool-gloves".into()),
            (
                Hand::Seed(seed),
                format!("种子 ×{}", f.seeds[seed]),
                format!("produce-{}", crop.key),
            ),
            (Hand::Care, "照料".into(), "tool-can".into()),
            (Hand::Fert(0), "化肥".into(), "fert-1".into()),
            (Hand::Shovel, "铲子".into(), "tool-shovel".into()),
        ]
        .into_iter()
        .enumerate()
        {
            let selected =
                self.farm_ui.hand == hand || (i == 3 && matches!(self.farm_ui.hand, Hand::Fert(_)));
            tools = tools.child(slot(i, icon, name, selected).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.farm_ui.hand = hand;
                    this.farm_ui.confirm = None;
                    this.notice = None;
                    cx.notify();
                },
            )));
        }
        tools = tools.child(div().w(px(2.)).h(px(45.)).bg(rgb(0xad642e)));
        for (i, (key, name)) in [
            ("sickle", "收割镰"),
            ("sprayer", "喷雾桶"),
            ("rake", "平地耙"),
            ("planter", "播种器"),
        ]
        .into_iter()
        .enumerate()
        {
            let owned = f.tools.iter().any(|t| t == key);
            tools = tools.child(
                slot(i + 5, format!("tool-{key}"), name.into(), false)
                    .when(!owned, |d| {
                        d.child(sprite("lock-badge.webp", 48., 0., 19., 19.))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !owned {
                            this.show_store(Tab::Tools, true, cx);
                            return;
                        }
                        this.play_farm_action(cx, |save, now| {
                            let n = match key {
                                "sickle" => save.farm.batch_harvest(now)?,
                                "sprayer" => save.farm.batch_water(now)?,
                                "rake" => save.farm.batch_clear(false)?,
                                _ => save.farm.batch_plant(crop.key, now)?,
                            };
                            Ok(format!("{name} · {n} 块地"))
                        })
                    })),
            );
        }
        let mut bar = at(51., 499., 798., 101.)
            .child(sprite("ui-big-toolbar.webp", 0., 0., 798., 101.))
            .child(
                at(0., 11., 798., 78.)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(tools),
            );
        if let Hand::Fert(grade) = self.farm_ui.hand {
            let mut choice = row();
            for (i, (label, price, _)) in FERTILIZERS.into_iter().enumerate() {
                choice = choice.child(
                    row()
                        .id(("fert", i))
                        .px(px(7.))
                        .h(px(29.))
                        .rounded_md()
                        .cursor_pointer()
                        .bg(rgb(if i == grade { 0xffce57 } else { 0xffefcf }))
                        .child(format!("{label} {price}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.hand = Hand::Fert(i);
                            cx.notify()
                        })),
                );
            }
            bar = bar.child(at(52., -45., 405., 33.).child(choice));
        }
        bar
    }
}
fn slot(i: usize, icon: String, name: String, selected: bool) -> gpui::Stateful<Div> {
    div()
        .id(("tool", i))
        .w(px(69.))
        .h(px(69.))
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(px(14.))
        .bg(rgb(if selected { 0xffe89a } else { 0xffedc6 }))
        .border_2()
        .border_color(rgb(if selected { 0x80a43c } else { 0xc28344 }))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xffdb82)))
        .child(farm_art(&format!("{icon}.webp"), 41.))
        .child(name)
}
