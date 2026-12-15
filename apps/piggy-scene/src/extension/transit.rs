//! Doorway travel keeps a visible walk on both sides of a short, opaque cut.
use super::{Game, layout::Style, portals::Portal};
use bevy::prelude::*;

const ENTER_SECS: f32 = 0.72;
const FADE_SECS: f32 = 0.26;
const EXIT_SECS: f32 = 0.78;
const WALK_OUT: f32 = 0.85;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Phase {
    Approach,
    Enter,
    FadeOut,
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Travel {
    pub(super) portal: Portal,
    pub(super) phase: Phase,
    pub(super) elapsed: f32,
    pub(super) start: Vec3,
}

impl Travel {
    pub(super) fn approach(portal: Portal) -> Self {
        Self {
            portal,
            phase: Phase::Approach,
            elapsed: 0.,
            start: portal.approach,
        }
    }

    pub(super) fn enter(portal: Portal, start: Vec3) -> Self {
        Self {
            portal,
            phase: Phase::Enter,
            elapsed: 0.,
            start,
        }
    }

    fn opacity(self) -> f32 {
        fade_alpha(self.phase, self.elapsed)
    }
}

fn fade_alpha(phase: Phase, elapsed: f32) -> f32 {
    match phase {
        Phase::Approach => 0.,
        Phase::Enter => ((elapsed - 0.43) / 0.29).clamp(0., 1.) * 0.56,
        Phase::FadeOut => 0.56 + (elapsed / FADE_SECS).clamp(0., 1.) * 0.44,
        Phase::Exit => 1. - (elapsed / EXIT_SECS).clamp(0., 1.),
    }
}

#[derive(Component)]
pub(super) struct Overlay;

pub(super) fn overlay(game: Res<Game>, mut color: Query<&mut BackgroundColor, With<Overlay>>) {
    let alpha = game.transit.map_or(0., Travel::opacity);
    let tint = match game.style {
        Style::Aero => (0.82, 0.89, 0.91),
        Style::Warm => (0.90, 0.82, 0.70),
    };
    for mut color in &mut color {
        color.0 = Color::srgba(tint.0, tint.1, tint.2, alpha);
    }
}

pub(super) fn overlay_node() -> impl Bundle {
    (
        Overlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::NONE),
        bevy::picking::Pickable::IGNORE,
        bevy::ui::FocusPolicy::Pass,
        GlobalZIndex(100),
    )
}

pub(super) fn delta(phase: Phase) -> f32 {
    match phase {
        Phase::Approach => f32::INFINITY,
        Phase::Enter => ENTER_SECS,
        Phase::FadeOut => FADE_SECS,
        Phase::Exit => EXIT_SECS,
    }
}

pub(super) fn walk_out() -> f32 {
    WALK_OUT
}

pub(super) fn entry_point(portal: Portal) -> Vec3 {
    match portal.kind {
        super::portals::PortalKind::StairUp | super::portals::PortalKind::StairDown => {
            portal.threshold
        }
        super::portals::PortalKind::Door | super::portals::PortalKind::Outdoor => {
            portal.threshold + portal.forward * 0.55
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opacity_only_covers_the_scene_cut_and_exit() {
        assert_eq!(fade_alpha(Phase::Approach, 0.4), 0.);
        assert!((fade_alpha(Phase::FadeOut, FADE_SECS / 2.) - 0.78).abs() < 0.001);
        assert!((fade_alpha(Phase::Exit, EXIT_SECS / 2.) - 0.5).abs() < 0.001);
    }
}
