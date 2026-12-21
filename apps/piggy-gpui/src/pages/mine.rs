//! Full-bleed mine window. Persistent mine state stays in the shared save.
use super::game_ui::{card, note, row};
use crate::*;
use gpui::prelude::*;
use piggy_core::mine::{self, COMBO_MS, CellKind, MAX_DEPTH, MAX_STAMINA, Mine, STAMINA_REGEN_MS};

mod chrome;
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
fn mine_art_rounded(key: &str, edge: f32, radius: f32) -> AnyElement {
    crate::pages::ext_art::load(&format!("mine/{key}"))
        .map(|image| {
            gpui::img(image)
                .size(px(edge))
                .rounded(px(radius))
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element()
        })
        .unwrap_or_else(|| div().size(px(edge)).rounded(px(radius)).into_any_element())
}

fn stamina_label(mine: &Mine, now: i64) -> String {
    let energy = mine.stamina_at(now);
    if energy == MAX_STAMINA {
        format!("{energy}/{MAX_STAMINA} · 已满")
    } else {
        format!("{energy}/{MAX_STAMINA} · +1/{}s", STAMINA_REGEN_MS / 1000)
    }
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
        let content = self.mine_content(cx);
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
                    .bg(rgb(0x5a3d29))
                    .p(px(4.))
                    .overflow_hidden()
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .rounded(px(18.))
                            .overflow_hidden()
                            .bg(rgb(0x3a281d))
                            .child(content),
                    ),
            )
            .into_any_element()
    }
    fn mine_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(save) = &self.save else {
            return empty_state("没有可用的存档").into_any_element();
        };
        let mine = &save.mine;
        let now = now_ms();
        let mut root = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(rgb(0x5b3d29));
        root = root.child(
            crate::pages::ext_art::load("mine/bg.webp")
                .map(|image| {
                    gpui::img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(px(18.))
                        .object_fit(gpui::ObjectFit::Cover)
                        .into_any_element()
                })
                .unwrap_or_else(|| {
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(18.))
                        .bg(rgb(0x67482f))
                        .into_any_element()
                }),
        );

        root = root.child(self.mine_hud(mine, now, cx));
        // 6 x 8 cells are fixed at 41 px with 3 px gaps; none can shrink.
        let mut board = div().relative().w(px(261.)).h(px(349.));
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
                .rounded(px(6.))
                .overflow_hidden()
                .child(mine_art_rounded(art, 41., 6.));
            if cell.revealed && matches!(cell.kind, CellKind::Ore | CellKind::Fossil) {
                let group = if cell.kind == CellKind::Ore {
                    "ore"
                } else {
                    "fossil"
                };
                tile = tile.child(div().absolute().left(px(4.)).top(px(4.)).child(
                    mine_art_rounded(&format!("{group}-{}.webp", cell.key), 33., 5.),
                ));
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
                        .rounded(px(6.))
                        .bg(gpui::rgba(0xff612698)),
                );
            }
            if reachable {
                tile = tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(6.))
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
                        .rounded(px(6.))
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
        root = root.child(
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(88.))
                .h(px(355.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .relative()
                        .w(px(267.))
                        .h(px(355.))
                        .p(px(1.))
                        .rounded(px(16.))
                        .border_2()
                        .border_color(rgb(0x2b1b12))
                        .bg(rgb(0x3d291b))
                        .overflow_hidden()
                        .child(board),
                ),
        );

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
                    .left(px(0.))
                    .right(px(0.))
                    .top(px(96.))
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .rounded_full()
                            .bg(rgb(0xef8539))
                            .border_1()
                            .border_color(rgb(0xffefc6))
                            .px(px(9.))
                            .py(px(3.))
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .whitespace_nowrap()
                            .child(label),
                    ),
            );
        }

        // The wooden tool tray anchors the bottom edge of the window.
        root = root.child(self.mine_tray(mine, now, cx));

        if let Some(msg) = &self.notice {
            root = root.child(
                div()
                    .absolute()
                    .top(px(86.))
                    .left(px(18.))
                    .right(px(18.))
                    .rounded(px(10.))
                    .px(px(8.))
                    .py(px(3.))
                    .text_size(px(10.5))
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
                    .left(px(10.))
                    .right(px(10.))
                    .top(px(88.))
                    .h(px(355.))
                    .rounded(px(16.))
                    .border_2()
                    .border_color(rgb(0xa8794a))
                    .bg(rgb(0xfff8e3))
                    .overflow_hidden()
                    .shadow(vec![gpui::BoxShadow {
                        color: gpui::rgba(0x2b190c38).into(),
                        blur_radius: px(5.),
                        ..theme::tile_shadow(2.)
                    }])
                    .child(
                        div()
                            .absolute()
                            .left(px(12.))
                            .right(px(8.))
                            .top(px(8.))
                            .h(px(26.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0x5a3c25))
                                    .child(title),
                            )
                            .child(
                                div()
                                    .id("close-mine")
                                    .w(px(26.))
                                    .h(px(26.))
                                    .flex_none()
                                    .rounded_full()
                                    .bg(rgb(0xffefd6))
                                    .border_1()
                                    .border_color(rgb(0xd8b481))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(0xffe4bd)))
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0x65462e))
                                    .child("×")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.mine_ui.drawer = MineDrawer::None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("mine-drawer-body")
                            .bg(rgb(0xfffdf7))
                            .border_1()
                            .border_color(rgb(0xe8d6b3))
                            .rounded(px(12.))
                            .p(px(7.))
                            .absolute()
                            .left(px(8.))
                            .right(px(8.))
                            .top(px(40.))
                            .bottom(px(8.))
                            .overflow_y_scroll()
                            .child(contents),
                    ),
            );
        }
        root.into_any_element()
    }
}
