use super::*;

impl PiggyPanel {
    pub(super) fn mine_hud(&self, mine: &Mine, now: i64, cx: &mut Context<Self>) -> Div {
        let stamina = mine.stamina_at(now);
        let stamina_ratio = stamina as f32 / MAX_STAMINA as f32;
        div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .top(px(8.))
            .h(px(74.))
            .rounded(px(18.))
            .bg(rgb(0xf9e9c8))
            .border_2()
            .border_color(rgb(0xa56e3d))
            .shadow(vec![gpui::BoxShadow {
                color: gpui::rgba(0x2b190c40).into(),
                blur_radius: px(5.),
                ..theme::tile_shadow(2.)
            }])
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(8.))
            .child(
                div()
                    .id("mine-helper-badge")
                    .w(px(42.))
                    .h(px(42.))
                    .flex_none()
                    .rounded_full()
                    .bg(rgb(0xfff9ec))
                    .border_2()
                    .border_color(rgb(0xcf9a5f))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0xfff3dc)))
                    .child(self.pig_portrait(29.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mine_ui.drawer = MineDrawer::Gear;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(5.))
                            .child(
                                div()
                                    .flex_none()
                                    .h(px(24.))
                                    .px(px(8.))
                                    .rounded_full()
                                    .bg(rgb(0x7d4f2c))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0xfff4da))
                                    .whitespace_nowrap()
                                    .child(format!("B{}F", mine.depth)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .flex_none()
                                            .h(px(24.))
                                            .px(px(7.))
                                            .rounded_full()
                                            .bg(rgb(0xfff8e9))
                                            .border_1()
                                            .border_color(rgb(0xd2b17e))
                                            .flex()
                                            .items_center()
                                            .gap(px(3.))
                                            .child(mine_art("coin.webp", 13.))
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(0x5b3d29))
                                                    .whitespace_nowrap()
                                                    .child(self.view.coins.to_string()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("mine-exit")
                                            .w(px(58.))
                                            .h(px(24.))
                                            .flex_none()
                                            .rounded_full()
                                            .bg(rgb(0xfff6e3))
                                            .border_1()
                                            .border_color(rgb(0xd4ac76))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(rgb(0xffe8bd)))
                                            .text_size(px(10.))
                                            .line_height(px(14.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0x5b3d29))
                                            .whitespace_nowrap()
                                            .child("× 退出")
                                            .on_click(cx.listener(Self::back_click)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .line_height(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0x6a4a2d))
                                    .whitespace_nowrap()
                                    .child(stamina_label(mine, now)),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .h(px(10.))
                                    .flex_none()
                                    .rounded_full()
                                    .bg(rgb(0xd8c19b))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(0x43b45f))
                                            .w(gpui::relative(stamina_ratio)),
                                    ),
                            ),
                    ),
            )
    }

    pub(super) fn mine_tray(&self, mine: &Mine, now: i64, cx: &mut Context<Self>) -> Div {
        let ladder = mine
            .cells
            .iter()
            .any(|c| c.revealed && c.kind == CellKind::Ladder);
        let can_descend = ladder && mine.can_descend() && mine.depth < MAX_DEPTH;
        let bottom = mine.depth >= MAX_DEPTH;
        let mut preview = mine.clone();
        preview.settle_helper(now);
        let collect = preview.helper.stock.iter().any(|o| o.amount > 0);
        let action_label = if collect {
            "领取矿石".into()
        } else if can_descend {
            format!("下到B{}F", mine.depth + 1)
        } else if bottom {
            "打开电梯".into()
        } else if ladder {
            "打开装备".into()
        } else {
            "返回矿口".into()
        };
        let background = crate::pages::ext_art::load("mine/ui-plank.webp")
            .map(|image| {
                gpui::img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded(px(16.))
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element()
            })
            .unwrap_or_else(|| {
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(16.))
                    .bg(rgb(0x99633a))
                    .into_any_element()
            });
        let main = div()
            .id("mine-main-action")
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h(px(42.))
            .rounded(px(14.))
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|s| s.opacity(0.94))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(14.))
                    .overflow_hidden()
                    .child(
                        crate::pages::ext_art::load("mine/ui-main.webp")
                            .map(|image| {
                                gpui::img(image)
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .rounded(px(14.))
                                    .object_fit(gpui::ObjectFit::Cover)
                                    .into_any_element()
                            })
                            .unwrap_or_else(|| {
                                div()
                                    .absolute()
                                    .inset_0()
                                    .rounded(px(14.))
                                    .bg(rgb(0xf0c172))
                                    .into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .relative()
                    .px(px(4.))
                    .text_size(px(10.5))
                    .line_height(px(14.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x53351f))
                    .whitespace_nowrap()
                    .child(action_label),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if collect {
                    this.play_action(cx, |save, now| {
                        save.mine.settle_helper(now);
                        Ok(format!("收取 {} 块矿石", save.mine.collect_helper()))
                    })
                } else if can_descend {
                    this.play_action(cx, |save, _| {
                        save.mine.descend()?;
                        Ok(format!("已进入B{}F", save.mine.depth))
                    });
                } else if bottom {
                    this.mine_ui.drawer = MineDrawer::Lift;
                    cx.notify();
                } else if ladder {
                    this.mine_ui.drawer = MineDrawer::Gear;
                    cx.notify();
                } else {
                    this.mine_ui.drawer = MineDrawer::Lift;
                    this.mine_ui.restart = Some(1);
                    cx.notify();
                }
            }));
        let mut tray = div()
            .absolute()
            .left(px(8.))
            .right(px(8.))
            .bottom(px(8.))
            .h(px(66.))
            .rounded(px(18.))
            .border_2()
            .border_color(rgb(0x5c3a21))
            .bg(rgb(0x8e5b36))
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(7.))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(16.))
                    .overflow_hidden()
                    .child(background),
            );
        tray = tray
            .child(self.mine_tool_slot(0, "gear", pick_icon(mine.pickaxe), cx))
            .child(self.mine_tool_slot(1, "bomb", "tool-bomb.webp", cx))
            .child(main)
            .child(self.mine_tool_slot(2, "lift", "tool-lift.webp", cx))
            .child(self.mine_tool_slot(3, "bag", "ui-bag.webp", cx));
        tray
    }

    fn mine_tool_slot(
        &self,
        index: usize,
        kind: &'static str,
        art: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let (bombs, has_bombs, bag_count) = match self.save.as_ref() {
            Some(save) => (
                save.mine.bombs,
                save.mine.bombs > 0,
                save.mine.ores.iter().map(|o| o.amount).sum::<u32>(),
            ),
            None => (0, false, 0),
        };
        let active = match kind {
            "bag" => self.mine_ui.drawer == MineDrawer::Bag,
            "gear" => self.mine_ui.drawer == MineDrawer::Gear,
            "lift" => self.mine_ui.drawer == MineDrawer::Lift,
            "bomb" => self.mine_ui.bombing,
            _ => false,
        };
        let key = kind;
        let mut slot = div()
            .id(("mine-tool", index))
            .relative()
            .w(px(40.))
            .h(px(40.))
            .flex_none()
            .rounded(px(13.))
            .bg(rgb(if active { 0xffe3a1 } else { 0xfff4dd }))
            .border_2()
            .border_color(rgb(if active { 0xd48a2d } else { 0xa97445 }))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(if active { 0xffdd91 } else { 0xfff9ea })))
            .child(mine_art(art, 23.))
            .on_click(cx.listener(move |this, _, _, cx| {
                match key {
                    "bag" => {
                        this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Bag {
                            MineDrawer::None
                        } else {
                            MineDrawer::Bag
                        };
                    }
                    "gear" => {
                        this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Gear {
                            MineDrawer::None
                        } else {
                            MineDrawer::Gear
                        };
                    }
                    "lift" => {
                        this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Lift {
                            MineDrawer::None
                        } else {
                            MineDrawer::Lift
                        };
                    }
                    "bomb" if has_bombs => {
                        this.mine_ui.bombing = !this.mine_ui.bombing;
                        this.mine_ui.drawer = MineDrawer::None;
                    }
                    _ => {}
                }
                cx.notify();
            }));
        if kind == "bomb" {
            slot = slot.opacity(if has_bombs { 1. } else { 0.55 }).child(
                div()
                    .absolute()
                    .right(px(-4.))
                    .top(px(-4.))
                    .min_w(px(16.))
                    .h(px(16.))
                    .px(px(3.))
                    .rounded_full()
                    .bg(rgb(0xc94d30))
                    .border_1()
                    .border_color(rgb(0xfff2d8))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(8.5))
                    .line_height(px(12.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .whitespace_nowrap()
                    .child(bombs.to_string()),
            );
        }
        if kind == "bag" && bag_count > 0 {
            slot = slot.child(
                div()
                    .absolute()
                    .right(px(-4.))
                    .top(px(-4.))
                    .min_w(px(16.))
                    .h(px(16.))
                    .px(px(3.))
                    .rounded_full()
                    .bg(rgb(0xc94d30))
                    .border_1()
                    .border_color(rgb(0xfff2d8))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(8.5))
                    .line_height(px(12.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .whitespace_nowrap()
                    .child(bag_count.to_string()),
            );
        }
        slot
    }
}
