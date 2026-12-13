//! Short, interruptible panel transitions. All state belongs to the mounted
//! element. Layout, scroll metrics, pointer targets and popup anchors stay put.
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, PaintTransform, Pixels, SharedString, Size, Window, point, px, size,
};
use std::time::{Duration, Instant};

struct Strength(f32);
impl gpui::Global for Strength {}

/// Install once per render so toggling reduced motion also stops active feedback.
pub fn configure(window: &mut Window, cx: &mut App, intensity: u8) {
    let amount = (f32::from(intensity) / 100.).min(1.5);
    if cx
        .try_global::<Strength>()
        .is_none_or(|level| level.0 != amount)
    {
        cx.set_global(Strength(amount));
    }
    window.set_button_transform((amount > 0.).then_some(button));
}

fn strength(cx: &App) -> f32 {
    cx.try_global::<Strength>().map_or(0., |s| s.0)
}

pub fn spring(t: f32) -> f32 {
    let u = t.clamp(0., 1.) - 1.;
    1. + u * u * (2.55 * u + 1.55)
}

/// Keep the movement of the outer edge small even on full-width rows.
fn intensity(width: f32) -> f32 {
    (52. / width.max(52.)).clamp(0.18, 1.)
}

pub fn stagger(index: usize) -> Duration {
    Duration::from_millis(25 * index.min(8) as u64)
}

#[derive(Default)]
struct ButtonState {
    from: f32,
    target: f32,
    start: Option<Instant>,
}

impl ButtonState {
    fn sample(&mut self, now: Instant, target: f32) -> (f32, bool) {
        let mut value = self.target;
        if let Some(start) = self.start {
            let pressing = self.target < 0.;
            let t = now.duration_since(start).as_secs_f32() / if pressing { 0.065 } else { 0.235 };
            if t >= 1. {
                self.start = None;
            } else {
                let blend = if pressing {
                    1. - (1. - t).powi(3)
                } else {
                    spring(t)
                };
                value = self.from + (self.target - self.from) * blend;
            }
        }
        if self.target != target {
            self.from = value;
            self.target = target;
            self.start = Some(now);
        }
        (value, self.start.is_some())
    }
}

fn button(
    id: &GlobalElementId,
    bounds: Size<Pixels>,
    hovered: bool,
    pressed: bool,
    window: &mut Window,
    cx: &App,
) -> PaintTransform {
    let target = if pressed {
        -1.
    } else if hovered {
        1.
    } else {
        0.
    };
    window.with_element_state::<ButtonState, _>(id, |state, window| {
        let mut state = state.unwrap_or_default();
        let (value, running) = state.sample(Instant::now(), target);
        if running {
            window.request_animation_frame();
        }
        let gain = intensity(bounds.width.into()) * strength(cx) * value;
        let vertical_scale = if gain < 0. { 0.106 } else { 0.054 };
        let transform = PaintTransform {
            scale: size(1. + 0.054 * gain, 1. + vertical_scale * gain),
            offset: point(px(0.), px(-2.2 * gain)),
            ..Default::default()
        };
        (transform, state)
    })
}

enum Cue {
    Enter {
        delay: Duration,
        lift: f32,
        zoom: f32,
    },
    Value(SharedString),
}

struct Effect {
    id: ElementId,
    cue: Cue,
    child: AnyElement,
}

#[derive(Default)]
struct ValuePop {
    previous: Option<SharedString>,
    started: Option<Instant>,
}

impl ValuePop {
    fn sample(&mut self, value: &SharedString, now: Instant) -> Option<f32> {
        if self.previous.as_ref() != Some(value) && self.previous.replace(value.clone()).is_some() {
            self.started = Some(now);
        }
        let t = now.duration_since(self.started?).as_secs_f32() / 0.32;
        if t >= 1. {
            self.started = None;
            return None;
        }
        // Ease into the return, avoiding a velocity jump right at the peak.
        Some(if t < 0.3 {
            spring(t / 0.3)
        } else {
            1. - spring(((t - 0.3) / 0.7).powi(2))
        })
    }
}

pub fn value(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    child: impl IntoElement,
) -> AnyElement {
    Effect {
        id: id.into(),
        cue: Cue::Value(value.into()),
        child: child.into_any_element(),
    }
    .into_any()
}

pub fn entrance(id: impl Into<ElementId>, index: usize, child: impl IntoElement) -> AnyElement {
    Effect {
        id: id.into(),
        cue: Cue::Enter {
            delay: stagger(index),
            lift: 7.,
            zoom: 0.085,
        },
        child: child.into_any_element(),
    }
    .into_any()
}

pub fn pop(id: impl Into<ElementId>, child: impl IntoElement) -> AnyElement {
    Effect {
        id: id.into(),
        cue: Cue::Enter {
            delay: Duration::ZERO,
            lift: 4.,
            zoom: 0.048,
        },
        child: child.into_any_element(),
    }
    .into_any()
}

impl IntoElement for Effect {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

// Forward the original layout node, including absolute-positioned badges
// and grid items. A wrapper div here would change their flex/grid sizing.
impl Element for Effect {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let id = id.expect("effects always have an element ID");
        let amount = strength(cx);
        let now = Instant::now();
        let effect = match &self.cue {
            Cue::Enter { delay, lift, zoom } => {
                window.with_element_state::<Instant, _>(id, |start, _| {
                    let start = start.unwrap_or(now + *delay);
                    let t = now.saturating_duration_since(start).as_secs_f32() / 0.245;
                    let effect = (amount > 0. && t < 1.).then(|| {
                        let rest = (1. - spring(t)) * amount;
                        let scale = 1. - zoom * rest;
                        PaintTransform {
                            scale: size(scale, scale),
                            offset: point(px(0.), px(lift * rest)),
                            opacity: 1. - (1. - (t * 2.5).min(1.)).powi(2) * amount.min(1.),
                        }
                    });
                    (effect, start)
                })
            }
            Cue::Value(value) => window.with_element_state::<ValuePop, _>(id, |state, _| {
                let mut state = state.unwrap_or_default();
                let effect = state
                    .sample(value, now)
                    .filter(|_| amount > 0.)
                    .map(|pulse| {
                        let gain = pulse * amount;
                        let scale = 1. + 0.14 * gain * intensity(bounds.size.width.into());
                        PaintTransform {
                            scale: size(scale, 1. + 0.12 * gain),
                            offset: point(px(0.), px(-1.4 * gain)),
                            ..Default::default()
                        }
                    });
                (effect, state)
            }),
        };
        if let Some(effect) = effect {
            window.request_animation_frame();
            window.with_paint_transform(bounds, effect, |window| self.child.paint(window, cx));
        } else {
            self.child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accents_are_bounded_and_settle() {
        assert!(spring(0.).abs() < 0.00001);
        assert!(spring(0.6) > 1.);
        assert_eq!(spring(1.2), 1.);
        assert!(intensity(26.) > intensity(80.) && intensity(80.) > intensity(240.));
        assert_eq!(stagger(1), Duration::from_millis(25));
        assert_eq!(stagger(99), Duration::from_millis(200));
    }

    #[test]
    fn retargeting_preserves_position_then_releases_and_stops() {
        let start = Instant::now();
        let mut button = ButtonState::default();
        assert_eq!(button.sample(start, 0.), (0., false));
        button.sample(start, 1.);
        let mid = start + Duration::from_millis(70);
        let before = button.sample(mid, 1.);
        assert_eq!(button.sample(mid, -1.), before);
        let up = mid + Duration::from_millis(80);
        assert_eq!(button.sample(up, 1.), (-1., true));
        assert!(button.sample(up + Duration::from_millis(140), 1.).0 > 1.);
        assert_eq!(button.sample(up + Duration::from_secs(1), 1.), (1., false));
    }

    #[test]
    fn changing_values_restart_once_and_idle_values_never_request_frames() {
        let now = Instant::now();
        let mut state = ValuePop::default();
        assert_eq!(state.sample(&"50".into(), now), None);
        assert!(state.sample(&"51".into(), now).is_some());
        let later = now + Duration::from_millis(110);
        assert!(state.sample(&"51".into(), later).unwrap() > 0.9);
        assert!(state.sample(&"52".into(), later).unwrap().abs() < 0.0001);
        assert_eq!(
            state.sample(&"52".into(), later + Duration::from_secs(1)),
            None
        );
    }
}
