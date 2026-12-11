//! Small motion primitives shared by the panel's existing controls.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, BoxShadow, Div, ElementId, StyleRefinement, Styled, div,
    linear_color_stop, linear_gradient, prelude::*, px, relative, rgba,
};

use crate::theme;

pub(super) fn depth(
    style: StyleRefinement,
    shift: f32,
    shadow: Option<BoxShadow>,
) -> StyleRefinement {
    style.top(px(shift)).shadow(shadow.into_iter().collect())
}

fn ease_out(progress: f32) -> f32 {
    1. - (1. - progress).powi(3)
}

#[derive(Clone, Copy)]
pub enum EntryMotion {
    Open,
    Page,
    Slide { direction: f32 },
    Menu,
}

pub fn enter(
    id: impl Into<ElementId>,
    kind: EntryMotion,
    strength: f32,
    child: AnyElement,
) -> AnyElement {
    if strength == 0. {
        return child;
    }
    let (duration, offset, opacity) = match kind {
        EntryMotion::Open => (180, (0., 6.), 0.),
        EntryMotion::Page => (170, (0., 5.), 0.70),
        EntryMotion::Slide { direction } => (250, (direction * 32., 0.), 0.70),
        EntryMotion::Menu => (160, (0., -3.), 0.),
    };
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .child(child)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(duration)).with_easing(ease_out),
            move |entry, t| {
                entry
                    .left(px(offset.0 * (1. - t) * strength))
                    .top(px(offset.1 * (1. - t) * strength))
                    .opacity(opacity + (1. - opacity) * t)
            },
        )
        .into_any_element()
}

pub const TOAST_DURATION: Duration = Duration::from_millis(4600);

pub fn toast(id: u64, banner: Div, strength: f32) -> AnyElement {
    if strength == 0. {
        return banner.into_any_element();
    }
    banner
        .overflow_hidden()
        .with_animation(
            ("panel-toast", id),
            Animation::new(TOAST_DURATION),
            |banner, phase| {
                let fullness =
                    ease_out((phase / 0.07).min(1.)).min(ease_out(((1. - phase) / 0.14).min(1.)));
                banner
                    .opacity(fullness)
                    .max_h(px(72. * fullness))
                    .mb(px(9. * fullness))
                    .py(px(8. * fullness))
            },
        )
        .into_any_element()
}

pub fn holographic_shine(strength: f32) -> AnyElement {
    let shine = div().absolute().inset(px(0.)).overflow_hidden();
    if strength == 0. {
        return shine.into_any_element();
    }
    shine
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(relative(0.6))
                .bg(linear_gradient(
                    112.,
                    linear_color_stop(rgba(0xe9d3ff00), 0.05),
                    linear_color_stop(rgba(0xfffcff72), 0.96),
                ))
                .with_animation(
                    "resident-shine",
                    Animation::new(Duration::from_millis(2400)).repeat(),
                    move |band, t| {
                        band.left(relative(-0.6 + 1.66 * t))
                            .opacity(strength.min(1.))
                    },
                ),
        )
        .into_any_element()
}

pub(super) fn raised_tile(style: StyleRefinement) -> StyleRefinement {
    depth(style, -2., Some(theme::tile_shadow(5.)))
}

pub(super) fn pressed_tile(style: StyleRefinement) -> StyleRefinement {
    depth(style, 2., Some(theme::tile_shadow(1.)))
}

pub(super) fn pulse(id: impl Into<ElementId>, badge: Div, strength: f32) -> AnyElement {
    if strength == 0. {
        return badge.into_any_element();
    }
    badge
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1400)).repeat(),
            move |badge, t| {
                let swell = (1. - (t * std::f32::consts::TAU).cos()) * 0.5 * strength;
                badge
                    .h(px(16. + 2.88 * swell))
                    .min_w(px(17. + 3.06 * swell))
            },
        )
        .into_any_element()
}
