pub use super::Interaction;
use super::{model::Prop, *};
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    window::PrimaryWindow,
};
use std::{collections::VecDeque, f32::consts::FRAC_PI_2};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PigActivity {
    #[default]
    Free,
    Sitting {
        prop: usize,
        seat_pos: Vec3,
        started: f32,
    },
    Napping {
        prop: usize,
        bed_pos: Vec3,
        started: f32,
    },
    Showering {
        prop: usize,
        started: f32,
        origin: Vec3,
    },
    UsingDesk {
        prop: usize,
        started: f32,
    },
    PlayingWith {
        prop: usize,
        kind: Interaction,
        started: f32,
    },
}
impl PigActivity {
    fn prop(self) -> Option<usize> {
        match self {
            Self::Free => None,
            Self::Sitting { prop, .. }
            | Self::Napping { prop, .. }
            | Self::Showering { prop, .. }
            | Self::UsingDesk { prop, .. }
            | Self::PlayingWith { prop, .. } => Some(prop),
        }
    }
    fn elevated(self) -> Option<(Vec3, f32)> {
        match self {
            Self::Sitting {
                seat_pos, started, ..
            } => Some((seat_pos, started)),
            Self::Napping {
                bed_pos, started, ..
            } => Some((bed_pos, started)),
            _ => None,
        }
    }
    pub fn marker(self) -> Option<&'static str> {
        match self {
            Self::Napping { .. } => Some("💤"),
            Self::Showering { .. } => Some("🚿"),
            Self::UsingDesk { .. } => Some("🎵"),
            Self::PlayingWith { kind, .. } => match kind {
                Interaction::Refresh => Some("🍹"),
                Interaction::Water => Some("💧✨"),
                Interaction::FeedFish => Some("🐠"),
                _ => None,
            },
            _ => None,
        }
    }
    pub fn secondary(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Sitting { .. } => Some(("🛋", "站起来")),
            Self::Napping { .. } => Some(("☀", "起床")),
            Self::Showering { .. } => Some(("🫧", "结束洗澡")),
            Self::UsingDesk { .. } => Some(("💻", "结束冲浪")),
            _ => None,
        }
    }
}
const HOP_TIME: f32 = 0.48;
fn hop(from: Vec3, to: Vec3, elapsed: f32) -> Vec3 {
    let t = (elapsed / HOP_TIME).clamp(0., 1.);
    from.lerp(to, t * t * (3. - 2. * t)) + Vec3::Y * (1.26 * t * (1. - t))
}

pub struct Actor {
    id: String,
    pub name: String,
    skin: String,
    action: String,
    chat: Option<String>,
    pub speech: piggy_core::animalese::Typewriter,
    pub pos: Vec3,
    route: VecDeque<IVec2>,
    idle: f32,
    facing: f32,
    walking: bool,
    wandering: bool,
    target: Option<usize>,
    reaction: Option<(String, f32)>,
    // pos remains a walkable anchor. feet follows the visible hop and seat.
    pub feet: Vec3,
    pub activity: PigActivity,
    descending: Option<(Vec3, f32)>,
}
impl Actor {
    fn walk_to(&mut self, grid: &Grid, goal: Vec3) -> bool {
        let start = grid.nearest(tile(self.pos));
        let destination = grid.nearest(tile(goal));
        let Some((start, destination)) = start.zip(destination) else {
            return false;
        };
        let Some(route) = grid.path(start, destination) else {
            return false;
        };
        self.route = route;
        self.walking = !self.route.is_empty();
        self.wandering = false;
        self.target = None;
        self.stand();
        self.walking = !self.route.is_empty();
        true
    }

    pub fn reset(&mut self, grid: &Grid) {
        self.walking = false;
        self.wandering = false;
        self.route.clear();
        self.target = None;
        self.pos = point(grid.nearest(tile(self.pos)).unwrap());
        self.feet = self.pos;
        self.activity = PigActivity::Free;
        self.descending = None;
        self.reaction = None;
        self.idle = 6.;
    }
    pub fn stand(&mut self) {
        self.wandering = false;
        if self.activity.elevated().is_some() {
            self.descending = Some((self.feet, 0.));
        }
        self.activity = PigActivity::Free;
        self.reaction = None;
        self.idle = 7.;
    }
    pub fn stop_steering(&mut self) {
        self.walking = false;
    }
    pub fn say(&mut self, line: impl Into<String>) {
        self.reaction = Some((line.into(), 3.5));
        self.idle = 7.;
    }
    fn reveal(&mut self, now: Instant, speak: impl FnMut(piggy_core::animalese::Syllable)) {
        let line = self
            .chat
            .as_deref()
            .or_else(|| self.reaction.as_ref().map(|(s, _)| s.as_str()));
        self.speech.update(line, now, speak);
    }

    #[cfg(test)]
    pub fn bubble(&self) -> Option<&str> {
        self.chat
            .as_deref()
            .or_else(|| self.reaction.as_ref().map(|(line, _)| line.as_str()))
    }
}

impl Game {
    fn doorway_clear(&self, portal: super::portals::Portal) -> bool {
        let end = portal.threshold - portal.forward * 0.35;
        let from = portal.approach;
        let distance = (end - from).xz().length();
        let steps = (distance / (CELL * 0.2)).ceil().max(1.) as usize;
        (0..=steps).all(|step| {
            let p = from.lerp(end, step as f32 / steps as f32);
            [-0.16, 0.16].into_iter().all(|x| {
                [-0.16, 0.16]
                    .into_iter()
                    .all(|z| self.grid.open(tile(p + vec3(x, 0., z))))
            })
        })
    }

    fn begin_portal(&mut self, portal: super::portals::Portal, manual: bool) -> bool {
        if self.transit.is_some()
            || !self.ready
            || self.editor.active
            || portal.source != self.scene
            || self
                .portal_guard
                .is_some_and(|(blocked_scene, _)| portal.destination == blocked_scene)
            || !self.doorway_clear(portal)
        {
            return false;
        }
        let Some(host) = self.actors.first_mut() else {
            return false;
        };
        let start = host.pos;
        if manual {
            let mut travel = super::transit::Travel::enter(portal, start);
            // On foot we have already crossed the front door. Continue to the
            // selected flight/edge without animating back to the threshold.
            if self.scene == SceneId::Loft && start.z >= 5. {
                travel.phase = super::transit::Phase::Foyer;
            }
            self.transit = Some(travel);
        } else if host.walk_to(&self.grid, portal.approach) {
            self.transit = Some(super::transit::Travel::approach(portal));
        } else {
            return false;
        }
        self.ripple = None;
        true
    }

    fn refresh_portal_guard(&mut self, dt: f32) {
        let Some((blocked_scene, elapsed)) = self.portal_guard else {
            return;
        };
        let elapsed = elapsed + dt;
        let actor_pos = self.actors.first().map(|actor| actor.pos);
        let reverse = super::portals::portal_specs(self.scene)
            .into_iter()
            .find(|portal| portal.destination == blocked_scene);
        let has_left_entry = actor_pos
            .zip(reverse)
            .is_none_or(|(pos, portal)| (pos - portal.threshold).xz().length() > 1.6);
        self.portal_guard = if elapsed >= 1.5 && has_left_entry {
            None
        } else {
            Some((blocked_scene, elapsed))
        };
    }

    pub fn sync_actors(&mut self) {
        let s = &self.snapshot;
        let mut roster = std::mem::take(&mut self.actors);
        for i in 0..=s.visitors.len().min(3) {
            let (id, name, skin, action, chat) = if i == 0 {
                ("", &s.name, &s.skin, "idle", &s.bubble)
            } else {
                let v = &s.visitors[i - 1];
                (
                    v.player_id.as_str(),
                    &v.name,
                    &v.skin,
                    v.action.as_str(),
                    &v.bubble,
                )
            };
            let mut actor = if let Some(idx) = roster.iter().position(|a| a.id == id) {
                roster.remove(idx)
            } else {
                // Leave room for the whole pig at the first view of a preset.
                // The nearest free tile to the centre may be behind a chair.
                let spawn = if i == 0 && !self.layouts.contains_key(&self.scene) {
                    match self.scene {
                        SceneId::Loft => ivec2(9, 12),
                        SceneId::ParlorOne => ivec2(7, 8),
                        SceneId::ParlorTwo => ivec2(8, 5),
                        SceneId::ParlorThree => ivec2(9, 7),
                        SceneId::Upstairs => ivec2(8, 9),
                        SceneId::Basement => ivec2(10, 6),
                        SceneId::Porch => ivec2(4, 7),
                        _ => ivec2(8, 8),
                    }
                } else {
                    [ivec2(8, 8), ivec2(10, 4), ivec2(5, 4), ivec2(10, 12)][i]
                };
                let pos = point(self.grid.nearest(spawn).unwrap());
                Actor {
                    id: id.into(),
                    name: String::new(),
                    skin: String::new(),
                    action: String::new(),
                    chat: None,
                    speech: default(),
                    pos,
                    route: default(),
                    idle: 6. + i as f32 * 1.1,
                    walking: false,
                    wandering: false,
                    facing: if i == 1 { -1. } else { 1. },
                    target: None,
                    reaction: None,
                    feet: pos,
                    activity: default(),
                    descending: None,
                }
            };
            actor.name.clone_from(name);
            actor.skin.clone_from(skin);
            action.clone_into(&mut actor.action);
            actor.chat.clone_from(chat);
            self.actors.push(actor);
        }
    }
    fn reserved(&self, prop: usize, except: usize) -> bool {
        self.actors.iter().enumerate().any(|(i, a)| {
            i != except && (a.activity.prop() == Some(prop) || a.target == Some(prop))
        })
    }
    pub fn go(&mut self, cell: IVec2, pick: Option<usize>, now: f32) {
        if pick.is_some_and(|prop| {
            matches!(self.actors[0].activity, PigActivity::Showering { prop: active, .. } if active == prop)
        }) {
            self.stop_shower(0, now);
            return;
        }
        if matches!(self.actors[0].activity, PigActivity::Showering { .. }) {
            self.stop_shower(0, now);
        }
        let start = tile(self.actors[0].pos);
        let path = match pick {
            Some(i) if self.reserved(i, 0) => {
                self.hint("小伙伴正在这里玩哦～");
                return;
            }
            Some(i) if self.items()[i].surface == super::house::Surface::Floor => {
                self.grid.approach(start, self.items()[i])
            }
            Some(i) => {
                let target = super::house::walk_target(self.scene, self.items()[i], &self.grid);
                self.grid.path(start, target)
            }
            None => self.grid.path(start, cell),
        };
        let Some(mut path) = path else {
            self.hint("这里走不过去呀");
            return;
        };
        self.ripple = Some((point(*path.back().unwrap_or(&start)), 0.));
        let host = &mut self.actors[0];
        if host.pos.distance(point(start)) > 0.01 {
            path.push_front(start);
        }
        host.stand();
        host.route = path;
        host.target = pick;
    }
    pub fn edit(&mut self, command: Edit) {
        if !self.ready {
            return;
        }
        if self.editor.locked {
            self.hint(LOCK);
            return;
        }
        if matches!(command, Edit::Toggle) {
            if !self.editor.active {
                self.stop_shower_for_room_change();
            }
            self.editor.toggle();
            for actor in &mut self.actors {
                actor.reset(&self.grid);
            }
            self.revision += 1;
            return;
        }
        if !self.editor.active {
            return;
        }
        match command {
            Edit::New(kind) => {
                if matches!(self.editor.selection, Some((Some(_), _))) {
                    self.revision += 1;
                }
                self.editor.selection = Some((None, item(kind, 9, 8, 0)));
            }
            Edit::Select(i) => {
                self.editor.selection = Some((Some(i), self.items()[i]));
                self.revision += 1;
            }
            Edit::Cancel => {
                if matches!(self.editor.selection.take(), Some((Some(_), _))) {
                    self.revision += 1;
                }
            }
            Edit::Rotate => {
                if self
                    .editor
                    .selection
                    .is_some_and(|(_, t)| t.kind.mount() == super::catalog::Mount::Wall)
                {
                    self.hint("墙饰会自动贴墙，无需旋转");
                    return;
                }
                if let Some((_, t)) = &mut self.editor.selection {
                    t.rotation = (t.rotation + 1) % 4;
                }
            }
            Edit::Stash => {
                if let Some((Some(i), _)) = self.editor.selection {
                    let mut next = self.items().to_vec();
                    next.remove(i);
                    self.commit(next);
                } else {
                    self.edit(Edit::Cancel);
                }
            }
            Edit::Place => {
                if let Some((id, t)) = self.editor.selection {
                    if self.allowed(id, t) {
                        let mut next = self.items().to_vec();
                        if let Some(i) = id {
                            next[i] = t
                        } else {
                            next.push(t)
                        }
                        // New catalog items stay in hand for rapid Sims-style
                        // repeat placement; picked-up furniture is released.
                        self.commit_keeping(next, id.is_none());
                    } else {
                        self.hint("这里放不下，换个位置吧");
                    }
                }
            }
            Edit::Reset => self.commit(preset(self.scene, self.style).to_vec()),
            Edit::Toggle => unreachable!(),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Toggle,
    New(Kind),
    Select(usize),
    Place,
    Rotate,
    Stash,
    Reset,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlMode {
    #[default]
    Pig,
    Camera,
}

impl Game {
    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            ControlMode::Pig => ControlMode::Camera,
            ControlMode::Camera => ControlMode::Pig,
        };
        // Stop an idle stroll, but preserve a destination chosen by a click.
        if let Some(host) = self.actors.first_mut()
            && host.wandering
        {
            host.route.clear();
            host.wandering = false;
            host.idle = 7.;
        }
    }

    fn steer(&mut self, keys: &ButtonInput<KeyCode>, rig: &mut Rig, dt: f32, now: f32) {
        use KeyCode::*;
        if self.transit.is_some() {
            if let Some(host) = self.actors.first_mut() {
                host.walking = false;
            }
            return;
        }
        if keys.just_pressed(Tab) && !self.editor.active {
            self.toggle_mode();
        }
        let pressed = |a, b| (keys.pressed(a) || keys.pressed(b)) as u8 as f32;
        let input = vec2(
            pressed(KeyD, ArrowRight) - pressed(KeyA, ArrowLeft),
            pressed(KeyS, ArrowDown) - pressed(KeyW, ArrowUp),
        )
        .normalize_or_zero();
        if let Some(host) = self.actors.first_mut() {
            host.walking = false;
        }
        // A reverse crossing after a key release is intentional, even when
        // the landing is too short to leave the distance guard (notably Porch).
        if input == Vec2::ZERO {
            self.portal_guard = None;
            return;
        }
        if self.mode == ControlMode::Pig
            && !self.editor.active
            && matches!(self.actors[0].activity, PigActivity::Showering { .. })
        {
            self.stop_shower(0, now);
        }
        let rotation = Quat::from_rotation_y(rig.current.yaw);
        let mut direction = rotation * vec3(input.x, 0., input.y);
        match self.mode {
            ControlMode::Camera => rig.goal.focus += direction * dt * 2.78,
            ControlMode::Pig if !self.editor.active && self.ready => {
                self.ripple = None;
                let host = &mut self.actors[0];
                host.route.clear();
                host.target = None;
                host.stand();
                let before = host.pos;
                // The default isometric view skews straight input by 16°.
                // Align with the deck planks near the door so holding Down
                // doesn't drift into the basement. Respect rotated cameras.
                if self.scene == SceneId::Loft
                    && before.z >= 2.5
                    && before.x.abs() < 1.5
                    && rig.current.yaw.abs() <= 0.30
                {
                    direction = vec3(input.x, 0., input.y);
                    // A turn just past the sill follows the neck to the
                    // stair junction instead of walking into the doorpost.
                    if input.y == 0. && (5.0..5.72).contains(&before.z) {
                        direction.z = 1.;
                        direction = direction.normalize();
                    }
                    // Guide a straight approach through the opening from
                    // either shoulder, without taking lateral control away.
                    if input.x == 0. && before.x.abs() > 0.72 && (5. - before.z) * input.y > 0. {
                        direction.x = -before.x.signum();
                        direction = direction.normalize();
                    }
                }
                host.pos = self.grid.slide(before, direction * dt * 2.12);
                let movement = host.pos - before;
                host.walking = movement != Vec3::ZERO;
                let horizontal = movement.dot(rotation * Vec3::X);
                if horizontal.abs() > 0.0001 {
                    host.facing = -horizontal.signum();
                }
                if host.descending.is_none() {
                    host.feet = host.pos;
                }
                if movement != Vec3::ZERO
                    && let Some(portal) = manual_portal(self.scene, before, host.pos)
                    && !self.begin_portal(portal, true)
                {
                    // Never strand a held key beyond a locked crossing.
                    // After release the next step can cross it normally.
                    let host = &mut self.actors[0];
                    host.pos = before;
                    host.feet = before;
                    host.walking = false;
                }
            }
            ControlMode::Pig => {}
        }
    }
}

#[derive(Clone, Copy)]
struct View {
    yaw: f32,
    pitch: f32,
    scale: f32,
    focus: Vec3,
}
impl Default for View {
    fn default() -> Self {
        Self {
            yaw: 0.28,
            pitch: 0.64,
            scale: 1.07,
            focus: Vec3::Y * 1.2,
        }
    }
}

fn manual_portal(scene: SceneId, before: Vec3, after: Vec3) -> Option<super::portals::Portal> {
    let movement = after - before;
    if movement == Vec3::ZERO {
        return None;
    }
    // The shared front threshold is an ordinary walkable opening. Only
    // outward crossings on the deck select a destination. The right lane
    // accepts both a right turn and a forward step toward the lower flight.
    if scene == SceneId::Loft && after.z >= 4. {
        let destination =
            if after.z >= 5.7 && after.x.abs() >= 1.1 && (before.x.abs() < 1.1 || before.z < 5.7) {
                if after.x < 0. {
                    SceneId::Upstairs
                } else {
                    SceneId::Basement
                }
            } else if before.z < 6.25 && after.z >= 6.25 && movement.x.abs() < movement.z * 0.65 {
                if after.x > 0.85 {
                    SceneId::Basement
                } else if after.x < -0.85 {
                    SceneId::Upstairs
                } else {
                    SceneId::Porch
                }
            } else {
                return None;
            };
        return super::portals::portal_specs(scene)
            .into_iter()
            .find(|portal| portal.destination == destination);
    }
    super::portals::portal_specs(scene)
        .into_iter()
        .filter(|portal| portal.source == scene)
        .find(|portal| {
            let direction = portal.forward.xz().normalize_or_zero();
            let is_stair = super::transit::is_stair(*portal);
            let anchor = if is_stair {
                portal.approach
            } else {
                portal.threshold
            };
            let before_offset = (before - anchor).xz();
            let after_offset = (after - anchor).xz();
            let forward_step = movement.xz().dot(direction) > 0.0001;
            let reached_door = if is_stair {
                let before_depth = before_offset.dot(direction);
                let after_depth = after_offset.dot(direction);
                let side = after_offset - direction * after_depth;
                let crossed_approach = before_depth <= 0. && after_depth > 0.;
                crossed_approach && side.length() < 0.9
            } else {
                let before_depth = before_offset.dot(direction);
                let after_depth = after_offset.dot(direction);
                let tangent = vec2(direction.y, -direction.x);
                let before_side = before_offset.dot(tangent);
                let after_side = after_offset.dot(tangent);
                let half_width = if portal.kind == super::portals::PortalKind::Outdoor {
                    0.95
                } else {
                    0.9
                };
                let crossed_normal = movement.xz().dot(direction) > 0.0001
                    && before_depth <= -0.4
                    && after_depth > -0.4
                    && after_side.abs() <= half_width;
                let crossed_side = (before_side.abs() > half_width
                    && after_side.abs() <= half_width)
                    && (-0.85..=0.35).contains(&after_depth);
                crossed_normal || crossed_side
            };
            forward_step && reached_door
        })
}

fn fitted_view(scene: SceneId) -> View {
    let (mut left, mut right, mut back, mut front) = super::house::room_bounds(scene).world_edges();
    // Include the click targets and rails of the exterior stair flights in
    // the default view. The room bounds still control furniture and walking;
    // this only gives the camera room to show the physical stairs.
    for portal in super::portals::portal_specs(scene) {
        if !super::transit::is_stair(portal) {
            continue;
        }
        for point in [portal.landing, portal.stair_end] {
            left = left.min(point.x - 0.85);
            right = right.max(point.x + 0.85);
            back = back.min(point.z - 0.65);
            front = front.max(point.z + 0.65);
        }
    }
    let width = right - left;
    let depth = front - back;
    let yaw = 0.28_f32;
    let pitch = 0.64_f32;
    let view_width = yaw.cos() * width + yaw.sin() * depth;
    let view_height = pitch.cos() * (yaw.sin() * width + yaw.cos() * depth);
    View {
        yaw,
        pitch,
        scale: ((view_width / 12.).max(view_height / 9.6) * 1.035).clamp(0.90, 1.37),
        focus: vec3(
            (left + right) * 0.5,
            1.2,
            (back + front) * 0.5 + if scene == SceneId::Loft { 0.7 } else { 0. },
        ),
    }
}

// Keep the press origin and gesture until release, even when crossing a HUD strip.
struct CameraDrag {
    button: MouseButton,
    orbit: bool,
    cursor: Option<Vec2>,
    pending: Vec2,
    active: bool,
}

impl CameraDrag {
    fn delta(&mut self, cursor: Option<Vec2>, motion: Vec2) -> Vec2 {
        let delta = match (self.cursor, cursor) {
            (Some(from), Some(to)) => to - from,
            (None, None) => motion,
            _ => Vec2::ZERO,
        };
        self.cursor = cursor;
        if self.active {
            return delta;
        }
        self.pending += delta;
        self.active = self.pending.length_squared() >= 3. * 3.;
        if self.active {
            self.pending
        } else {
            Vec2::ZERO
        }
    }
}

fn wrapped_angle(angle: f32) -> f32 {
    angle.sin().atan2(angle.cos())
}

#[derive(Resource, Default)]
pub struct Rig {
    drag: Option<CameraDrag>,
    current: View,
    goal: View,
    pub over_ui: bool,
    scene: Option<SceneId>,
}
impl Rig {
    pub fn reset(&mut self) {
        self.goal = default();
        self.drag = None;
        self.scene = None;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn controls(
    window: Single<&Window, With<PrimaryWindow>>,
    mut hud: ResMut<hud::Hud>,
    mut rig: ResMut<Rig>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    portal_camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut game: ResMut<Game>,
) {
    use KeyCode::*;
    let dt = time.delta_secs();
    if rig.scene != Some(game.scene) {
        // Scale with each real floor footprint so a larger room keeps the
        // same screen presence instead of becoming a distant miniature.
        rig.drag = None;
        rig.goal = fitted_view(game.scene);
        rig.scene = Some(game.scene);
    }
    let portal_hint = if window.focused
        && game.transit.is_none()
        && !hud.chat.open
        && !hud.block_controls
        && !hud.menu
        && !game.editor.active
        && !rig.over_ui
    {
        window
            .cursor_position()
            .and_then(|cursor| {
                portal_camera
                    .0
                    .viewport_to_world(portal_camera.1, cursor)
                    .ok()
            })
            .and_then(|ray| super::house::portal_target(game.scene, ray))
            .map(portal_hint_text)
    } else {
        None
    };
    if hud.portal_hint != portal_hint {
        hud.portal_hint = portal_hint;
    }
    if window.focused && game.transit.is_none() && !hud.chat.open && !hud.block_controls {
        let press = |a| if keys.pressed(a) { 1. } else { 0. };
        let axis = |a, b| press(a) - press(b);
        if game.editor.active {
            if keys.just_pressed(BracketLeft) {
                hud.category = adjacent_category(hud.category, -1);
            } else if keys.just_pressed(BracketRight) {
                hud.category = adjacent_category(hud.category, 1);
            }
            if keys.just_pressed(KeyR) {
                game.edit(Edit::Rotate);
            }
            if keys.just_pressed(Delete) || keys.just_pressed(Backspace) {
                game.edit(Edit::Stash);
            }
            if keys.just_pressed(KeyC) || keys.just_pressed(Tab) {
                hud.toggle_catalog();
            }
            if keys.just_pressed(Escape) {
                let command = if game.editor.selection.is_some() {
                    Edit::Cancel
                } else {
                    Edit::Toggle
                };
                game.edit(command);
            }
        }
        let cancel_preview = game.editor.active
            && game.editor.selection.is_some()
            && mouse.just_pressed(MouseButton::Right);
        if cancel_preview {
            game.edit(Edit::Cancel);
        }
        game.steer(&keys, &mut rig, dt, time.elapsed_secs());
        let cursor = window.cursor_position();
        if rig.drag.as_ref().is_some_and(|d| !mouse.pressed(d.button)) {
            rig.drag = None;
        }
        if rig.drag.is_none()
            && !rig.over_ui
            && !cancel_preview
            && let Some(button) = [MouseButton::Middle, MouseButton::Right]
                .into_iter()
                .find(|b| mouse.just_pressed(*b) && mouse.pressed(*b))
        {
            rig.drag = Some(CameraDrag {
                button,
                orbit: button == MouseButton::Middle
                    || keys.pressed(AltLeft)
                    || keys.pressed(AltRight),
                cursor,
                pending: Vec2::ZERO,
                active: false,
            });
        }
        let scroll = if rig.over_ui { 0. } else { wheel.delta.y };
        let Rig {
            drag,
            goal,
            current,
            ..
        } = &mut *rig;
        if let Some(drag) = drag {
            let delta = drag.delta(cursor, motion.delta);
            if drag.orbit {
                goal.yaw -= delta.x * 0.006;
                goal.pitch += delta.y * 0.004;
            } else {
                // Invert the orthographic AutoMin projection on the floor plane.
                let units = (12. / window.width()).max(9.6 / window.height()) * current.scale;
                let ground = vec3(delta.x, 0., delta.y / current.pitch.sin());
                goal.focus -= Quat::from_rotation_y(current.yaw) * ground * units;
            }
        }
        goal.yaw = wrapped_angle(goal.yaw + axis(KeyE, KeyQ) * dt * 1.65);
        goal.pitch = goal.pitch.clamp(0.335, 1.12);
        let step = if wheel.unit == MouseScrollUnit::Line {
            0.079
        } else {
            0.0018
        };
        goal.scale = (goal.scale - scroll * step
            + dt * (axis(Minus, Equal) + axis(NumpadSubtract, NumpadAdd)))
        .clamp(0.56, 1.37);
        let (left, right, back, front) = super::house::room_bounds(game.scene).world_edges();
        goal.focus = goal.focus.clamp(
            vec3(left - 1.5, 1., back - 2.5),
            vec3(right + 1.5, 1.4, front + 2.5),
        );
    } else {
        rig.drag = None;
    }
    let mut goal = rig.goal;
    if game.editor.active {
        // Leave the front row of tiles above the docked catalog without
        // changing the player's saved camera target. Collapsing the drawer
        // gives the room a wider, unobstructed build view.
        if hud.build_collapsed {
            goal.scale *= 1.04;
            goal.focus.y -= 0.30;
        } else {
            goal.scale *= 1.12;
            goal.focus.y -= 0.78;
        }
    }
    let following = rig.drag.as_ref().is_some_and(|d| d.active);
    let cur = &mut rig.current;
    let a = 1. - (-dt * if following { 30. } else { 11. }).exp();
    cur.focus = cur.focus.lerp(goal.focus, a);
    cur.yaw = wrapped_angle(cur.yaw + wrapped_angle(goal.yaw - cur.yaw) * a);
    cur.pitch += (goal.pitch - cur.pitch) * a;
    cur.scale += (goal.scale - cur.scale) * a;
    let rot = Quat::from_rotation_y(cur.yaw) * Quat::from_rotation_x(-cur.pitch);
    camera.0.set_if_neq(
        Transform::from_translation(cur.focus + rot * Vec3::Z * 18.).with_rotation(rot),
    );
    if let Projection::Orthographic(proj) = camera.1.bypass_change_detection()
        && proj.scale != cur.scale
    {
        proj.scale = cur.scale;
        camera.1.set_changed();
    }
}

fn portal_hint_text(destination: SceneId) -> &'static str {
    match destination {
        SceneId::Loft => "🏡 回主厅",
        SceneId::ParlorOne => "🛁 去卫生间",
        SceneId::ParlorTwo => "🍳 去厨房",
        SceneId::ParlorThree => "📚 去书房",
        SceneId::Upstairs => "🛏 去卧室",
        SceneId::Basement => "🎱 去美式地下室",
        SceneId::Porch => "🚪 去门廊",
        SceneId::Garden => "🌳 去公园",
        SceneId::Riverside => "🎣 去钓鱼台",
    }
}

fn adjacent_category(current: Category, direction: i32) -> Category {
    let categories = Category::ALL;
    let index = categories
        .iter()
        .position(|category| *category == current)
        .unwrap_or_default() as i32;
    let next = (index + direction).rem_euclid(categories.len() as i32) as usize;
    categories[next]
}

#[derive(Component)]
pub struct Card(usize, Vec<Vec2>);
#[derive(Component)]
pub struct Shadow(usize);
#[derive(Component)]
pub struct Ripple;

#[allow(clippy::too_many_arguments)]
pub fn picking(
    window: Single<&Window, With<PrimaryWindow>>,
    cam: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    rig: Res<Rig>,
    session: Res<Session>,
    catalog: Res<super::catalog::FurnitureCatalog>,
    mut hud: ResMut<hud::Hud>,
    mut game: ResMut<Game>,
    mut raycast: MeshRayCast,
    mut grab_offset: Local<Vec3>,
    props: Query<&Prop>,
    cards: Query<&Card>,
    link: Option<ResMut<Connection>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if !window.focused
        || !game.ready
        || game.transit.is_some()
        || rig.over_ui
        || rig.drag.is_some()
        || session.captures.is_some()
    {
        return;
    }
    // A cancelled or consumed selection ends any pending card-drag gesture.
    if game.editor.selection.is_none() {
        hud.drag_place = false;
    }
    let click = mouse.just_pressed(MouseButton::Left);
    // Releasing after dragging a catalog card into the room drops the item
    // exactly where the ghost has been following the cursor.
    let release = mouse.just_released(MouseButton::Left) && hud.drag_place;
    if !click && !release && game.editor.selection.is_none() {
        return;
    }
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(ray) = cam.0.viewport_to_world(cam.1, cursor) else {
        return;
    };
    let scene = game.scene;
    if let Some((id, mut t)) = game.editor.selection {
        let mut ray = ray;
        if id.is_some() {
            ray.origin += *grab_offset;
        }
        if let Some(point) =
            super::house::tabletop_placement(scene, t.kind, ray, game.items(), &catalog)
        {
            if t.surface != point.surface {
                t.surface = point.surface;
                t.rotation = point.rotation;
            }
            let (w, d) = t.size();
            t.x = point.x - w / 2;
            t.z = point.z - d / 2;
            game.editor.selection = Some((id, t));
            if click || release {
                hud.drag_place = false;
                game.edit(Edit::Place);
            }
        } else if click || release {
            hud.drag_place = false;
            game.hint("把家具对准可安装的墙面或地面");
        }
        return;
    }
    let cell = ray
        .intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
        .filter(|distance| *distance >= 0.)
        .map(|distance| tile(ray.get_point(distance)));
    let filter = |e| {
        props.get(e).is_ok_and(|p| {
            game.items()
                .get(p.0)
                .is_some_and(|t| game.editor.active || !t.kind.is_rug())
        }) || (!game.editor.active
            && cards
                .get(e)
                .is_ok_and(|c| c.0 > 0 && c.0 < game.actors.len()))
    };
    let hits = raycast.cast_ray(ray, &MeshRayCastSettings::default().with_filter(&filter));
    let nearest_hit = hits.first().map(|(entity, _)| *entity);
    let hit_distance = hits.first().map(|(_, intersection)| intersection.distance);
    if click
        && !game.editor.active
        && let Some((distance, portal)) = super::portals::portal_hit(game.scene, ray)
        && hit_distance.is_none_or(|prop_distance| distance < prop_distance)
    {
        if game.begin_portal(portal, false) {
            return;
        }
        if game.transit.is_none() && !game.doorway_clear(portal) {
            game.hint("门口被挡住了，先挪开家具再试试");
        }
        return;
    }
    let hit = nearest_hit;
    if let Some(friend) = hit.and_then(|e| cards.get(e).ok()) {
        let name = game.actors[friend.0].name.clone();
        let (action, icon, line) =
            if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                ("pet", "❤", "摸了摸")
            } else if keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight) {
                ("cheer", "✨", "鼓励了")
            } else {
                ("wave", "👋", "招呼了")
            };
        if game.snapshot.room_commands
            && game.snapshot.room_connected
            && let Some(mut connection) = link
            && connection
                .0
                .send(&Message::SendRoomInteract {
                    target_player_id: game.actors[friend.0].id.clone(),
                    action: action.into(),
                })
                .is_err()
        {
            game.hint("互动发送失败，请稍后重试");
            return;
        }
        game.actors[friend.0].say(format!("{icon} {name}！"));
        let host = &mut game.actors[0];
        host.stand();
        host.route.clear();
        host.target = None;
        host.say(format!("{icon} {line}{name}！"));
        return;
    }
    let mut index = hit.and_then(|e| props.get(e).ok()).map(|p| p.0);
    if game.editor.active
        && let Some((i, distance)) = super::house::catalog_hit(scene, ray, game.items(), &catalog)
        && (index.is_none()
            || (hit_distance.is_some_and(|d| distance < d) && !props.iter().any(|p| p.0 == i)))
    {
        index = Some(i);
    }
    let index = index.or_else(|| {
        cell.and_then(|cell| {
            game.items().iter().rposition(|t| {
                t.surface == super::house::Surface::Floor && !t.kind.is_rug() && t.contains(cell)
            })
        })
    });
    if game.editor.active {
        if let Some(i) = index {
            *grab_offset = super::house::grab_offset(game.items()[i], ray, game.items(), &catalog);
            game.edit(Edit::Select(i));
        }
    } else if let Some(i) = index
        && game.items()[i].surface != super::house::Surface::Floor
    {
        if matches!(game.actors[0].activity, PigActivity::Showering { .. }) {
            game.stop_shower(0, time.elapsed_secs());
        }
        game.interact(0, i, time.elapsed_secs());
    } else if let Some(cell) = cell
        && (index.is_some() || game.grid.open(cell))
    {
        game.go(cell, index, time.elapsed_secs());
    }
}
pub fn speech(mut game: ResMut<Game>, mut link: Option<ResMut<Connection>>) {
    let now = Instant::now();
    let voice = game.snapshot.scene_voice;
    for actor in &mut game.actors {
        actor.reveal(now, |sound| {
            if voice && let Some(link) = link.as_mut() {
                let _ = link.0.send(&Message::Chirp {
                    profile: sound.profile,
                    pitch_hz: sound.pitch_hz.round() as u16,
                    duration_ms: sound.duration_ms as u8,
                    soft: sound.gain < 1.,
                });
            }
        });
    }
}

pub fn walk(time: Res<Time>, session: Res<Session>, mut game: ResMut<Game>, rig: Res<Rig>) {
    let dt = time.delta_secs();
    if let Some((_, ttl)) = &mut game.message {
        *ttl -= dt;
        if *ttl <= 0. {
            game.message = None;
        }
    }
    if let Some((_, age)) = &mut game.ripple {
        *age += dt;
        if *age > 0.82 {
            game.ripple = None;
        }
    }
    for actor in &mut game.actors {
        if let Some((_, ttl)) = &mut actor.reaction {
            *ttl -= dt;
            if *ttl <= 0. {
                actor.reaction = None;
            }
        }
    }
    if game.editor.active {
        return;
    }
    game.advance(
        dt,
        time.elapsed_secs(),
        rig.current.yaw,
        session.captures.is_none(),
    );
}
impl Game {
    // Reserve a destination as soon as a visitor starts walking. The next
    // visitor in the same tick sees the reservation, including the host's.
    fn wander(&mut self, actor: usize, tick: usize) {
        let start = tile(self.actors[actor].pos);
        if actor > 0 && !tick.is_multiple_of(3) {
            for offset in 0..self.items().len() {
                let i = (offset + tick) % self.items().len();
                let item = self.items()[i];
                if matches!(item.kind, Kind::Aquarium | Kind::Sofa | Kind::Bench)
                    && !self.reserved(i, actor)
                    && let Some(path) = self.grid.approach(start, item)
                {
                    self.actors[actor].route = path;
                    self.actors[actor].target = Some(i);
                    return;
                }
            }
        }
        for n in 0..12 {
            let k = tick + n;
            let goal = start + ivec2((k * 5 % 9) as i32 - 4, (k * 13 % 7) as i32 - 3);
            if let Some(path) = self.grid.path(start, goal)
                && (2..=7).contains(&path.len())
            {
                self.actors[actor].route = path;
                self.actors[actor].wandering = true;
                break;
            }
        }
        self.actors[actor].idle = 5. + (tick % 6) as f32;
    }

    fn advance(&mut self, dt: f32, now: f32, yaw: f32, autonomous: bool) {
        self.refresh_portal_guard(dt);
        if self.transit.is_some() {
            self.advance_transit(dt, yaw);
            return;
        }
        let mut auto_portal = None;
        for i in 0..self.actors.len() {
            let a = &mut self.actors[i];
            if let Some((from, elapsed)) = &mut a.descending {
                *elapsed += dt;
                a.feet = hop(*from, a.pos, *elapsed);
                if *elapsed >= HOP_TIME {
                    a.descending = None;
                }
                continue;
            }
            if let Some(&next) = a.route.front() {
                let before = a.pos;
                let to = point(next) - a.pos;
                let horizontal = to.dot(Quat::from_rotation_y(yaw) * Vec3::X);
                if horizontal.abs() > 0.006 {
                    a.facing = -horizontal.signum();
                }
                let step = dt * if i == 0 { 1.82 } else { 1.16 };
                if to.length() <= step {
                    a.pos = point(next);
                    a.route.pop_front();
                    if a.route.is_empty() {
                        a.wandering = false;
                    }
                } else {
                    a.pos += step * to.normalize();
                }
                a.feet = a.pos;
                if i == 0 && self.mode == ControlMode::Pig && !a.wandering {
                    let after = a.pos;
                    auto_portal = manual_portal(self.scene, before, after);
                }
            } else if let Some(id) = a.target.take() {
                self.interact(i, id, now);
            } else if let PigActivity::Showering { origin, .. } = a.activity {
                a.feet = origin;
            } else if let Some((dest, started)) = a.activity.elevated() {
                a.feet = hop(a.pos, dest, now - started);
                if i > 0 && now - started > 8. {
                    a.stand();
                }
            } else if let PigActivity::PlayingWith { started, .. } = a.activity {
                if now - started > 4. {
                    a.stand();
                }
            } else if a.activity == PigActivity::Free
                && autonomous
                && (i > 0 || self.mode == ControlMode::Pig)
                && a.action != "sleep"
            {
                a.idle -= dt;
                if a.idle <= 0. {
                    self.wander(i, (now * 10.) as usize + i * 31);
                }
            }
        }
        if let Some(portal) = auto_portal {
            // The route reached an entrance; hand the doorway and scene
            // transition to the shared portal flow.
            self.begin_portal(portal, true);
        }
    }

    fn advance_transit(&mut self, dt: f32, yaw: f32) {
        let Some(mut travel) = self.transit else {
            return;
        };
        let Some(actor) = self.actors.first_mut() else {
            self.transit = None;
            return;
        };
        actor.walking = false;
        actor.target = None;
        actor.wandering = false;
        actor.activity = PigActivity::Free;
        actor.descending = None;
        match travel.phase {
            super::transit::Phase::Approach => {
                if let Some(&next) = actor.route.front() {
                    let target = point(next);
                    let offset = target - actor.pos;
                    let step = dt * 1.82;
                    let horizontal = offset.dot(Quat::from_rotation_y(yaw) * Vec3::X);
                    if horizontal.abs() > 0.006 {
                        actor.facing = -horizontal.signum();
                    }
                    if offset.length() <= step {
                        actor.pos = target;
                        actor.route.pop_front();
                    } else {
                        actor.pos += offset.normalize_or_zero() * step;
                    }
                    actor.feet = actor.pos;
                    actor.walking = true;
                } else {
                    travel.phase = super::transit::Phase::Enter;
                    travel.elapsed = 0.;
                    travel.start = actor.pos;
                    if actor.pos.distance(travel.portal.approach) > 0.38 {
                        self.hint("门口被挡住了，先挪开家具再试试");
                        self.transit = None;
                        return;
                    }
                    actor.pos = travel.portal.approach;
                    actor.feet = actor.pos;
                }
            }
            super::transit::Phase::Enter => {
                travel.elapsed += dt;
                let t = (travel.elapsed / super::transit::delta(travel.phase)).clamp(0., 1.);
                let ease = t * t * (3. - 2. * t);
                let direction = (travel.portal.threshold - travel.start)
                    .xz()
                    .normalize_or_zero();
                let horizontal = direction.dot((Quat::from_rotation_y(yaw) * Vec3::X).xz());
                if horizontal.abs() > 0.006 {
                    actor.facing = -horizontal.signum();
                }
                let entry = super::transit::entry_point(travel.portal);
                actor.pos = travel.start.lerp(entry, ease);
                actor.feet = actor.pos + Vec3::Y * (0.12 * (std::f32::consts::PI * t).sin());
                actor.walking = true;
                if t >= 1. {
                    travel.phase = super::transit::Phase::Foyer;
                    travel.elapsed = 0.;
                    travel.start = entry;
                    actor.pos = entry;
                    actor.feet = actor.pos;
                }
            }
            super::transit::Phase::Foyer => {
                travel.elapsed += dt;
                let t = (travel.elapsed / super::transit::delta(travel.phase)).clamp(0., 1.);
                let ease = t * t * (3. - 2. * t);
                actor.pos = travel.start.lerp(travel.portal.landing, ease);
                actor.feet = actor.pos + Vec3::Y * (0.08 * (std::f32::consts::PI * t).sin());
                actor.walking = t < 1.;
                if t >= 1. {
                    actor.pos = travel.portal.landing;
                    actor.feet = actor.pos;
                    travel.elapsed = 0.;
                    if super::transit::is_stair(travel.portal) {
                        travel.phase = super::transit::Phase::Stairs;
                        travel.start = actor.pos;
                    } else {
                        travel.phase = super::transit::Phase::FadeOut;
                    }
                }
            }
            super::transit::Phase::Stairs => {
                travel.elapsed += dt;
                let t = (travel.elapsed / super::transit::delta(travel.phase)).clamp(0., 1.);
                let end = travel.portal.stair_end;
                actor.pos = super::transit::stair_position(travel.start, end, t);
                actor.feet = actor.pos + Vec3::Y * (0.10 * (std::f32::consts::PI * 6. * t).sin());
                actor.walking = t < 1.;
                if t >= 1. {
                    actor.pos = end;
                    actor.feet = end;
                    travel.phase = super::transit::Phase::FadeOut;
                    travel.elapsed = 0.;
                }
            }
            super::transit::Phase::FadeOut => {
                travel.elapsed += dt;
                if travel.elapsed >= super::transit::delta(travel.phase) {
                    let portal = travel.portal;
                    self.switch(portal.destination);
                    self.portal_guard = Some((portal.source, 0.));
                    let deck_arrival = portal.destination == SceneId::Loft && portal.exit.z > 5.;
                    let safe_exit = if deck_arrival {
                        portal.exit
                    } else {
                        self.grid
                            .nearest(tile(portal.exit))
                            .map(point)
                            .unwrap_or(portal.exit)
                    };
                    if let Some(actor) = self.actors.first_mut() {
                        actor.pos = safe_exit;
                        actor.feet = safe_exit;
                        actor.route.clear();
                        actor.target = None;
                        let (left, right, back, front) =
                            super::house::room_bounds(self.scene).world_edges();
                        let center = vec3((left + right) * 0.5, 0., (back + front) * 0.5);
                        let inward = (center - safe_exit).xz().normalize_or_zero();
                        if !deck_arrival {
                            actor.walk_to(
                                &self.grid,
                                safe_exit
                                    + vec3(inward.x, 0., inward.y) * super::transit::walk_out(),
                            );
                        }
                        actor.pos = safe_exit;
                        actor.feet = safe_exit;
                        actor.walking = true;
                    }
                    self.transit = Some(super::transit::Travel {
                        portal,
                        phase: super::transit::Phase::Exit,
                        elapsed: 0.,
                        start: safe_exit,
                    });
                    return;
                }
            }
            super::transit::Phase::Exit => {
                travel.elapsed += dt;
                let t = (travel.elapsed / super::transit::delta(travel.phase)).clamp(0., 1.);
                if let Some(&next) = actor.route.front() {
                    let target = point(next);
                    let offset = target - actor.pos;
                    let step = dt * 1.82;
                    if offset.length() <= step {
                        actor.pos = target;
                        actor.route.pop_front();
                    } else {
                        actor.pos += offset.normalize_or_zero() * step;
                    }
                }
                actor.pos.y = travel.portal.exit.y;
                actor.feet = actor.pos + Vec3::Y * (0.08 * (std::f32::consts::PI * t).sin());
                actor.walking = t < 1. && !actor.route.is_empty();
                if t >= 1. {
                    actor.feet = actor.pos;
                    actor.walking = false;
                    actor.route.clear();
                    actor.idle = 5.;
                    self.transit = None;
                    return;
                }
            }
        }
        self.transit = Some(travel);
    }
}
mod cards;
pub use cards::{blink, cast};
type Shadows = (With<Shadow>, Without<Card>);
type Rings = (With<Ripple>, Without<Shadow>, Without<Card>);
pub fn animate(
    game: Res<Game>,
    time: Res<Time>,
    rig: Res<Rig>,
    mut cards: Query<(&Card, &mut Transform)>,
    mut shadows: Query<(&Shadow, &mut Transform), Shadows>,
    mut rings: Query<&mut Transform, Rings>,
) {
    for (id, mut tr) in &mut cards {
        let a = &game.actors[id.0];
        let t = time.elapsed_secs() + id.0 as f32 * 0.4;
        let excited = a.reaction.as_ref().is_some_and(|(_, ttl)| *ttl > 2.32);
        let walk = a.walking
            || !a.route.is_empty()
            || matches!(a.action.as_str(), "play" | "walk" | "pet" | "wave");
        let nap = matches!(a.activity, PigActivity::Napping { .. }) || a.action == "sleep";
        let (tilt, bounce) = if nap {
            (0.38 + (t * 1.2).sin() * 0.028, 0.)
        } else if matches!(a.activity, PigActivity::Sitting { .. }) {
            ((t * 2.5).sin() * 0.068, 0.)
        } else if matches!(a.activity, PigActivity::UsingDesk { .. }) {
            ((t * 7.).sin() * 0.052, (t * 8.).sin().abs() * 0.075)
        } else if walk || excited {
            (
                (t * 8.).sin() * 0.105,
                (t * 8.).sin().abs() * if excited { 0.199 } else { 0.108 },
            )
        } else {
            ((t * 1.71).cos() * 0.019, 0.)
        };
        let breathe = 1. + (t * 2.62).sin() * 0.02;
        let w = if id.0 == 0 { 1.46 } else { 1.322 };
        let h = w * breathe * if nap { 0.74 } else { 1.04 };
        let width = w * a.facing / breathe;
        let lift = if matches!(a.activity, PigActivity::Napping { .. }) {
            id.nap_lift(width, h, tilt)
        } else {
            h * 0.399 + 0.041 + bounce
        };
        tr.translation = a.feet + Vec3::Y * lift;
        tr.rotation = Quat::from_rotation_y(rig.current.yaw) * Quat::from_rotation_z(tilt);
        tr.scale = vec3(width, h, 1.);
    }
    for (id, mut tr) in &mut shadows {
        tr.set_if_neq(Transform {
            translation: game.actors[id.0].feet + Vec3::Y * 0.051,
            rotation: Quat::from_rotation_y(rig.current.yaw) * Quat::from_rotation_x(-FRAC_PI_2),
            scale: vec3(1.46, 0.759, 1.),
        });
    }
    for mut tr in &mut rings {
        if let Some((p, t)) = game.ripple {
            tr.rotation = Quat::from_rotation_x(-FRAC_PI_2);
            tr.translation = p + Vec3::Y * 0.063;
            tr.scale = Vec3::splat(0.335 + t * 0.79);
        } else if tr.translation.y != -6. {
            tr.translation = Vec3::NEG_Y * 6.;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn category_shortcuts_wrap_across_all_tabs() {
        let categories = Category::ALL;
        assert_eq!(categories.len(), 18);
        assert_eq!(adjacent_category(categories[0], -1), categories[17]);
        assert_eq!(adjacent_category(categories[17], 1), categories[0]);
    }

    fn shower_room() -> Game {
        let (mut game, _) = room();
        game.layouts
            .insert(SceneId::Loft, vec![item(Kind::Shower, 7, 7, 0)]);
        game
    }

    #[test]
    fn clicking_same_shower_stops_it_without_restarting() {
        let mut game = shower_room();
        game.interact(0, 0, 1.);
        assert!(game.effects[&0].running);
        game.go(ivec2(0, 0), Some(0), 2.);
        assert!(!game.effects[&0].running);
        assert_eq!(game.actors[0].activity, PigActivity::Free);
    }

    #[test]
    fn steering_and_entering_decor_stop_the_shower() {
        let mut game = shower_room();
        let mut rig = Rig::default();
        game.interact(0, 0, 1.);
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyD);
        game.steer(&keys, &mut rig, 0.05, 2.);
        assert!(!game.effects[&0].running);
        assert_eq!(game.actors[0].activity, PigActivity::Free);

        game.interact(0, 0, 3.);
        game.edit(Edit::Toggle);
        assert!(!game.effects[&0].running);
        assert!(game.editor.active);
    }

    fn room() -> (Game, Rig) {
        let mut game = Game::default();
        game.sync(Snapshot::default());
        (game, Rig::default())
    }

    #[test]
    fn clicking_a_portal_routes_once_and_locks_retriggering() {
        let (mut game, _) = room();
        game.layouts.insert(SceneId::Loft, vec![]);
        game.grid = Grid::in_scene(SceneId::Loft, &[]);
        let portal = super::super::portals::portal_specs(SceneId::Loft)[0];

        assert!(game.begin_portal(portal, false));
        assert_eq!(
            game.transit.unwrap().phase,
            super::super::transit::Phase::Approach
        );
        assert!(!game.actors[0].route.is_empty());
        assert!(!game.begin_portal(portal, false));
        assert_eq!(game.scene, SceneId::Loft);
    }

    #[test]
    fn walking_straight_through_the_main_door_stops_on_the_deck() {
        for x in [-0.6, 0., 0.6] {
            for z in [4., 4.6, 5., 5.6, 6.] {
                assert!(
                    manual_portal(SceneId::Loft, vec3(x, 0., z - 0.1), vec3(x, 0., z + 0.1))
                        .is_none()
                );
            }
        }
        for (x, dest) in [
            (-1., SceneId::Upstairs),
            (1., SceneId::Basement),
            (0., SceneId::Porch),
        ] {
            let loft_turn_radians = 628.0 / 100.0;
            assert_eq!(
                manual_portal(
                    SceneId::Loft,
                    vec3(x, 0., 6.15),
                    vec3(x, 0., loft_turn_radians)
                )
                .unwrap()
                .destination,
                dest
            );
        }
    }

    #[test]
    fn walk_deck_routes_and_back_without_clicks_or_rebound() {
        use KeyCode::*;
        const DT: f32 = 1. / 60.;
        fn walk(game: &mut Game, rig: &mut Rig, keys: &[KeyCode], frames: usize) {
            let mut input = ButtonInput::default();
            for &k in keys {
                input.press(k);
            }
            for _ in 0..frames {
                game.steer(&input, rig, DT, 0.);
                game.advance(DT, 0., rig.current.yaw, false);
                if game.transit.is_some() {
                    break;
                }
            }
        }
        fn finish(game: &mut Game, rig: &mut Rig, dest: SceneId, key: KeyCode) {
            assert_eq!(game.transit.expect("no crossing").portal.destination, dest);
            let mut input = ButtonInput::default();
            input.press(key);
            for _ in 0..600 {
                game.steer(&input, rig, DT, 0.);
                game.advance(DT, 0., rig.current.yaw, false);
                if game.transit.is_none() {
                    break;
                }
            }
            assert_eq!(game.scene, dest);
            assert!(game.transit.is_none());
            let pos = game.actors[0].pos;
            assert!(game.grid.open(tile(pos)), "{dest:?} unsafe {pos:?}");
            walk(game, rig, &[key], 3);
            assert!(game.transit.is_none());
            walk(game, rig, &[], 1);
            assert!(game.portal_guard.is_none());
            assert!(
                game.message
                    .as_ref()
                    .is_none_or(|(s, _)| !s.contains("挡住"))
            );
        }
        for style in [Style::Warm, Style::Aero] {
            for yaw in [0., 0.28] {
                for (keys, dest) in [
                    (&[KeyA][..], SceneId::Upstairs),
                    (&[KeyD, KeyS][..], SceneId::Basement),
                    (&[KeyD][..], SceneId::Basement),
                    (&[KeyS][..], SceneId::Porch),
                ] {
                    let (mut game, mut rig) = room();
                    game.mode = ControlMode::Pig;
                    game.style = style;
                    game.switch(SceneId::Loft);
                    rig.current.yaw = yaw;
                    // Walk from the real preset spawn, not a test teleport.
                    let steps = if keys == [KeyA] || keys == [KeyD] {
                        70
                    } else {
                        87
                    };
                    walk(&mut game, &mut rig, &[KeyS], steps);
                    assert!(game.transit.is_none());
                    assert!(game.actors[0].pos.z > 5.1);
                    walk(&mut game, &mut rig, &[], 12);
                    walk(&mut game, &mut rig, keys, 80);
                    finish(&mut game, &mut rig, dest, keys[0]);
                    walk(&mut game, &mut rig, &[KeyW], 90);
                    finish(&mut game, &mut rig, SceneId::Loft, KeyW);
                    let landing = game.actors[0].pos;
                    assert!((5.5..6.25).contains(&landing.z));
                    match dest {
                        SceneId::Upstairs => assert!(landing.x < -0.5),
                        SceneId::Basement => assert!(landing.x > 0.5),
                        _ => assert!(landing.x.abs() < 0.5),
                    }
                    walk(&mut game, &mut rig, &[KeyW], 56);
                    assert!(game.transit.is_none());
                    assert!(
                        game.actors[0].pos.z < 4.5,
                        "{dest:?} {landing:?} stuck {:?}",
                        game.actors[0].pos
                    );
                }
            }
        }
    }

    #[test]
    fn outdoor_return_rearms_on_release_inside_the_short_landing() {
        let (mut game, mut rig) = room();
        game.switch(SceneId::Porch);
        let door = super::super::portals::portal_specs(SceneId::Porch)
            .into_iter()
            .find(|p| p.destination == SceneId::Loft)
            .unwrap();
        game.actors[0].pos = vec3(0., 0., -2.78);
        game.portal_guard = Some((SceneId::Loft, 0.));
        game.mode = ControlMode::Pig;
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowUp);
        game.steer(&keys, &mut rig, 0.06, 0.);
        assert!(game.transit.is_none());
        assert!(game.doorway_clear(door));
        game.steer(&ButtonInput::default(), &mut rig, 0.06, 0.);
        game.steer(&keys, &mut rig, 0.06, 0.);
        assert_eq!(game.transit.unwrap().portal.destination, SceneId::Loft);
    }

    #[test]
    fn the_front_door_ignores_textiles_but_checks_solid_furniture() {
        let (mut game, _) = room();
        let front = super::super::portals::portal_specs(SceneId::Loft)
            .into_iter()
            .find(|p| p.destination == SceneId::Porch)
            .unwrap();
        for kind in [
            Kind::Rug,
            Kind::CloudRug,
            Kind::CheckRug,
            Kind::Runner,
            Kind::Sofa,
        ] {
            game.grid = Grid::in_scene(SceneId::Loft, &[item(kind, 7, 14, 0)]);
            assert_eq!(game.doorway_clear(front), kind != Kind::Sofa, "{kind:?}");
        }
    }

    #[test]
    fn walking_back_through_either_return_stair_selects_the_loft() {
        for scene in [SceneId::Upstairs, SceneId::Basement] {
            let portal = super::super::portals::portal_specs(scene)[0];
            let before = portal.approach - portal.forward * 0.2;
            let after = portal.approach + portal.forward * 0.2;
            let selected = manual_portal(scene, before, after)
                .expect("walking along a return flight should select its portal");
            assert_eq!(selected.destination, SceneId::Loft);
        }
    }

    #[test]
    fn walking_along_a_wall_does_not_activate_a_portal() {
        assert!(manual_portal(SceneId::Loft, vec3(-0.95, 0., 4.8), vec3(-0.95, 0., 5.1)).is_none());
    }

    #[test]
    fn every_door_and_outdoor_path_end_activates_when_walked_into() {
        use super::super::portals::PortalKind;
        for scene in [
            SceneId::Loft,
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::ParlorThree,
            SceneId::Upstairs,
            SceneId::Basement,
            SceneId::Porch,
            SceneId::Garden,
            SceneId::Riverside,
        ] {
            for portal in super::super::portals::portal_specs(scene) {
                if !matches!(portal.kind, PortalKind::Door | PortalKind::Outdoor) {
                    continue;
                }
                let edge = if scene == SceneId::Loft && portal.destination == SceneId::Porch {
                    portal.landing
                } else {
                    portal.threshold
                };
                let before = edge - portal.forward * 0.55;
                let after = edge - portal.forward * 0.3;
                let activated = manual_portal(scene, before, after)
                    .unwrap_or_else(|| panic!("{scene:?} passage did not activate"));
                assert_eq!(activated.destination, portal.destination);
            }
        }
    }

    #[test]
    fn held_forward_input_cannot_bounce_back_through_an_outdoor_entry() {
        let (mut game, mut rig) = room();
        game.switch(SceneId::Garden);
        let return_portal = super::super::portals::portal_specs(SceneId::Garden)[0];
        let incoming_portal = super::super::portals::portal_specs(SceneId::Porch)
            .into_iter()
            .find(|portal| portal.destination == SceneId::Garden)
            .unwrap();
        game.actors[0].pos = incoming_portal.exit;
        game.actors[0].feet = incoming_portal.exit;
        // The actor arrived from the porch, so the reverse outdoor path to
        // Porch is the entry that must stay locked during the handoff.
        game.portal_guard = Some((incoming_portal.source, 0.));
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyS);
        game.steer(&keys, &mut rig, 0.1, 0.);
        assert_eq!(game.scene, SceneId::Garden);
        assert!(game.transit.is_none());

        // Click-to-enter uses the same guard as keyboard steering.
        assert!(!game.begin_portal(return_portal, false));

        // Waiting at the path end keeps the guard active after its grace
        // period. Leaving the entry area restores deliberate re-entry.
        game.actors[0].pos = return_portal.threshold - return_portal.forward * 0.1;
        game.refresh_portal_guard(2.0);
        assert!(!game.begin_portal(return_portal, false));
        game.actors[0].pos = return_portal.threshold - return_portal.forward * 2.0;
        game.refresh_portal_guard(0.1);
        assert!(game.portal_guard.is_none());
        assert!(game.begin_portal(return_portal, false));
    }

    #[test]
    fn clicked_stair_walks_out_of_the_shared_door_and_along_the_flight() {
        let (mut game, _) = room();
        game.layouts.insert(SceneId::Loft, vec![]);
        game.grid = Grid::in_scene(SceneId::Loft, &[]);
        let portal = super::super::portals::portal_specs(SceneId::Loft)
            .into_iter()
            .find(|portal| portal.destination == SceneId::Upstairs)
            .unwrap();
        assert!(game.begin_portal(portal, false));

        let mut saw_foyer = false;
        let mut saw_stairs = false;
        for _ in 0..500 {
            game.advance_transit(1. / 60., 0.28);
            if let Some(travel) = game.transit {
                if travel.phase == super::super::transit::Phase::Foyer {
                    saw_foyer = true;
                    assert!(game.actors[0].pos.z >= portal.threshold.z);
                } else if travel.phase == super::super::transit::Phase::Stairs {
                    saw_stairs = true;
                    if travel.elapsed > 0.04 {
                        assert!(
                            game.actors[0].pos.x < portal.landing.x,
                            "the actor should visibly move along the left stair axis"
                        );
                    }
                }
            }
            if game.scene == SceneId::Upstairs {
                break;
            }
        }
        assert!(saw_foyer);
        assert!(saw_stairs);
        assert_eq!(game.scene, SceneId::Upstairs);
    }

    #[test]
    fn every_named_room_can_be_walked_into_and_back_to_a_safe_loft_landing() {
        let destinations = [
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::ParlorThree,
            SceneId::Upstairs,
            SceneId::Basement,
        ];

        for style in [
            super::super::layout::Style::Aero,
            super::super::layout::Style::Warm,
        ] {
            for destination in destinations {
                let (mut game, mut rig) = room();
                rig.current.yaw = 0.;
                game.mode = ControlMode::Pig;
                game.style = style;
                game.switch(SceneId::Loft);
                let outgoing = super::super::portals::portal_specs(SceneId::Loft)
                    .into_iter()
                    .find(|portal| portal.destination == destination)
                    .unwrap_or_else(|| panic!("missing Loft route to {destination:?}"));
                assert!(
                    game.begin_portal(outgoing, false),
                    "could not walk into {destination:?}"
                );

                for _ in 0..600 {
                    game.advance_transit(1. / 60., 0.28);
                    if game.scene == destination && game.transit.is_none() {
                        break;
                    }
                }
                assert_eq!(game.scene, destination, "failed to enter {destination:?}");
                let actor = &game.actors[0];
                assert!(
                    game.grid.open(tile(actor.pos)),
                    "invalid {destination:?} arrival"
                );

                let returning = super::super::portals::portal_specs(destination)
                    .into_iter()
                    .find(|portal| portal.destination == SceneId::Loft)
                    .unwrap_or_else(|| panic!("missing return route from {destination:?}"));
                let dt = 1. / 60.;
                assert!(game.portal_guard.is_some());
                for _ in 0..120 {
                    game.steer(&ButtonInput::default(), &mut rig, dt, 0.);
                    game.advance(dt, 0., 0., false);
                    assert!(game.transit.is_none(), "bounce entering {destination:?}");
                }
                let mut keys = ButtonInput::default();
                keys.press(match destination {
                    SceneId::ParlorTwo => KeyCode::KeyA,
                    SceneId::ParlorThree => KeyCode::KeyD,
                    _ => KeyCode::KeyW,
                });
                let start = game.actors[0].pos;
                for _ in 0..100 {
                    game.steer(&keys, &mut rig, dt, 0.);
                    if game.transit.is_some() {
                        break;
                    }
                    game.advance(dt, 0., 0., false);
                }
                assert!(
                    game.transit.is_some(),
                    "stuck in {style:?} {destination:?} from {start:?} to {:?}, approach {:?}, threshold {:?}, guard {:?}, clear {}",
                    game.actors[0].pos,
                    returning.approach,
                    returning.threshold,
                    game.portal_guard,
                    game.doorway_clear(returning)
                );
                for _ in 0..600 {
                    game.advance_transit(1. / 60., 0.28);
                    if game.scene == SceneId::Loft && game.transit.is_none() {
                        break;
                    }
                }
                assert_eq!(
                    game.scene,
                    SceneId::Loft,
                    "failed to return from {destination:?}"
                );
                let landing = game.actors[0].pos;
                assert!(
                    game.grid.open(tile(landing)),
                    "unsafe landing from {destination:?}"
                );
                assert!(
                    landing.distance(returning.exit) < 1.6,
                    "wrong Loft exit from {destination:?}"
                );
                assert!(
                    game.portal_guard.is_some(),
                    "return landing did not prevent bounce-back"
                );
                for _ in 0..120 {
                    game.advance(dt, 0., 0., false);
                    assert!(game.transit.is_none(), "bounce from {destination:?}");
                }
            }
        }
    }

    #[test]
    fn visitors_can_follow_door_travel_but_build_mode_cannot() {
        let (mut game, _) = room();
        game.sync(Snapshot {
            visitors: vec![
                serde_json::from_str(
                    r#"{"player_id":"guest","name":"访客","skin":"mint","action":"idle"}"#,
                )
                .unwrap(),
            ],
            ..default()
        });
        game.layouts.insert(SceneId::Loft, vec![]);
        game.grid = Grid::in_scene(SceneId::Loft, &[]);
        let portal = super::super::portals::portal_specs(SceneId::Loft)[0];

        assert!(game.editor.locked);
        assert!(game.begin_portal(portal, false));
        game.transit = None;
        game.editor.active = true;
        assert!(!game.begin_portal(portal, false));
    }

    #[test]
    fn both_theme_presets_leave_each_portal_walkway_clear() {
        let scenes = [
            SceneId::Loft,
            SceneId::ParlorOne,
            SceneId::ParlorTwo,
            SceneId::ParlorThree,
            SceneId::Upstairs,
            SceneId::Basement,
            SceneId::Porch,
            SceneId::Garden,
            SceneId::Riverside,
        ];
        let mut game = Game::default();
        for style in [Style::Aero, Style::Warm] {
            game.style = style;
            for scene in scenes {
                game.scene = scene;
                game.grid = Grid::in_scene(scene, super::super::layout::preset(scene, style));
                for portal in super::super::portals::portal_specs(scene) {
                    assert!(
                        game.doorway_clear(portal),
                        "{style:?} {scene:?} -> {:?}",
                        portal.destination
                    );
                }
            }
        }
    }

    #[test]
    fn new_furniture_reuses_relevant_existing_interactions() {
        use Interaction::*;
        for (kind, expected) in [
            (Kind::Armchair, Sit),
            (Kind::Pouf, Sit),
            (Kind::Cabinet, ToggleDevice),
            (Kind::Easel, Read),
            (Kind::FloorMirror, Admire),
            (Kind::Shower, Shower),
            (Kind::Bathtub, Refresh),
            (Kind::Fridge, ToggleDevice),
            (Kind::Range, ToggleDevice),
            (Kind::Sink, Refresh),
            (Kind::Cupboard, Refresh),
            (Kind::CoffeeCart, ToggleDevice),
            (Kind::Piano, PlayMusic),
            (Kind::Tv, ToggleDevice),
            (Kind::RecordPlayer, ToggleDevice),
            (Kind::Arcade, PlayToy),
            (Kind::PlantStand, Water),
            (Kind::Cactus, Water),
            (Kind::MoonLamp, ToggleLight),
            (Kind::Curtains, ToggleCurtains),
            (Kind::CeilingFan, ToggleFan),
            (Kind::Guitar, PlayMusic),
            (Kind::Washer, ToggleDevice),
            (Kind::Toaster, UseAppliance),
        ] {
            assert_eq!(kind.interaction(), expected, "{kind:?}");
        }
        for rug in [Kind::Rug, Kind::Runner, Kind::CheckRug, Kind::CloudRug] {
            assert!(rug.is_rug());
            assert_eq!(rug.interaction(), Relax);
        }
    }

    #[test]
    fn mounted_lights_toggle_off_state() {
        for kind in [Kind::MoonLamp, Kind::CeilingLamp] {
            let (mut game, _) = room();
            game.layouts
                .insert(SceneId::Loft, vec![item(kind, 7, 7, 0)]);
            game.interact(0, 0, 1.);
            assert!(game.effects[&0].off, "{kind:?} turns off");
            game.interact(0, 0, 2.);
            assert!(!game.effects[&0].off, "{kind:?} turns back on");
        }
    }

    #[test]
    fn wall_art_keeps_its_mount_orientation_when_rotated() {
        let (mut game, _) = room();
        game.edit(Edit::Toggle);
        let mut painting = item(Kind::Painting, 3, 2, 0);
        painting.surface = super::house::Surface::WallBack;
        game.editor.selection = Some((None, painting));
        game.edit(Edit::Rotate);
        let (_, placed) = game.editor.selection.unwrap();
        assert_eq!(placed.rotation, 0);
        assert_eq!(
            game.message.as_ref().map(|(message, _)| message.as_str()),
            Some("墙饰会自动贴墙，无需旋转")
        );
    }

    #[test]
    fn pig_keys_move_only_the_host_and_override_a_click() {
        for key in [
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowLeft,
            KeyCode::ArrowDown,
            KeyCode::ArrowRight,
        ] {
            let (mut game, mut rig) = room();
            let mut keys = ButtonInput::default();
            keys.press(key);
            let start = game.actors[0].pos;
            let focus = rig.goal.focus;
            game.go(ivec2(8, 10), None, 0.);
            assert!(!game.actors[0].route.is_empty());
            game.steer(&keys, &mut rig, 0.05, 1.);
            let pig = &game.actors[0];
            assert!(pig.walking && pig.route.is_empty() && pig.pos != start);
            assert_eq!(pig.feet, pig.pos);
            assert_eq!(rig.goal.focus, focus);
        }
    }

    #[test]
    fn both_actors_reveal_chat_without_restarting_on_snapshot_refresh() {
        let (mut game, _) = room();
        game.snapshot.bubble = Some("一起玩吗？".into());
        visit(&mut game.snapshot);
        game.sync_actors();
        let now = Instant::now();
        for actor in &mut game.actors {
            actor.reveal(now, |_| {});
            assert_eq!(actor.speech.visible().unwrap().chars().count(), 1);
        }
        game.sync_actors();
        for actor in &mut game.actors {
            actor.reveal(now + std::time::Duration::from_secs(3), |_| {});
            assert_eq!(actor.speech.visible(), actor.bubble());
        }
    }

    #[test]
    fn tab_routes_keys_to_camera_and_clicks_still_walk() {
        for key in [KeyCode::KeyA, KeyCode::ArrowRight] {
            let (mut game, mut rig) = room();
            let start = game.actors[0].pos;
            let focus = rig.goal.focus;
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::Tab);
            keys.press(key);
            game.steer(&keys, &mut rig, 0.05, 1.);
            assert_eq!(game.mode, ControlMode::Camera);
            assert_ne!(rig.goal.focus, focus);
            assert_eq!(game.actors[0].pos, start);
            game.go(ivec2(8, 10), None, 0.);
            keys.clear();
            game.steer(&keys, &mut rig, 0.05, 1.);
            game.advance(0.05, 1., rig.current.yaw, true);
            assert_ne!(game.actors[0].pos, start);
            assert_eq!(game.mode, ControlMode::Camera);
        }
    }

    #[test]
    fn steering_leaves_seats_and_beds_without_snapping() {
        for kind in [Kind::Sofa, Kind::Bed] {
            let (mut game, mut rig) = room();
            let fixture = item(kind, 10, 1, 0);
            game.layouts.insert(SceneId::Loft, vec![fixture]);
            game.grid = Grid::in_scene(SceneId::Loft, &[fixture]);
            let prop = game.items().iter().position(|t| t.kind == kind).unwrap();
            game.interact(0, prop, 0.);
            game.advance(1., 1., 0., false);
            let seated = game.actors[0].feet;
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::KeyD);
            game.steer(&keys, &mut rig, 0.05, 1.);
            assert_eq!(game.actors[0].feet, seated);
            assert_eq!(game.actors[0].activity, PigActivity::Free);
            assert!(game.actors[0].bubble().is_none());
            game.advance(HOP_TIME, 2., 0., false);
            assert_eq!(game.actors[0].feet, game.actors[0].pos);
        }
    }

    #[test]
    fn direct_walk_slides_past_furniture_and_stops_at_walls() {
        let grid = Grid::new(&[item(Kind::Bed, 6, 4, 0)]);
        let start = point(ivec2(5, 5));
        let next = grid.slide(start, vec3(3., 0., 0.55));
        assert_eq!(tile(next), ivec2(5, 6));
        assert_eq!(
            tile(grid.slide(next, Vec3::NEG_X * 8.)).x,
            super::super::house::room_bounds(SceneId::Loft).min_x
        );
    }

    pub(crate) fn input_app(focused: bool) -> App {
        let mut app = App::new();
        let (game, rig) = room();
        app.insert_resource(game)
            .insert_resource(rig)
            .init_resource::<Time>()
            .init_resource::<UiScale>()
            .init_resource::<hud::Hud>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_message::<bevy::window::WindowEvent>()
            .add_systems(
                Update,
                (chat::input, hud::buttons, hud::route_wheel, controls).chain(),
            );
        app.world_mut().spawn((
            PrimaryWindow,
            Window {
                focused,
                ..default()
            },
        ));
        app.world_mut().spawn(Camera3d::default());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(20));
        app
    }

    #[test]
    fn right_drag_pans_in_camera_space_after_slop_and_reset_restores_view() {
        let mut app = input_app(true);
        app.update();
        let base = fitted_view(app.world().resource::<Game>().scene);
        let origin = app.world().resource::<Game>().actors[0].pos;
        app.world_mut().resource_mut::<Rig>().current.yaw = FRAC_PI_2;
        app.world_mut().resource_mut::<Rig>().goal.yaw = FRAC_PI_2;
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = vec2(1., 0.);
        app.update();
        assert_eq!(app.world().resource::<Rig>().goal.focus, base.focus);
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = vec2(260., 0.);
        app.update();
        let rig = app.world().resource::<Rig>();
        assert!(rig.goal.focus.z > base.focus.z + 2.);
        assert!((rig.goal.focus.x - base.focus.x).abs() < 0.001);
        assert_eq!(rig.goal.yaw, FRAC_PI_2);
        assert_eq!(app.world().resource::<Game>().actors[0].pos, origin);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Right);
        app.world_mut().resource_mut::<Rig>().reset();
        app.update();
        let goal = app.world().resource::<Rig>().goal;
        assert_eq!(goal.focus, base.focus);
        assert_eq!(goal.yaw, base.yaw);
        assert_eq!(goal.scale, base.scale);
    }

    #[test]
    fn middle_and_alt_right_orbit_a_full_turn_and_take_the_short_arc() {
        for button in [MouseButton::Middle, MouseButton::Right] {
            let mut app = input_app(true);
            app.update();
            if button == MouseButton::Right {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::AltLeft);
            }
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(button);
            app.world_mut()
                .resource_mut::<AccumulatedMouseMotion>()
                .delta = vec2(-30., 0.);
            let base = app.world().resource::<Rig>().goal;
            let mut last = base.yaw;
            let mut total = 0.;
            for _ in 0..44 {
                app.update();
                let rig = app.world().resource::<Rig>();
                let step = wrapped_angle(rig.current.yaw - last);
                assert!(step > 0. && step < 0.2, "unexpected step {step}");
                total += step;
                last = rig.current.yaw;
                assert_eq!(rig.goal.focus, base.focus);
            }
            assert!(total > std::f32::consts::TAU);
        }
    }

    fn simulate_controls(app: &mut App) {
        let world = app.world_mut();
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        for k in [KeyCode::KeyW, KeyCode::KeyE, KeyCode::KeyR, KeyCode::Tab] {
            keys.press(k);
        }
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            mouse.press(b);
        }
        world.resource_mut::<AccumulatedMouseMotion>().delta = vec2(32., 16.);
        world.resource_mut::<AccumulatedMouseScroll>().delta.y = 1.;
    }

    #[test]
    fn unfocused_clears_pressed_drag_preview_and_ime_without_losing_draft() {
        let mut app = input_app(false);
        simulate_controls(&mut app);
        let world = app.world_mut();
        let mut hud = world.resource_mut::<hud::Hud>();
        hud.pressed = Some(hud::Action::Mode);
        hud.hovered = hud.pressed;
        hud.chat.set_open(true);
        hud.chat.draft = "保留".into();
        hud.chat.preedit = "bu".into();
        world.resource_mut::<Rig>().over_ui = true;
        let mut game = world.resource_mut::<Game>();
        game.edit(Edit::Toggle);
        game.edit(Edit::Select(1));
        let rev = game.revision;
        app.update();
        let world = app.world();
        let hud = world.resource::<hud::Hud>();
        assert!(hud.pressed.is_none() && hud.hovered.is_none() && !hud.chat.open);
        assert!(hud.chat.preedit.is_empty());
        assert_eq!(hud.chat.draft, "保留");
        assert!(!world.resource::<Rig>().over_ui);
        assert!(
            !world
                .resource::<ButtonInput<MouseButton>>()
                .pressed(MouseButton::Right)
        );
        let game = world.resource::<Game>();
        assert!(game.editor.active && game.editor.selection.is_none());
        assert_eq!(game.revision, rev + 1);
    }

    #[test]
    fn background_and_typing_suppress_motion_and_tab_but_focused_controls_work() {
        for (focused, typing) in [(false, false), (true, true), (true, false)] {
            let mut app = input_app(focused);
            let baseline = fitted_view(app.world().resource::<Game>().scene);
            app.world_mut()
                .resource_mut::<hud::Hud>()
                .chat
                .set_open(typing);
            simulate_controls(&mut app);
            let origin = app.world().resource::<Game>().actors[0].pos;
            app.update();
            let rig = app.world().resource::<Rig>();
            let game = app.world().resource::<Game>();
            let active = focused && !typing;
            assert_eq!(game.mode == ControlMode::Camera, active);
            assert_eq!(rig.goal.scale != baseline.scale, active);
            assert_eq!(rig.goal.yaw != baseline.yaw, active);
            assert_eq!(rig.goal.focus != baseline.focus, active);
            assert_eq!(game.actors[0].pos, origin);
        }
    }

    #[test]
    fn repeat_placement_keeps_the_new_furniture_preview_in_hand() {
        let (mut game, _) = room();
        game.layouts.insert(SceneId::Loft, Vec::new());
        game.grid = Grid::in_scene(SceneId::Loft, &[]);
        game.edit(Edit::Toggle);
        let kind = Kind::Pouf;
        game.edit(Edit::New(kind));
        let Some((None, _)) = game.editor.selection else {
            panic!("new catalog selection must hold a placement preview");
        };
        let mut first = None;
        'find: for x in 0..14 {
            for z in 0..14 {
                let candidate = item(kind, x, z, 0);
                if game.allowed(None, candidate) {
                    first = Some(candidate);
                    break 'find;
                }
            }
        }
        let first = first.expect("room must have a free tile for the preview");
        game.editor.selection = Some((None, first));
        game.edit(Edit::Place);
        assert_eq!(game.items().len(), 1);
        assert!(
            matches!(game.editor.selection, Some((None, t)) if t.kind == kind),
            "placing a new catalog item must keep the same preview in hand"
        );

        let second = game.items().to_vec();
        let mut next = None;
        'next: for x in 0..14 {
            for z in 0..14 {
                let candidate = item(kind, x, z, 0);
                if game.allowed(None, candidate) {
                    next = Some(candidate);
                    break 'next;
                }
            }
        }
        let next = next.expect("room must have a second free tile");
        assert_ne!(first, next);
        assert_eq!(second.len(), 1);
        game.editor.selection = Some((None, next));
        game.edit(Edit::Place);
        assert_eq!(game.items().len(), 2);
        assert!(matches!(game.editor.selection, Some((None, _))));
    }

    fn picking_app(kind: impl FnOnce(&catalog::FurnitureCatalog) -> Kind) -> (App, Item) {
        use bevy::camera::{CameraProjection, RenderTargetInfo};
        let mut app = input_app(true);
        app.init_resource::<Session>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<catalog::FurnitureCatalog>()
            .add_systems(Update, picking.after(controls));
        let world = app.world_mut();
        world.run_system_cached(load_furniture_catalog).unwrap();
        let catalog = world.resource::<catalog::FurnitureCatalog>();
        let bookcase = item(kind(catalog), 4, 5, 0);
        let mut game = world.resource_mut::<Game>();
        game.layouts.insert(SceneId::Loft, vec![bookcase]);
        game.actors[0].pos = point(ivec2(1, 1));
        game.edit(Edit::Toggle);

        let size = world
            .query::<&Window>()
            .single(world)
            .unwrap()
            .physical_size();
        let mut projection = OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 12.,
                min_height: 9.6,
            },
            ..OrthographicProjection::default_3d()
        };
        projection.update(size.x as f32, size.y as f32);
        let (mut camera, mut pose) = world
            .query::<(&mut Camera, &mut GlobalTransform)>()
            .single_mut(world)
            .unwrap();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: size,
            ..default()
        });
        camera.computed.clip_from_view = projection.get_clip_from_view();
        *pose = Transform::from_xyz(8., 10., 14.)
            .looking_at(Vec3::Y, Vec3::Y)
            .into();
        (app, bookcase)
    }

    fn pointer_frame(app: &mut App, at: Vec3, click: bool, rotate: bool) {
        let world = app.world_mut();
        let (camera, pose) = world
            .query::<(&Camera, &GlobalTransform)>()
            .single(world)
            .unwrap();
        let cursor = camera.world_to_viewport(pose, at).unwrap();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .set_cursor_position(Some(cursor));
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.reset_all();
        if click {
            mouse.press(MouseButton::Left);
        }
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        if rotate {
            keys.press(KeyCode::KeyR);
        }
        app.update();
    }

    #[test]
    fn rotated_bookcase_can_be_picked_again_before_glb_meshes_attach() {
        for turns in 1..=4 {
            let (mut app, original) = picking_app(|catalog| {
                let entry = catalog
                    .items()
                    .iter()
                    .find(|e| e.id.as_str() == "pastel_living_bookcase_wide")
                    .unwrap();
                catalog.kind(entry).unwrap()
            });
            let mut placed = original;
            for cycle in 0..3 {
                // The first click is on the footprint. Subsequent clicks hit
                // the upper shelf, whose floor projection misses the item.
                let at = if cycle == 0 {
                    point(ivec2(6, 5))
                } else {
                    placed.center() + Quat::from_rotation_y(placed.angle()) * vec3(0.66, 1.42, 0.)
                };
                pointer_frame(&mut app, at, true, false);
                assert_eq!(
                    app.world().resource::<Game>().editor.selection,
                    Some((Some(0), placed)),
                    "turns={turns}, cycle={cycle}"
                );
                for _ in 0..turns {
                    pointer_frame(&mut app, at, false, true);
                    pointer_frame(&mut app, at, false, false);
                }
                let shift = if cycle % 2 == 0 { 1 } else { -1 };
                pointer_frame(&mut app, at + Vec3::X * CELL * shift as f32, true, false);
                let (w, d) = placed.size();
                placed.rotation = (placed.rotation + turns) % 4;
                placed.x += shift + w / 2 - placed.size().0 / 2;
                placed.z += d / 2 - placed.size().1 / 2;
                let game = app.world().resource::<Game>();
                assert!(game.editor.selection.is_none());
                assert_eq!(game.items(), &[placed]);
            }
        }
    }

    #[test]
    fn rotated_lamps_keep_their_mount_and_can_be_reselected() {
        for (id, height) in [
            ("cozy_home_lamp_table", 0.52),
            ("autumn_lantern_lantern_hanging", -0.72),
        ] {
            let (mut app, mut lamp) = picking_app(|catalog| {
                let entry = catalog
                    .items()
                    .iter()
                    .find(|e| e.id.as_str() == id)
                    .unwrap();
                catalog.kind(entry).unwrap()
            });
            let mut game = app.world_mut().resource_mut::<Game>();
            if lamp.surface == Surface::Floor {
                let desk = item(Kind::Desk, 3, 5, 0);
                game.layouts.get_mut(&SceneId::Loft).unwrap().push(desk);
            }
            let game = app.world().resource::<Game>();
            let catalog = app.world().resource::<catalog::FurnitureCatalog>();
            let pose = house::furniture_pose(game.scene, lamp, game.items(), catalog);
            let at = pose.translation + Vec3::Y * height;
            pointer_frame(&mut app, at, true, false);
            assert_eq!(
                app.world().resource::<Game>().editor.selection,
                Some((Some(0), lamp))
            );
            pointer_frame(&mut app, at, false, true);
            pointer_frame(&mut app, at, true, false);
            lamp.rotation = 1;
            let game = app.world().resource::<Game>();
            assert!(game.editor.selection.is_none());
            assert_eq!(game.items()[0], lamp);
            pointer_frame(&mut app, at, true, false);
            assert_eq!(
                app.world().resource::<Game>().editor.selection,
                Some((Some(0), lamp))
            );
        }
    }

    #[test]
    fn rotating_and_reselecting_rebuilt_shelf_mesh_keeps_its_anchor() {
        use bevy::camera::{primitives::MeshAabb, visibility::ViewVisibility};
        let (mut app, mut shelf) = picking_app(|_| Kind::Shelf);
        // Run the real scenery rebuild and transform propagation headlessly.
        // Supply the visibility and mesh bounds normally set by the renderer.
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            AssetPlugin::default(),
            TransformPlugin,
        ))
        .init_resource::<model::Library>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<Image>>()
        .add_systems(Update, model::rebuild.after(picking))
        .add_systems(
            PostUpdate,
            |mut commands: Commands,
             meshes: Res<Assets<Mesh>>,
             parts: Query<(Entity, &Mesh3d), Added<Prop>>| {
                for (e, mesh) in &parts {
                    commands.entity(e).insert((
                        meshes.get(&mesh.0).unwrap().get_aabb().unwrap(),
                        InheritedVisibility::VISIBLE,
                        ViewVisibility::VISIBLE,
                    ));
                }
            },
        );
        app.update();
        let center = shelf.center();
        for turn in 0..=4 {
            // The top shelf projects well outside the floor footprint.
            let top = center + Vec3::Y * 2.35;
            pointer_frame(&mut app, top, true, false);
            assert_eq!(
                app.world().resource::<Game>().editor.selection,
                Some((Some(0), shelf))
            );
            if turn == 4 {
                break;
            }
            pointer_frame(&mut app, top, false, true);
            pointer_frame(&mut app, top, true, false);
            let game = app.world().resource::<Game>();
            assert!(game.editor.selection.is_none());
            shelf = game.items()[0];
            assert_eq!(shelf.rotation, (turn + 1) % 4);
            assert_eq!(shelf.center(), center);
        }
    }

    #[test]
    fn moving_existing_furniture_releases_selection_after_placement() {
        let (mut game, _) = room();
        let kind = Kind::Pouf;
        game.layouts.insert(SceneId::Loft, Vec::new());
        game.grid = Grid::in_scene(SceneId::Loft, &[]);
        game.edit(Edit::Toggle);
        game.editor.selection = Some((None, item(kind, 4, 4, 0)));
        game.edit(Edit::Place);
        assert_eq!(game.items().len(), 1);
        game.edit(Edit::Cancel);
        game.edit(Edit::Select(0));
        let mut moved = game.items()[0];
        moved.x += 4;
        game.editor.selection = Some((Some(0), moved));
        game.edit(Edit::Place);
        assert_eq!(game.items().len(), 1);
        assert!(game.editor.selection.is_none());
    }

    #[test]
    fn right_click_and_escape_drop_a_placement_preview_first() {
        let mut app = input_app(true);
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.world_mut()
            .resource_mut::<Game>()
            .edit(Edit::New(Kind::Pouf));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.update();
        let game = app.world().resource::<Game>();
        assert!(game.editor.active && game.editor.selection.is_none());
        assert!(app.world().resource::<Rig>().drag.is_none());

        let mut app = input_app(true);
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.world_mut()
            .resource_mut::<Game>()
            .edit(Edit::New(Kind::Pouf));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        let game = app.world().resource::<Game>();
        assert!(game.editor.active && game.editor.selection.is_none());

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::Escape);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<Game>().editor.active);
    }

    #[test]
    fn c_collapses_the_catalog_only_while_building() {
        let mut app = input_app(true);
        app.world_mut().resource_mut::<Game>().edit(Edit::Toggle);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyC);
        app.update();
        let hud = app.world().resource::<hud::Hud>();
        assert!(hud.build_collapsed);
        assert!(app.world().resource::<Game>().editor.active);

        let mut app = input_app(true);
        let before = app.world().resource::<Game>().mode;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyC);
        app.update();
        assert!(!app.world().resource::<hud::Hud>().build_collapsed);
        assert_eq!(app.world().resource::<Game>().mode, before);
    }

    #[test]
    fn default_room_views_keep_exterior_stairs_above_the_bottom_hud_band() {
        let up = vec3(
            0.28_f32.sin() * 0.64_f32.sin(),
            0.64_f32.cos(),
            -0.28_f32.cos() * 0.64_f32.sin(),
        );
        for scene in [SceneId::Loft, SceneId::Upstairs, SceneId::Basement] {
            let view = fitted_view(scene);
            let bottom_safe = -4.8 * view.scale + 1.0;
            for portal in super::super::portals::portal_specs(scene) {
                if !super::transit::is_stair(portal) {
                    continue;
                }
                for point in [portal.landing, portal.stair_end] {
                    let screen_y = (point - view.focus).dot(up);
                    assert!(
                        screen_y >= bottom_safe,
                        "{scene:?} stair point {point:?} falls behind the bottom HUD"
                    );
                }
            }
        }
    }
}
