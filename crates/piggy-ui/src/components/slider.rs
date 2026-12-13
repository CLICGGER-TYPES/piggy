//! A controlled percentage slider. Preview while dragging, persist once on
//! release. Each mounted control owns its draft and pointer capture.
use super::TextField;
use crate::theme;
use gpui::{
    App, Bounds, DispatchPhase, ElementId, Entity, Focusable, FontWeight, KeyDownEvent,
    MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Window, canvas, div, prelude::*, px,
    relative, rgb,
};
use std::{ops::RangeInclusive, rc::Rc};

#[derive(Debug, Clone, Copy)]
pub enum SliderChange {
    Preview(u8),
    Commit(u8),
}

type Change = Rc<dyn Fn(SliderChange, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    range: RangeInclusive<u8>,
    value: u8,
    change: Change,
}

impl Slider {
    pub fn new(
        id: impl Into<ElementId>,
        range: RangeInclusive<u8>,
        value: u8,
        change: impl Fn(SliderChange, &mut App) + 'static,
    ) -> Self {
        assert!(range.start() < range.end());
        Self {
            id: id.into(),
            value: value.clamp(*range.start(), *range.end()),
            range,
            change: Rc::new(change),
        }
    }
}

fn at_pointer(range: &RangeInclusive<u8>, track: Bounds<Pixels>, x: Pixels) -> u8 {
    let fraction = ((x - track.left()) / track.size.width.max(px(1.))).clamp(0., 1.);
    *range.start() + (fraction * f32::from(range.end() - range.start())).round() as u8
}

fn parse(text: &str, range: &RangeInclusive<u8>) -> Option<u8> {
    let value = text
        .trim()
        .trim_end_matches('%')
        .trim()
        .parse::<i32>()
        .ok()?;
    Some(value.clamp(i32::from(*range.start()), i32::from(*range.end())) as u8)
}

struct State {
    range: RangeInclusive<u8>,
    change: Change,
    drag: Option<u8>,
    editor: Option<Entity<TextField>>,
}

impl State {
    fn finish(&mut self, cx: &mut App) {
        let typed = self
            .editor
            .take()
            .and_then(|input| parse(input.read(cx).content(), &self.range));
        if let Some(value) = self.drag.take().or(typed) {
            (self.change)(SliderChange::Commit(value), cx);
        }
    }

    fn preview(&mut self, value: u8, cx: &mut App) {
        if self.drag.replace(value) != Some(value) {
            (self.change)(SliderChange::Preview(value), cx);
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = *self.range.start();
        let end = *self.range.end();
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            cx.on_release(State::finish).detach();
            cx.observe_window_activation(window, |state: &mut State, window, cx| {
                if !window.is_window_active() {
                    state.finish(cx);
                    cx.notify();
                }
            })
            .detach();
            State {
                drag: None,
                editor: None,
                range: self.range.clone(),
                change: self.change.clone(),
            }
        });
        // Keep the latest callback when a host replaces its backing model.
        state.update(cx, |s, _| {
            s.change = self.change.clone();
            s.range = self.range.clone();
        });
        let value = state.read(cx).drag.unwrap_or(self.value);
        let ratio = f32::from(value - start) / f32::from(end - start);
        let active = state.read(cx).drag.is_some();
        let thumb = if active { 18. } else { 16. };
        let track_bounds = Rc::new(std::cell::Cell::new(Bounds::default()));
        let measure = track_bounds.clone();
        let down = state.clone();
        let motion = state.clone();
        let up = state.clone();
        let track = div()
            .id("track")
            .flex_1()
            .min_w_0()
            .h(px(30.))
            .px(px(9.))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                down.update(cx, |s, cx| {
                    let value = at_pointer(&s.range, track_bounds.get(), e.position.x);
                    s.preview(value, cx);
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(7.))
                    .rounded_full()
                    .bg(rgb(theme::SAND))
                    .child(
                        div()
                            .h_full()
                            .w(relative(ratio))
                            .rounded_full()
                            .bg(rgb(theme::PRIMARY)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(ratio))
                            .ml(px(-thumb / 2.))
                            .top(px((7. - thumb) / 2.))
                            .size(px(thumb))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(theme::PRIMARY))
                            .bg(rgb(theme::BG))
                            .hover(|s| s.bg(rgb(theme::PRIMARY_SOFT)))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .rounded_full()
                                    .size(px(if active { 8. } else { 5. }))
                                    .bg(rgb(theme::PRIMARY)),
                            ),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| measure.set(bounds),
                            move |bounds, _, window, _| {
                                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                                    if phase == DispatchPhase::Capture
                                        && motion.read(cx).drag.is_some()
                                    {
                                        motion.update(cx, |s, cx| {
                                            if e.pressed_button == Some(MouseButton::Left) {
                                                s.preview(
                                                    at_pointer(&s.range, bounds, e.position.x),
                                                    cx,
                                                );
                                            } else {
                                                s.finish(cx);
                                                cx.notify();
                                            }
                                        });
                                        cx.stop_propagation();
                                    }
                                });
                                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                                    if phase == DispatchPhase::Capture
                                        && e.button == MouseButton::Left
                                        && up.read(cx).drag.is_some()
                                    {
                                        up.update(cx, |s, cx| {
                                            s.finish(cx);
                                            cx.notify();
                                        });
                                        cx.stop_propagation();
                                    }
                                });
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    ),
            );
        let step = |id: &'static str, text: &'static str, delta: i8| {
            let state = state.clone();
            div()
                .id(id)
                .flex_none()
                .size(px(23.))
                .rounded_full()
                .bg(rgb(theme::PRIMARY_SOFT))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(15.))
                .text_color(rgb(theme::PRIMARY_ACTIVE))
                .hover(|s| s.bg(rgb(theme::SAND)))
                .child(text)
                .on_click(move |_, _, cx| {
                    let value = value.saturating_add_signed(delta).clamp(start, end);
                    (state.read(cx).change.clone())(SliderChange::Commit(value), cx);
                })
        };
        let field = if let Some(input) = state.read(cx).editor.clone() {
            let key = state.clone();
            let outside = state.clone();
            div()
                .flex()
                .items_center()
                .w(px(54.))
                .flex_none()
                .on_key_down(move |e: &KeyDownEvent, window, cx| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "escape" | "tab") {
                        key.update(cx, |s, cx| {
                            if e.keystroke.key == "escape" {
                                s.editor = None;
                            } else {
                                s.finish(cx);
                            }
                            cx.notify();
                        });
                        window.blur();
                        cx.stop_propagation();
                    }
                })
                .on_mouse_down_out(move |_, window, cx| {
                    outside.update(cx, |s, cx| {
                        s.finish(cx);
                        cx.notify();
                    });
                    window.blur();
                })
                .child(div().flex_1().min_w_0().child(input))
                .child("%")
                .into_any_element()
        } else {
            let edit = state.clone();
            div()
                .id("percent")
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .w(px(54.))
                .h(px(27.))
                .bg(gpui::white())
                .rounded(px(10.))
                .border_1()
                .border_color(rgb(theme::BORDER))
                .text_color(rgb(theme::TEXT))
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.))
                .cursor(gpui::CursorStyle::IBeam)
                .hover(|s| s.border_color(rgb(theme::PRIMARY)))
                .child(format!("{value}%"))
                .on_click(move |_, window, cx| {
                    edit.update(cx, |s, cx| {
                        let input = cx.new(|cx| TextField::new(value.to_string(), "", Some(3), cx));
                        let focus = input.read(cx).focus_handle(cx);
                        input.update(cx, |field, cx| {
                            field.select_all(&super::text_field::SelectAll, window, cx)
                        });
                        window.focus(&focus);
                        s.editor = Some(input);
                        cx.notify();
                    });
                })
                .into_any_element()
        };
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(4.))
            .w_full()
            .flex_none()
            .child(track)
            .child(step("minus", "−", -1))
            .child(field)
            .child(step("plus", "+", 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_the_actual_track_and_clamps_beyond_its_edges() {
        let bounds = Bounds::new(gpui::point(px(20.), px(5.)), gpui::size(px(120.), px(7.)));
        let range = 50..=250;
        assert_eq!(
            [0., 20., 80., 140., 190.].map(|x| at_pointer(&range, bounds, px(x))),
            [50, 50, 150, 250, 250]
        );
    }

    #[test]
    fn exact_edits_are_bounded_and_invalid_drafts_are_ignored() {
        assert_eq!(
            ["185", "0", "222", "", "?"].map(|v| parse(v, &(70..=220))),
            [Some(185), Some(70), Some(220), None, None]
        );
    }
}
