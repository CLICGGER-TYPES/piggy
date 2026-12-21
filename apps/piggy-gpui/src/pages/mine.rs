//! Full-bleed mine window. Persistent mine state stays in the shared save.
use super::game_ui::{card, note, row};
use crate::*;
use gpui::prelude::*;
use piggy_core::mine::{self, COMBO_MS, CellKind, MAX_DEPTH, MAX_STAMINA, Mine, STAMINA_REGEN_MS};

mod drawers;

fn pick_icon(level: u8) -> &'static str {
    match level {
        2 => "pick-iron.webp",
        3 => "pick-steel.webp",
        4 => "pick-diamond.webp",
        5 => "pick-star.webp",
        _ => "pick-wood.webp",
    }
}
fn mine_art(key: &str, edge: f32) -> AnyElement {
    crate::pages::ext_art::load(&format!("mine/{key}"))
        .map(|image| {
            gpui::img(image)
                .size(px(edge))
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element()
        })
        .unwrap_or_else(|| div().size(px(edge)).into_any_element())
}

fn mine_background(key: &str, fit: gpui::ObjectFit) -> AnyElement {
    crate::pages::ext_art::load(&format!("mine/{key}"))
        .map(|image| {
            gpui::img(image)
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(fit)
                .into_any_element()
        })
        .unwrap_or_else(|| div().absolute().inset_0().size_full().into_any_element())
}
fn stamina_label(mine: &Mine, now: i64) -> String {
    let energy = mine.stamina_at(now);
    if energy == MAX_STAMINA {
        return format!("{energy}/{MAX_STAMINA} 已满");
    }
    let elapsed = now.saturating_sub(mine.stamina_at_ms).max(0);
    let secs = (STAMINA_REGEN_MS - elapsed % STAMINA_REGEN_MS + 999) / 1000;
    format!("{energy}/{MAX_STAMINA} · {secs}秒后+1")
}

#[derive(Clone, Copy, Default, PartialEq)]
enum MineDrawer {
    #[default]
    None,
    Bag,
    Gear,
    Lift,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum BagShelf {
    #[default]
    Ores,
    Fossils,
}
#[derive(Default)]
pub(crate) struct MineUi {
    drawer: MineDrawer,
    bag_shelf: BagShelf,
    restart: Option<u8>,
    bombing: bool,
    target: Option<usize>,
}
impl MineUi {
    pub(crate) fn tab_index(&self) -> usize {
        match self.mine_ui_drawer() {
            MineDrawer::None => 0,
            MineDrawer::Bag => 1,
            MineDrawer::Gear => 2,
            MineDrawer::Lift => 3,
        }
    }
    fn mine_ui_drawer(&self) -> MineDrawer {
        self.drawer
    }
}

impl PiggyPanel {
    pub(crate) fn render_mine(&self, cx: &mut Context<Self>) -> PanelFrame {
        let content = self.mine_content(cx);
        self.panel_frame(cx).child(content)
    }
    pub(crate) fn render_mine_window(&self, cx: &mut Context<Self>) -> AnyElement {
        // Keep the standalone mine inside a rounded wood shell on a transparent
        // window so the background art never lands raw on square window edges.
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .w(px(308.))
                    .h(px(536.))
                    .rounded(px(24.))
                    .border_2()
                    .border_color(rgb(0xb98957))
                    .bg(rgb(0x4e3526))
                    .p(px(7.))
                    .overflow_hidden()
                    .child(self.mine_content(cx)),
            )
            .into_any_element()
    }
    fn mine_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(save) = &self.save else {
            return empty_state("没有可用的存档").into_any_element();
        };
        let mine = &save.mine;
        let now = now_ms();
        let stamina = mine.stamina_at(now);
        let mut root = div()
            .relative()
            .w(px(292.))
            .h(px(520.))
            .rounded(px(18.))
            .border_1()
            .border_color(rgb(0x9a683d))
            .overflow_hidden();
        root = root.child(
            crate::pages::ext_art::load("mine/bg.webp")
                .map(|image| {
                    gpui::img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover)
                        .into_any_element()
                })
                .unwrap_or_else(|| {
                    div()
                        .absolute()
                        .inset_0()
                        .bg(rgb(0x67482f))
                        .into_any_element()
                }),
        );

        // Scoreboard, pig portrait, stamina and wallet are pinned to the canvas.
        root = root.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .w(px(292.))
                // ui-scoreboard.webp is 600×148. Keep its authored ratio.
                .h(px(72.))
                .child(mine_background(
                    "ui-scoreboard.webp",
                    gpui::ObjectFit::Contain,
                ))
                .child(
                    div()
                        .id("mine-helper-badge")
                        .absolute()
                        .left(px(9.))
                        .top(px(13.))
                        .cursor_pointer()
                        .child(self.pig_portrait(34.))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mine_ui.drawer = MineDrawer::Gear;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(52.))
                        .top(px(17.))
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x5b3d29))
                        .child(format!("B{}F", mine.depth)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(52.))
                        .top(px(35.))
                        .text_size(px(10.))
                        .text_color(rgb(0x5b3d29))
                        .child(stamina_label(mine, now)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(169.))
                        .top(px(23.))
                        .flex()
                        .items_center()
                        .gap(px(3.))
                        .child(mine_art("coin.webp", 14.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0x5b3d29))
                                .child(self.view.coins.to_string()),
                        ),
                )
                // Keep the stamina meter in the same paper card as its label.
                // This avoids a floating bar crossing the wooden frame seam.
                .child(
                    div()
                        .absolute()
                        .left(px(52.))
                        .top(px(54.))
                        .w(px(109.))
                        .h(px(5.))
                        .rounded_full()
                        .bg(rgb(0xad7943))
                        .child(
                            div()
                                .w(px(109. * stamina as f32 / MAX_STAMINA as f32))
                                .h(px(5.))
                                .rounded_full()
                                .bg(rgb(0x77a633)),
                        ),
                ),
        );
        // 6 x 8 cells are fixed at 41 px with 3 px gaps; none can shrink.
        let mut board = div()
            .absolute()
            .left(px(15.))
            .top(px(80.))
            .w(px(262.))
            .h(px(352.))
            .rounded(px(8.))
            .bg(rgb(0x65442d))
            .overflow_hidden();
        for (index, cell) in mine.cells.iter().enumerate() {
            let x = (index % 6) as f32 * 44.;
            let y = (index / 6) as f32 * 44.;
            let reachable = mine.can_dig(index);
            let cracked = !cell.revealed && cell.hp < mine.hits_needed(index);
            let art = if cell.revealed {
                match cell.kind {
                    CellKind::Ladder => "tile-ladder.webp",
                    CellKind::Chest => "tile-chest-open.webp",
                    _ if index == 2 => "tile-entrance.webp",
                    _ => "tile-dirt.webp",
                }
            } else if cracked {
                if cell.hp == 1 {
                    "tile-rock-crack2.webp"
                } else {
                    "tile-rock-crack1.webp"
                }
            } else if cell.kind == CellKind::Hard {
                "tile-hard.webp"
            } else if cell.kind == CellKind::Chest {
                "tile-chest.webp"
            } else {
                "tile-rock.webp"
            };
            let mut tile = div()
                .id(("mine-cell", index))
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(41.))
                .flex_none()
                .child(mine_art(art, 41.));
            if cell.revealed && matches!(cell.kind, CellKind::Ore | CellKind::Fossil) {
                let group = if cell.kind == CellKind::Ore {
                    "ore"
                } else {
                    "fossil"
                };
                tile = tile.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .top(px(4.))
                        .child(mine_art(&format!("{group}-{}.webp", cell.key), 33.)),
                );
            }
            if self.mine_ui.bombing
                && !cell.revealed
                && self.mine_ui.target.is_some_and(|j| {
                    (index / 6).abs_diff(j / 6) <= 1 && (index % 6).abs_diff(j % 6) <= 1
                })
            {
                tile = tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_md()
                        .bg(gpui::rgba(0xff612698)),
                );
            }
            if reachable {
                tile = tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .border_2()
                        .border_color(rgb(if self.mine_ui.bombing {
                            0xffb74c
                        } else {
                            0xffed9d
                        }))
                        .into_any_element(),
                );
            }
            if !cell.revealed && !reachable {
                tile = tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(rgb(0x553a29))
                        .opacity(0.38)
                        .into_any_element(),
                );
            }
            if index == mine.stand {
                tile = tile.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .bottom(px(4.))
                        .child(self.pig_portrait(32.)),
                );
            }
            if reachable && mine.remaining_hits(index) < mine.hits_needed(index) {
                tile = tile.child(
                    div()
                        .absolute()
                        .right(px(1.))
                        .top(px(1.))
                        .rounded_full()
                        .bg(rgb(0xfff2d2))
                        .px(px(3.))
                        .text_size(px(8.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x52381f))
                        .child(mine.remaining_hits(index).to_string()),
                );
            }
            if reachable {
                tile = tile
                    .cursor_pointer()
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if this.mine_ui.bombing {
                            this.mine_ui.target = hovered.then_some(index);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.mine_ui.target = None;
                        let blast = std::mem::take(&mut this.mine_ui.bombing);
                        this.play_with_wallet(cx, |save, now, coins| {
                            if blast {
                                save.mine.blast(index, now, coins)
                            } else {
                                save.mine.dig(index, now, coins)
                            }
                        });
                    }));
            }
            board = board.child(tile);
        }
        root = root.child(board);

        let combo_live = mine.combo_count >= 2 && now.saturating_sub(mine.combo_at_ms) <= COMBO_MS;
        let bonus_live = mine.last_bonus > 0 && now.saturating_sub(mine.last_action_at_ms) <= 900;
        if combo_live || bonus_live {
            let label = if combo_live && bonus_live {
                format!("连挖 ×{} · +{}", mine.combo_count, mine.last_bonus)
            } else if combo_live {
                format!("连挖 ×{}", mine.combo_count)
            } else {
                format!("+{} 金币", mine.last_bonus)
            };
            root = root.child(
                div()
                    .absolute()
                    .left(px(92.))
                    .top(px(60.))
                    .rounded_full()
                    .bg(rgb(0xef8539))
                    .border_1()
                    .border_color(rgb(0xffefc6))
                    .px(px(9.))
                    .py(px(3.))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(label),
            );
        }

        // Context action and wooden tool tray use the lower 90 px of the canvas.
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
            "领取离线矿石".into()
        } else if can_descend {
            format!("下到B{}F", mine.depth + 1)
        } else if bottom {
            "到达最深层 · 打开电梯".into()
        } else if ladder {
            "矿镐等级不足 · 打开装备".into()
        } else {
            "返回矿口".into()
        };
        // Paint the wooden tray first so the proportional main button remains
        // visible above it.
        root = root.child(self.mine_plank(mine, cx));
        root = root.child(
            div()
                .id("mine-main-action")
                .absolute()
                .left(px(98.))
                .top(px(460.))
                // ui-main.webp is 256×94. The button stays proportional so
                // its rounded wood frame is not squashed in the window.
                .w(px(110.))
                .h(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(mine_background("ui-main.webp", gpui::ObjectFit::Contain))
                .child(
                    div()
                        .relative()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x593b25))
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
                })),
        );
        root = root.child(
            div()
                .id("mine-exit")
                .absolute()
                .right(px(11.))
                .top(px(12.))
                .rounded_full()
                .bg(rgb(0xfff2d2))
                .border_1()
                .border_color(rgb(0xd6ac76))
                .px(px(7.))
                .py(px(3.))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x5b3d29))
                .cursor_pointer()
                .child("退出")
                .on_click(cx.listener(Self::back_click)),
        );

        if let Some(msg) = &self.notice {
            root = root.child(
                div()
                    .absolute()
                    .top(px(66.))
                    .left(px(14.))
                    .w(px(262.))
                    .rounded_full()
                    .px(px(7.))
                    .text_size(px(11.))
                    .truncate()
                    .text_center()
                    .text_color(rgb(0xffefcd))
                    .bg(gpui::rgba(0x422d20ed))
                    .child(msg.clone()),
            );
        }
        if self.mine_ui.drawer != MineDrawer::None {
            let contents = match self.mine_ui.drawer {
                MineDrawer::Bag => self.ore_bag(mine, cx).into_any_element(),
                MineDrawer::Gear => self.mine_gear(mine, now, cx).into_any_element(),
                MineDrawer::Lift => self.lift(mine, cx).into_any_element(),
                MineDrawer::None => div().into_any_element(),
            };
            let title = match self.mine_ui.drawer {
                MineDrawer::Bag => "矿袋",
                MineDrawer::Gear => "矿工装备",
                MineDrawer::Lift => "电梯站点",
                MineDrawer::None => "",
            };
            root = root.child(
                div()
                    .id("mine-drawer-panel")
                    .occlude()
                    .absolute()
                    .left(px(8.))
                    .top(px(73.))
                    .w(px(276.))
                    .h(px(374.))
                    .rounded(px(14.))
                    .border_3()
                    .border_color(rgb(0xa8794a))
                    .bg(rgb(0xfff8e3))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(12.))
                            .top(px(8.))
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0x65462e))
                            .rounded(px(6.))
                            .px(px(5.))
                            .bg(rgb(0xfff8e3))
                            .child(title),
                    )
                    .child(
                        div()
                            .absolute()
                            .id("close-mine")
                            .right(px(9.))
                            .top(px(5.))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0x65462e))
                            .px(px(5.))
                            .rounded_full()
                            .bg(rgb(0xffefd9))
                            .child("×")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mine_ui.drawer = MineDrawer::None;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("mine-drawer-body")
                            .bg(rgb(0xfffdf7))
                            .rounded(px(9.))
                            .p(px(6.))
                            .absolute()
                            .left(px(17.))
                            .top(px(34.))
                            .right(px(17.))
                            .bottom(px(20.))
                            .overflow_y_scroll()
                            .child(contents),
                    ),
            );
        }
        root.into_any_element()
    }

    fn mine_plank(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let tray = div()
            .absolute()
            .left(px(0.))
            .top(px(454.))
            .w(px(292.))
            // ui-plank.webp is 600×135 at the window's 292px width.
            .h(px(66.));
        let tray = tray.child(
            crate::pages::ext_art::load("mine/ui-plank.webp")
                .map(|image| {
                    gpui::img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element()
                })
                .unwrap_or_else(|| {
                    div()
                        .absolute()
                        .inset_0()
                        .bg(rgb(0x9a633a))
                        .into_any_element()
                }),
        );
        let buttons = [
            ("bag", "ui-bag.webp"),
            ("gear", pick_icon(mine.pickaxe)),
            ("bomb", "tool-bomb.webp"),
            ("lift", "tool-lift.webp"),
        ];
        let has_bombs = mine.bombs > 0;
        let mut tray = tray;
        for (i, (kind, art)) in buttons.into_iter().enumerate() {
            let drawer = match kind {
                "bag" => MineDrawer::Bag,
                "gear" => MineDrawer::Gear,
                _ => MineDrawer::Lift,
            };
            let active = (kind != "bomb" && self.mine_ui.drawer == drawer)
                || (kind == "bomb" && self.mine_ui.bombing);
            // pickaxe, bomb and lift flank the proportional main action, with
            // the bag pinned to the right edge.
            let x = [252., 8., 54., 212.][i];
            let key = kind;
            let icon = art;
            tray = tray.child(
                div()
                    .id(("mine-tool", i))
                    .absolute()
                    .left(px(x))
                    .top(px(12.))
                    .w(px(40.))
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(active, |s| s.bg(rgb(0xf5d18a)).rounded(px(10.)))
                    .child(
                        crate::pages::ext_art::load("mine/ui-slot.webp")
                            .map(|image| {
                                gpui::img(image)
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .object_fit(gpui::ObjectFit::Contain)
                                    .into_any_element()
                            })
                            .unwrap_or_else(|| {
                                div()
                                    .absolute()
                                    .inset_0()
                                    .bg(rgb(0x70492d))
                                    .into_any_element()
                            }),
                    )
                    .child(mine_art(icon, 25.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match key {
                            "bag" => {
                                this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Bag {
                                    MineDrawer::None
                                } else {
                                    MineDrawer::Bag
                                }
                            }
                            "gear" => {
                                this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Gear {
                                    MineDrawer::None
                                } else {
                                    MineDrawer::Gear
                                }
                            }
                            "lift" => {
                                this.mine_ui.drawer = if this.mine_ui.drawer == MineDrawer::Lift {
                                    MineDrawer::None
                                } else {
                                    MineDrawer::Lift
                                }
                            }
                            "bomb" if has_bombs => {
                                this.mine_ui.bombing = !this.mine_ui.bombing;
                                this.mine_ui.drawer = MineDrawer::None;
                            }
                            _ => {}
                        }
                        cx.notify();
                    })),
            );
        }
        tray = tray.child(
            div()
                .absolute()
                .left(px(67.))
                .top(px(4.))
                .w(px(17.))
                .rounded_full()
                .bg(rgb(0xc75032))
                .text_center()
                .text_size(px(8.))
                .text_color(rgb(0xffffff))
                .child(mine.bombs.to_string()),
        );
        let bag_count = mine.ores.iter().map(|o| o.amount).sum::<u32>();
        if bag_count > 0 {
            tray = tray.child(
                div()
                    .absolute()
                    .right(px(3.))
                    .top(px(0.))
                    .w(px(22.))
                    .rounded_full()
                    .bg(rgb(0xc75032))
                    .text_center()
                    .text_size(px(8.))
                    .text_color(rgb(0xffffff))
                    .child(bag_count.to_string()),
            );
        }
        tray
    }
}
