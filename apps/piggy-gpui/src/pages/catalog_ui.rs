//! Shared controls for the wardrobe and the clothing shop.
use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::WardrobeRarity;

pub(crate) const PAGE_SIZE: usize = 6;
const GAP: f32 = 5.;
const TILE_EDGE: f32 = (theme::PANEL_WIDTH - 2. * theme::CONTENT_PAD_X - 2. * GAP) / 3.;
pub(super) const GRID_HEIGHT: f32 = TILE_EDGE * 2. + GAP;

pub(super) fn catalog_grid() -> Div {
    div()
        .grid()
        .grid_cols(3)
        .grid_rows(2)
        .gap(px(GAP))
        .h(px(GRID_HEIGHT))
        .flex_shrink_0()
}

pub(crate) fn segment(
    id: String,
    label: impl Into<gpui::SharedString>,
    active: bool,
) -> gpui::Stateful<Div> {
    div()
        .id(gpui::SharedString::from(id))
        .flex()
        .min_w_0()
        .h(px(26.))
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(if active {
            theme::PRIMARY
        } else {
            theme::BORDER
        }))
        .bg(rgb(if active { theme::PRIMARY } else { theme::BG }))
        .text_color(rgb(if active { 0xffffff } else { theme::TEXT_BODY }))
        .text_size(px(11.))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| {
            s.bg(rgb(if active {
                theme::PRIMARY_ACTIVE
            } else {
                theme::PRIMARY_SOFT
            }))
        })
        .child(label.into())
}

pub(crate) fn catalog_tile(
    id: String,
    image: Option<impl Into<gpui::ImageSource>>,
    label: &str,
    selected: bool,
    badge: Option<(String, bool)>,
) -> gpui::Stateful<Div> {
    div()
        .id(gpui::SharedString::from(id))
        .relative()
        .flex()
        .flex_col()
        .min_w_0()
        .h(px(TILE_EDGE))
        .items_center()
        .justify_end()
        .pb(px(4.))
        .rounded(px(13.))
        .border_2()
        .bg(rgb(if selected { 0xfff3d6 } else { theme::BG }))
        .border_color(rgb(if selected {
            0xe4a236
        } else {
            theme::BORDER_LIGHT
        }))
        .hover(move |s| {
            s.bg(rgb(0xfff2da))
                .border_color(rgb(if selected { 0xe4a236 } else { theme::PRIMARY }))
        })
        .cursor_pointer()
        .child(match image {
            Some(image) => gpui::img(image)
                .size(px(52.))
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .text_size(px(11.))
                .child("暂无预览")
                .into_any_element(),
        })
        .child(
            div()
                .w_full()
                .px(px(3.))
                .text_center()
                .text_size(px(10.))
                .line_height(px(14.))
                .text_color(rgb(theme::TEXT_BODY))
                .truncate()
                .child(label.to_owned()),
        )
        .when_some(badge, |tile, (text, owned)| {
            tile.child(
                div()
                    .absolute()
                    .top(px(2.))
                    .right(px(2.))
                    .rounded_full()
                    .px(px(4.))
                    .bg(rgb(if owned { theme::PRIMARY_SOFT } else { 0xffebbc }))
                    .text_color(rgb(if owned {
                        theme::PRIMARY_ACTIVE
                    } else {
                        0x85521c
                    }))
                    .text_size(px(9.))
                    .line_height(px(13.))
                    .whitespace_nowrap()
                    .child(text),
            )
        })
}

pub(crate) fn pagination(
    page: usize,
    pages: usize,
    change: impl Fn(&mut PiggyPanel, usize) + 'static,
    cx: &mut Context<PiggyPanel>,
) -> Div {
    let pages = pages.max(1);
    let page = page.min(pages - 1);
    let change = std::rc::Rc::new(change);
    let arrow = |id, label, target: usize| {
        let change = change.clone();
        div()
            .id(id)
            .flex()
            .w(px(34.))
            .h(px(22.))
            .rounded_full()
            .items_center()
            .justify_center()
            .text_size(px(15.))
            .text_color(rgb(theme::TEXT_MUTED))
            .when(target == page, |b| b.opacity(0.4))
            .when(target != page, |b| {
                b.bg(rgb(theme::SAND))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme::PRIMARY_SOFT)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        change(this, target);
                        cx.notify();
                    }))
            })
            .child(label)
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(22.))
        .gap(px(9.))
        .child(arrow("catalog-prev", "‹", page.saturating_sub(1)))
        .child(
            div()
                .w(px(66.))
                .text_center()
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(format!("{} / {pages}", page + 1)),
        )
        .child(arrow("catalog-next", "›", (page + 1).min(pages - 1)))
}

pub(crate) fn rarity_label(rarity: WardrobeRarity) -> &'static str {
    match rarity {
        WardrobeRarity::Common => "普通",
        WardrobeRarity::Rare => "稀有",
        WardrobeRarity::Epic => "史诗",
        WardrobeRarity::Limited => "限定",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wardrobe_and_shop_always_keep_both_tile_rows_before_the_pager() {
        for count in 0..=PAGE_SIZE {
            let mut grid = catalog_grid().children((0..count).map(|_| div().h(px(TILE_EDGE))));
            let style = grid.style();
            assert_eq!(style.grid_cols, Some(3));
            assert_eq!(style.grid_rows, Some(2));
            assert_eq!(style.size.height, Some(px(2. * TILE_EDGE + GAP).into()));
        }
    }
}
