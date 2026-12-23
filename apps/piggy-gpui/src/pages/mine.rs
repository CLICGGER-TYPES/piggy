//! The mine occupies the same compact column in the main and detached windows.
use crate::*;
use gpui::prelude::*;
use gpui::{Animation, AnimationExt};
use piggy_core::mine::{self, COMBO_MS, CellKind, MAX_DEPTH, MAX_STAMINA, Mine};
use theme::{
    BG, BG_CONTENT, BG_DISABLED, BORDER, CORAL, PRIMARY, PRIMARY_ACTIVE, PRIMARY_SOFT, SAND, TEXT,
    TEXT_MUTED,
};

mod chrome;
mod drawers;
#[cfg(test)]
mod tests;

const GOLD: u32 = 0xf4c521;
const GOLD_EDGE: u32 = 0xeccc70;
const GOLD_BG: u32 = 0xfff6cf;
const CORAL_BG: u32 = 0xffede9;
const CORAL_TEXT: u32 = 0xb73d23;
const COLUMNS: usize = 6;
const ROWS: usize = mine::GRID_CELLS / COLUMNS;
const TILE: f32 = 40.;
const TILE_GAP: f32 = 4.;
const BOARD_PAD: f32 = 6.;
const FRAME_PAD: f32 = 8.;
const SECTION_GAP: f32 = 6.;
const TITLE_HEIGHT: f32 = 28.;
const HEADER_GAP: f32 = 4.;
const STATUS_HEIGHT: f32 = 24.;
const MESSAGE_HEIGHT: f32 = 24.;
const ACTION_HEIGHT: f32 = 34.;
const CART_HEIGHT: f32 = 58.;
const DOCK_HEIGHT: f32 = 42.;

// Each board edge has a two-pixel border outside its padding.
const fn board_span(cells: usize) -> f32 {
    (TILE + TILE_GAP) * cells as f32 - TILE_GAP + 2. * (BOARD_PAD + 2.)
}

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
                .flex_none()
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element()
        })
        .unwrap_or_else(|| div().size(px(edge)).into_any_element())
}

fn line() -> Div {
    div().flex().items_center().gap(px(6.))
}

fn column() -> Div {
    div().flex().flex_col().gap(px(8.))
}

fn card() -> Div {
    column()
        .bg(rgb(BG))
        .border_2()
        .border_color(rgb(BORDER))
        .rounded(px(15.))
        .p(px(10.))
}

fn chip(bg: u32, border: u32) -> Div {
    line()
        .gap(px(3.))
        .h(px(24.))
        .px(px(8.))
        .rounded_full()
        .bg(rgb(bg))
        .border_2()
        .border_color(rgb(border))
}

fn meter(ratio: f32, color: u32) -> Div {
    div()
        .flex_1()
        .h(px(7.))
        .bg(rgb(BORDER))
        .rounded_full()
        .child(
            div()
                .h_full()
                .w(gpui::relative(ratio.clamp(0., 1.)))
                .bg(rgb(color))
                .rounded_full(),
        )
}

fn button(id: impl Into<gpui::ElementId>, primary: bool) -> gpui::Stateful<Div> {
    line()
        .id(id)
        .justify_center()
        .px(px(9.))
        .h(px(30.))
        .rounded_full()
        .whitespace_nowrap()
        .cursor_pointer()
        .font_weight(FontWeight::BOLD)
        .when(primary, |v| {
            v.bg(rgb(PRIMARY))
                .text_color(rgb(BG))
                .shadow(vec![theme::primary_edge(3.)])
                .hover(|s| s.bg(rgb(theme::PRIMARY_HOVER)))
        })
        .when(!primary, |v| {
            v.bg(rgb(BG_CONTENT))
                .border_2()
                .border_color(rgb(BORDER))
                .hover(|s| s.bg(rgb(PRIMARY_SOFT)))
        })
}

fn disabled(label: impl Into<String>) -> Div {
    chip(BG_DISABLED, BORDER)
        .justify_center()
        .h(px(30.))
        .text_color(rgb(TEXT_MUTED))
        .child(label.into())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MineDrawer {
    #[default]
    None,
    Bag,
    Lift,
    Gear,
    Album,
}
impl MineDrawer {
    const DOCK: [Self; 4] = [Self::Bag, Self::Lift, Self::Gear, Self::Album];

    fn name(self) -> &'static str {
        match self {
            Self::None => "宝石矿场",
            Self::Bag => "矿袋",
            Self::Gear => "装备猪",
            Self::Lift => "电梯",
            Self::Album => "图鉴",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::None => "pick-steel.webp",
            Self::Bag => "ore-gold.webp",
            Self::Gear => "pick-iron.webp",
            Self::Lift => "tool-lift.webp",
            Self::Album => "fossil-ammonite.webp",
        }
    }
}

#[derive(Default)]
pub(crate) struct MineUi {
    drawer: MineDrawer,
    selected_ore: Option<String>,
    restart: Option<u8>,
    bombing: bool,
    target: Option<usize>,
    message: Option<String>,
}

impl MineUi {
    pub(crate) fn tab_index(&self) -> usize {
        self.drawer as usize
    }

    fn open(&mut self, drawer: MineDrawer) {
        self.drawer = drawer;
        self.restart = None;
        self.bombing = false;
        self.target = None;
        self.message = None;
    }

    fn toggle_bomb(&mut self, bombs: u32) {
        if bombs == 0 {
            self.open(MineDrawer::Gear);
        } else {
            self.target = None;
            self.bombing = !self.bombing;
        }
    }

    fn in_blast(&self, index: usize) -> bool {
        self.bombing
            && index >= COLUMNS
            && self.target.is_some_and(|j| {
                (index / COLUMNS).abs_diff(j / COLUMNS) <= 1
                    && (index % COLUMNS).abs_diff(j % COLUMNS) <= 1
            })
    }
}

fn tile_key(mine: &Mine, index: usize) -> Option<String> {
    let cell = &mine.cells[index];
    let key = if cell.revealed {
        match cell.kind {
            CellKind::Ladder => "tile-ladder.webp",
            CellKind::Chest => "tile-chest-open.webp",
            CellKind::Fossil => return Some(format!("fossil-{}.webp", cell.key)),
            CellKind::Ore => return Some(format!("ore-{}.webp", cell.key)),
            _ if index == 2 => "tile-entrance.webp",
            _ => return None,
        }
    } else if cell.hp < mine.hits_needed(index) {
        if mine.hits_needed(index) - cell.hp == 1 {
            "tile-rock-crack1.webp"
        } else {
            "tile-rock-crack2.webp"
        }
    } else {
        match cell.kind {
            CellKind::Hard => "tile-hard.webp",
            _ => "tile-rock.webp",
        }
    };
    Some(key.into())
}

fn reward_icon(mine: &Mine, index: usize) -> Option<String> {
    let cell = &mine.cells[index];
    if !cell.revealed {
        return None;
    }
    match cell.kind {
        CellKind::Chest => match cell.key.as_str() {
            "coin" => Some("coin.webp".into()),
            "bomb" => Some("tool-bomb.webp".into()),
            _ => None, // Older saves did not record the contents.
        },
        CellKind::Ore | CellKind::Fossil => tile_key(mine, index),
        _ => None,
    }
}

fn has_artifact(cell: &mine::MineCell) -> bool {
    cell.revealed
        && matches!(
            cell.kind,
            CellKind::Chest | CellKind::Ore | CellKind::Fossil | CellKind::Ladder
        )
}

// Stand beside newly uncovered treasure so the entire sprite remains visible.
fn miner_tile(mine: &Mine) -> usize {
    let target = mine.stand;
    if !has_artifact(&mine.cells[target]) {
        return target;
    }
    mine.cells
        .iter()
        .enumerate()
        .position(|(i, cell)| {
            cell.revealed
                && !has_artifact(cell)
                && (i / COLUMNS).abs_diff(target / COLUMNS)
                    + (i % COLUMNS).abs_diff(target % COLUMNS)
                    == 1
        })
        .unwrap_or(target)
}

impl PiggyPanel {
    fn miner(&self, mine: &Mine, shared: bool) -> AnyElement {
        let edge = if shared { 23. } else { 35. };
        let pig = div()
            .absolute()
            .bottom(px(0.))
            .left(px(0.))
            .size(px(edge))
            .child(self.pig_portrait(edge))
            .when(!shared, |v| {
                v.child(
                    div()
                        .absolute()
                        .right(px(-4.))
                        .top(px(-3.))
                        .child(mine_art(pick_icon(mine.pickaxe), 17.)),
                )
            });
        let intensity = f32::from(self.view.anim_intensity) / 100.;
        if intensity > 0. && mine.last_action_at_ms > 0 {
            pig.with_animation(
                ("miner-hop", mine.digs as usize),
                Animation::new(Duration::from_millis(330)),
                move |v, phase| v.bottom(px((phase * std::f32::consts::PI).sin() * 5. * intensity)),
            )
            .into_any_element()
        } else {
            pig.into_any_element()
        }
    }

    /// A detached mine does not own the route of the main panel.
    fn mine_action(
        &mut self,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut Mine, i64, &mut i64) -> Result<String, String>,
    ) -> bool {
        let result = self.commit_game_for(AppKey::Mine, |save, now, coins| {
            save.mine.settle_helper(now);
            action(&mut save.mine, now, coins)
        });
        let ok = result.is_ok();
        self.mine_ui.message = Some(result.unwrap_or_else(|error| error));
        cx.notify();
        ok
    }

    pub(crate) fn render_mine_window(&self, cx: &mut Context<Self>) -> AnyElement {
        self.mine_content(false, cx)
    }

    pub(crate) fn render_mine_standalone(&self, cx: &mut Context<Self>) -> AnyElement {
        self.mine_content(true, cx)
    }

    fn mine_content(&self, detached: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(save) = &self.save else {
            return empty_state("没有可用的存档").into_any_element();
        };
        let now = now_ms();
        let mine = &save.mine;
        let root = column()
            .size_full()
            .overflow_hidden()
            .p(px(FRAME_PAD))
            .gap(px(SECTION_GAP))
            .bg(rgb(BG))
            .rounded(px(20.))
            .border_2()
            .border_color(rgb(0xd0c1a6))
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(TEXT))
            .child(self.mine_header(mine, now, detached, cx));
        // Mount exactly one surface below the header. Covered tiles cannot paint
        // through a drawer, receive pointer events, or fire a lingering blast.
        let root = if self.mine_ui.drawer == MineDrawer::None {
            root.child(self.mine_message(mine, cx))
                .child(self.mine_board(mine, cx))
                .child(self.mine_actions(mine, cx))
                .child(self.mine_cart(mine, now, cx))
        } else {
            root.child(self.mine_drawer(mine, cx))
        };
        root.child(self.mine_dock(cx)).into_any_element()
    }

    fn mine_board(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let mut board = div()
            .grid()
            .grid_cols(COLUMNS as u16)
            .grid_rows(ROWS as u16)
            .flex_none()
            .w(px(board_span(COLUMNS)))
            .h(px(board_span(ROWS)))
            .gap(px(TILE_GAP))
            .p(px(BOARD_PAD))
            .rounded(px(16.))
            .border_2()
            .border_color(rgb(0xd0c1a6))
            .bg(rgb(BORDER));
        let miner = miner_tile(mine);
        for (i, cell) in mine.cells.iter().enumerate() {
            let reachable = mine.can_dig(i);
            let blast = !cell.revealed && self.mine_ui.in_blast(i);
            let mut tile = div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(TILE))
                .rounded(px(7.))
                .overflow_hidden()
                .bg(rgb(0xf8f2e5));
            if let Some(key) = tile_key(mine, i) {
                let art = if i == miner && has_artifact(cell) {
                    div()
                        .absolute()
                        .top(px(0.))
                        .right(px(0.))
                        .child(mine_art(&key, 26.))
                        .into_any_element()
                } else {
                    mine_art(&key, if has_artifact(cell) { 32. } else { TILE })
                };
                tile = tile.child(art);
            }
            if cell.kind == CellKind::Chest
                && let Some(key) = reward_icon(mine, i)
            {
                tile = tile.child(
                    div()
                        .absolute()
                        .right(px(0.))
                        .bottom(px(0.))
                        .rounded_full()
                        .bg(rgb(GOLD_BG))
                        .child(mine_art(&key, 16.)),
                );
            }
            if i == miner {
                tile = tile.child(self.miner(mine, has_artifact(cell)));
            }
            if reachable || blast {
                tile = tile.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(7.))
                        .border_2()
                        .border_color(rgb(if blast { CORAL } else { GOLD_EDGE }))
                        .when(blast, |v| v.bg(gpui::rgba(0xff7e6b55))),
                );
            }
            if reachable && cell.hp < mine.hits_needed(i) {
                tile = tile.child(
                    div()
                        .absolute()
                        .right(px(3.))
                        .bottom(px(3.))
                        .px(px(4.))
                        .rounded_full()
                        .bg(rgb(GOLD_BG))
                        .child(cell.hp.to_string()),
                );
            }
            let tile = tile.id(("mine-tile", i)).when(reachable, |v| {
                v.cursor_pointer()
                    .hover(|s| s.opacity(0.8))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if this.mine_ui.bombing && (*hovered || this.mine_ui.target == Some(i)) {
                            this.mine_ui.target = hovered.then_some(i);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let blast = this.mine_ui.bombing;
                        if this.mine_action(cx, |mine, now, coins| {
                            if blast {
                                mine.blast(i, now, coins)
                            } else {
                                mine.dig(i, now, coins)
                            }
                        }) {
                            this.mine_ui.bombing = false;
                            this.mine_ui.target = None;
                        }
                    }))
            });
            board = board.child(tile);
        }
        div().flex().flex_none().justify_center().child(board)
    }
}
