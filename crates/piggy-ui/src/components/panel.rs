//! Panel shell and scrollable content area.

use gpui::{Div, Stateful, div, prelude::*, px, relative, rgb};

use crate::theme;

/// The 292px cream card that hosts every panel screen.
///
/// The window itself is transparent and undecorated; this card draws the
/// border, radius, and shadow that the old `.dp-card` had.
pub fn panel_shell() -> Div {
    panel_shell_width(theme::PANEL_WIDTH)
}

/// Same shell with a caller-supplied width (desktop panel-size setting).
pub fn panel_shell_width(width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(width))
        .h_full()
        .bg(rgb(theme::BG))
        .text_color(rgb(theme::TEXT_BODY))
        .text_size(px(11.))
        .line_height(relative(1.3))
        .rounded(px(theme::RADIUS_CARD))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .overflow_hidden()
        .shadow(vec![theme::panel_shadow()])
}

/// Scrollable content region matching `.dp-content`.
///
/// `id` is required by GPUI to keep the scroll offset across rerenders.
pub fn panel_content() -> Stateful<Div> {
    div()
        .id("piggy-panel-content")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(theme::CONTENT_PAD_X))
        .pt(px(theme::CONTENT_PAD_TOP))
        .pb(px(theme::CONTENT_PAD_BOTTOM))
}

/// The header stays outside the viewport. The single, non-shrinking body also
/// gives the host an intrinsic height even when the compositor caps the window.
#[derive(IntoElement)]
pub struct PanelFrame {
    frame: Div,
    notice: Option<gpui::AnyElement>,
    header: Div,
    viewport: Stateful<Div>,
    body: Div,
    rows: usize,
}

impl PanelFrame {
    pub fn new(
        scroll: &gpui::ScrollHandle,
        measure: impl Fn(f32, &mut gpui::App) + 'static,
    ) -> Self {
        let measured = scroll.clone();
        let frame = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .on_children_prepainted(move |children, _, cx| {
                if let Some(body) = measured.bounds_for_item(0) {
                    // The last child is the viewport. Measure everything above
                    // it (header and optional multiline notice) at actual width.
                    let fixed = children
                        .iter()
                        .rev()
                        .skip(1)
                        .map(|child| f32::from(child.size.height))
                        .sum::<f32>();
                    measure(4. + fixed + f32::from(body.size.height), cx);
                }
            });
        let viewport = div()
            .id("panel-body")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(scroll);
        let header = div()
            .flex_none()
            .h(px(HEADER_HEIGHT))
            .pt(px(theme::CONTENT_PAD_TOP))
            .px(px(theme::CONTENT_PAD_X))
            .when(scroll.offset().y < px(0.), |bar| {
                bar.border_b_1().border_color(rgb(theme::BORDER_LIGHT))
            });
        Self {
            frame,
            notice: None,
            header,
            viewport,
            rows: 0,
            body: div()
                .flex()
                .flex_col()
                .flex_none()
                .px(px(theme::CONTENT_PAD_X))
                .pt(px(5.))
                .pb(px(theme::CONTENT_PAD_BOTTOM)),
        }
    }

    pub fn notice(mut self, banner: gpui::AnyElement) -> Self {
        self.notice = Some(div().flex_none().child(banner).into_any_element());
        self
    }

    pub fn header(mut self, row: Div) -> Self {
        self.header = self.header.child(row);
        self
    }
}

const HEADER_HEIGHT: f32 = theme::CONTENT_PAD_TOP + 26. + 5.;

impl ParentElement for PanelFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.body.extend(elements.into_iter().map(|row| {
            let index = self.rows;
            self.rows += 1;
            crate::juice::entrance(("panel-row", index), index, row)
        }));
    }
}

impl RenderOnce for PanelFrame {
    fn render(self, _: &mut gpui::Window, _: &mut gpui::App) -> impl IntoElement {
        self.frame
            .child(self.header)
            .children(self.notice)
            .child(self.viewport.child(self.body))
    }
}
