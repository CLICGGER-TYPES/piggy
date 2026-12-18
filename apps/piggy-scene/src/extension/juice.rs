//! Springs affect only local transforms and paint. Flex layout and text
//! measurement are independent of hover, press and entrance progress.
use super::{
    Game,
    hud::{Button, Hud},
    *,
};

#[derive(Default, Clone, Copy)]
struct Spring {
    value: f32,
    velocity: f32,
}

impl Spring {
    fn tick(&mut self, target: f32, dt: f32, stiffness: f32, damping: f32) -> f32 {
        // Keep the integrator stable during low-power frames and shader stalls.
        let steps = (dt * 180.).ceil().clamp(1., 45.) as usize;
        let h = dt.min(0.25) / steps as f32;
        for _ in 0..steps {
            self.velocity += ((target - self.value) * stiffness - self.velocity * damping) * h;
            self.value += self.velocity * h;
        }
        if (target - self.value).abs() < 0.0005 && self.velocity.abs() < 0.006 {
            self.value = target;
            self.velocity = 0.;
        }
        self.value
    }
}

#[derive(Default, Clone, Copy)]
pub enum Cue {
    #[default]
    Still,
    Chevron,
    Menu,
    Choice(usize),
    Chat,
    Catalog,
    Card(usize),
}

impl Cue {
    fn open(self, hud: &Hud, game: &Game) -> bool {
        match self {
            Self::Still => true,
            Self::Menu | Self::Choice(_) | Self::Chevron => hud.menu,
            Self::Chat => hud.chat.open,
            Self::Catalog | Self::Card(_) => game.editor.active,
        }
    }

    fn delay(self, open: bool) -> f32 {
        match self {
            Self::Choice(i) => (if open { i } else { 9_usize.saturating_sub(i) }) as f32 * 0.026,
            Self::Menu if !open => 0.17,
            Self::Card(i) if open => i as f32 * 0.026,
            _ => 0.,
        }
    }
}

#[derive(Component, Default)]
pub struct UiJuice {
    cue: Cue,
    shown: bool,
    delay: f32,
    entrance: Spring,
    pop: Spring,
    hover: Spring,
    press: Spring,
    down: bool,
    selected: bool,
    sign: f32,
}

impl UiJuice {
    pub fn new(cue: Cue, visible: bool) -> Self {
        Self {
            cue,
            shown: visible,
            entrance: Spring {
                value: f32::from(visible),
                velocity: 0.,
            },
            ..default()
        }
    }
    pub fn still() -> Self {
        Self::new(Cue::Still, true)
    }
    pub fn changed(changed: bool) -> Self {
        let mut state = Self::still();
        if changed {
            state.pop.value = 0.14;
        }
        state
    }
    pub fn interactive(&self, hud: &Hud, game: &Game) -> bool {
        self.cue.open(hud, game) && self.entrance.value > 0.55
    }
}

fn hover_profile(size: Vec2) -> (f32, f32) {
    if size.x / size.y.max(1.) < 1.65 {
        (0.07, 2.2)
    } else {
        (0.03, 0.45)
    }
}

#[allow(clippy::type_complexity)]
pub fn animate(
    time: Res<Time>,
    game: Res<Game>,
    hud: Res<Hud>,
    mut nodes: Query<(
        Entity,
        &mut UiJuice,
        &ComputedNode,
        &mut UiTransform,
        &mut Visibility,
        Option<&Button>,
        Option<&Children>,
    )>,
    mut surfaces: Query<(&mut BackgroundColor, &mut BorderColor, &mut BoxShadow)>,
    mut texts: Query<&mut TextColor>,
    mut images: Query<&mut ImageNode>,
) {
    let dt = time.delta_secs();
    for (id, mut state, node, mut transform, mut visibility, button, children) in &mut nodes {
        let s = &mut *state;
        let open = s.cue.open(&hud, &game);
        if open != s.shown {
            s.delay = s.cue.delay(open);
            s.shown = open;
        }
        let step = (dt - s.delay).max(0.);
        s.delay = (s.delay - dt).max(0.);
        let progress = s.entrance.tick(f32::from(open), step, 740., 39.);
        if matches!(s.cue, Cue::Chevron) {
            transform.set_if_neq(UiTransform::from_rotation(Rot2::degrees(
                90. + 180. * progress,
            )));
            continue;
        }
        // Don't flash back into view on the return stroke of a closing spring.
        if !open && progress <= 0. {
            s.entrance = Spring::default();
        }
        let hidden = progress <= 0.;
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let mut hot = false;
        let mut down = false;
        if let Some(b) = button {
            let selected = b.action.selected(&game, &hud);
            if selected && !s.selected && open && progress > 0.5 {
                s.pop.value = 0.14;
            }
            s.selected = selected;
            hot = hud.hovered == Some(b.action);
            down = hot && hud.pressed == Some(b.action);
            let fade = progress.clamp(0., 1.);
            if let Ok((mut bg, mut border, mut shadow)) = surfaces.get_mut(id) {
                let (fill, edge, ink) = b.colors(game.style, selected, hot, down);
                bg.set_if_neq(BackgroundColor(fill.with_alpha(fill.alpha() * fade)));
                border.set_if_neq(BorderColor::all(edge.with_alpha(fade)));
                if let Some(layer) = shadow.0.first() {
                    let alpha = if b.raised() { fade } else { fade * 0.16 };
                    let color = if game.style == Style::Aero {
                        surface::rgb(0x55536a).with_alpha(alpha * 0.55)
                    } else if b.raised() {
                        surface::rgb(0x0b8e82).with_alpha(alpha)
                    } else {
                        surface::rgb(0x3d3428).with_alpha(alpha)
                    };
                    if layer.color != color {
                        shadow.0[0].color = color;
                    }
                }
                if let Some(children) = children {
                    for child in children.iter() {
                        if let Ok(mut color) = texts.get_mut(child) {
                            color.set_if_neq(TextColor(ink.with_alpha(fade)));
                        }
                        if let Ok(mut image) = images.get_mut(child)
                            && image.color.alpha() != fade
                        {
                            image.color.set_alpha(fade);
                        }
                    }
                }
            }
        }
        if s.down && !down && hot {
            s.pop.value = 0.07;
        }
        s.down = down;
        let hover = s.hover.tick(f32::from(hot && !down), dt, 610., 35.);
        let squash = s.press.tick(f32::from(down), dt, 1300., 51.);
        let pop = s.pop.tick(0., dt, 760., 35.);
        let (gain, tilt) = hover_profile(node.size());
        if s.sign == 0. {
            let index = match s.cue {
                Cue::Choice(i) | Cue::Card(i) => i,
                _ => id.to_bits() as usize,
            };
            s.sign = if index.is_multiple_of(2) { 1. } else { -1. };
        }
        let offset = match s.cue {
            Cue::Menu => -58.,
            Cue::Choice(_) => -15.,
            Cue::Chat => 58.,
            Cue::Card(_) | Cue::Catalog => 22.,
            _ => 0.,
        };
        let size = (1. + hover * gain - squash * 0.07 + pop) * (0.82 + 0.18 * progress);
        let y = offset * (1. - progress) - 2. * hover + 2. * squash;
        transform.set_if_neq(UiTransform {
            scale: Vec2::splat(size),
            rotation: Rot2::degrees(s.sign * tilt * hover),
            ..UiTransform::from_xy(px(0), px(y))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spring_overshoots_and_settles_even_with_a_long_background_step() {
        for dt in [1. / 196., 1. / 60., 0.25] {
            let mut s = Spring::default();
            let mut peak = 0f32;
            for _ in 0..240 {
                peak = peak.max(s.tick(1., dt, 740., 39.));
            }
            assert_eq!(s.value, 1.);
            if dt < 0.1 {
                assert!(peak > 1.01 && peak < 1.1);
            }
            for _ in 0..240 {
                s.tick(0., dt, 740., 39.);
            }
            assert_eq!(s.value, 0.);
        }
    }
    #[test]
    fn size_profile_and_reversed_exit_keep_wide_pills_stable() {
        assert_eq!(hover_profile(vec2(76., 77.)), (0.07, 2.2));
        assert_eq!(hover_profile(vec2(160., 50.)), (0.03, 0.45));
        assert_eq!(Cue::Choice(1).delay(true), 0.026);
        assert_eq!(Cue::Choice(8).delay(false), 0.026);
        assert_eq!(Cue::Card(5).delay(true), 5. * 0.026);
        assert_eq!(Cue::Card(7).delay(true), 7. * 0.026);
    }
}
