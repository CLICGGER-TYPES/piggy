use super::{
    model::{Decal, Library, Prop},
    surface::Pattern,
    *,
};
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    light::NotShadowCaster,
    window::PrimaryWindow,
};
use std::{collections::VecDeque, f32::consts::FRAC_PI_2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Sit,
    Nap,
    Surf,
    Refresh,
    FeedFish,
    Admire,
    CycleLight,
    ToggleBubbles,
    ToggleLight,
    Water,
    Read,
    Relax,
}
impl Kind {
    pub fn interaction(self) -> Interaction {
        use self::Interaction::*;
        use Kind::*;
        match self {
            Sofa | Bench | Chair | Armchair | Pouf => Sit,
            Bed => Nap,
            Desk => Surf,
            Tea | Bistro | Umbrella | Fridge | Range | Sink | Cupboard | CoffeeCart => Refresh,
            Aquarium => FeedFish,
            AeroGlobe => CycleLight,
            Fountain | BubbleMachine => ToggleBubbles,
            Lamp | MoonLamp | Lantern | Lights => ToggleLight,
            Flowers | Monstera | Citrus | Succulent | PlantStand | Cactus => Water,
            Shelf | Cabinet | Easel => Read,
            FloorMirror => Admire,
            Piano | Tv | RecordPlayer | Arcade | Pier => Relax,
            Rug | Runner | CheckRug | CloudRug => Relax,
        }
    }
}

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
                let spawn = [ivec2(8, 8), ivec2(10, 4), ivec2(5, 4), ivec2(10, 12)][i];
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
    fn interact(&mut self, actor: usize, prop: usize, started: f32) {
        use self::Interaction::*;
        let item = self.items()[prop];
        let mut action = item.kind.interaction();
        if actor != 0 && action == FeedFish {
            action = Admire;
        }
        let a = &mut self.actors[actor];
        let local = |y, z| item.center() + Quat::from_rotation_y(item.angle()) * vec3(0., y, z);
        a.activity = match action {
            Sit => PigActivity::Sitting {
                prop,
                seat_pos: if item.kind == Kind::Sofa {
                    local(0.585, 0.18)
                } else {
                    local(0.625, 0.06)
                },
                started,
            },
            Nap => PigActivity::Napping {
                prop,
                bed_pos: local(0.86, 0.08),
                started,
            },
            Surf => PigActivity::UsingDesk { prop, started },
            kind => PigActivity::PlayingWith {
                prop,
                kind,
                started,
            },
        };
        let state = self.effects.entry(prop).or_default();
        let line = match action {
            Sit if item.kind == Kind::Sofa => "🛋️ 窝在沙发里太惬意啦～",
            Sit => "🌿 坐下来吹吹风～",
            Nap => "💤 盖好被子小憩一会儿…",
            Surf => "💻 在复古电脑上冲浪听歌中～",
            Read if item.kind == Kind::Easel => "🎨 画一幅喜欢的风景～",
            Read => "📚 翻一本绘本看看",
            Refresh => match item.kind {
                Kind::Fridge => "🥛 冰箱里还有好多好吃的～",
                Kind::Range => "🍳 厨房里飘来香香的味道！",
                Kind::Sink => "🫧 洗洗手，清清爽爽～",
                Kind::Cupboard => "🍽️ 餐具收拾得整整齐齐。",
                Kind::CoffeeCart => "☕ 来一杯香浓咖啡～",
                _ => "🍹 冰爽汽水配阳光，满分！",
            },
            Admire if item.kind == Kind::FloorMirror => "✨ 照照镜子，整理一下仪容。",
            Admire => "🐠 小鱼在跟我打招呼呢～",
            FeedFish => {
                state.fed = Some(started);
                state.triggered = Some(started);
                "🐠 小鱼抢食游得好快！"
            }
            CycleLight => {
                state.color = (state.color + 1) % effects::GLOBE_COLORS.len();
                self.revision += 1;
                [
                    "🌐 切换成极光氛围灯啦！",
                    "🌐 切换成晴空蓝啦！",
                    "🌐 切换成翡翠绿啦！",
                    "🌐 切换成暖阳金啦！",
                ][state.color]
            }
            ToggleLight => {
                state.off = !state.off;
                self.revision += 1;
                if state.off {
                    "💡 关灯啦！"
                } else {
                    "💡 灯亮啦！"
                }
            }
            ToggleBubbles => {
                state.off = !state.off;
                state.triggered = (!state.off).then_some(started);
                if state.off {
                    "🫧 让泡泡休息一会儿～"
                } else {
                    "🫧 满屋子都是彩虹水泡！"
                }
            }
            Water => {
                state.triggered = Some(started);
                "🌱 浇完水花朵开得更艳啦！"
            }
            Relax => match item.kind {
                Kind::Piano => "🎹 弹一段轻快的旋律～",
                Kind::Tv => "📺 找部喜欢的电影一起看～",
                Kind::RecordPlayer => "🎵 听着唱片慢慢放松～",
                Kind::Arcade => "🕹️ 来一局游戏放松一下～",
                kind if kind.is_rug() => "🧶 踩在软软的地毯上～",
                _ => "🌊 吹吹河风真惬意",
            },
        };
        a.say(line);
    }
    pub fn go(&mut self, cell: IVec2, pick: Option<usize>) {
        let start = tile(self.actors[0].pos);
        let path = match pick {
            Some(i) if self.reserved(i, 0) => {
                self.hint("小伙伴正在这里玩哦～");
                return;
            }
            Some(i) => self.grid.approach(start, self.items()[i]),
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
                        self.commit(next);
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

    fn steer(&mut self, keys: &ButtonInput<KeyCode>, rig: &mut Rig, dt: f32) {
        use KeyCode::*;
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
        if input == Vec2::ZERO {
            return;
        }
        let rotation = Quat::from_rotation_y(rig.current.yaw);
        let direction = rotation * vec3(input.x, 0., input.y);
        match self.mode {
            ControlMode::Camera => rig.goal.focus += direction * dt * 2.78,
            ControlMode::Pig if !self.editor.active && self.ready => {
                self.ripple = None;
                let host = &mut self.actors[0];
                host.route.clear();
                host.target = None;
                host.stand();
                let before = host.pos;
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
            yaw: 0.52,
            pitch: 0.558,
            scale: 1.07,
            focus: Vec3::Y * 1.2,
        }
    }
}
#[derive(Resource, Default)]
pub struct Rig {
    current: View,
    goal: View,
    pub over_ui: bool,
}
impl Rig {
    pub fn reset(&mut self) {
        self.goal = default();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn controls(
    window: Single<&Window, With<PrimaryWindow>>,
    hud: Res<hud::Hud>,
    mut rig: ResMut<Rig>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut game: ResMut<Game>,
) {
    use KeyCode::*;
    let dt = time.delta_secs();
    if window.focused && !hud.chat.open && !hud.block_controls {
        let press = |a| if keys.pressed(a) { 1. } else { 0. };
        let axis = |a, b| press(a) - press(b);
        if game.editor.active {
            if keys.just_pressed(KeyR) {
                game.edit(Edit::Rotate);
            }
            if keys.just_pressed(Delete) || keys.just_pressed(Backspace) {
                game.edit(Edit::Stash);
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
        game.steer(&keys, &mut rig, dt);
        let delta = if rig.over_ui {
            Vec2::ZERO
        } else {
            motion.delta
        };
        let scroll = if rig.over_ui { 0. } else { wheel.delta.y };
        let goal = &mut rig.goal;
        if mouse.pressed(MouseButton::Right) {
            goal.yaw -= delta.x * 0.005;
            goal.pitch += delta.y * 0.004;
        }
        goal.yaw = (goal.yaw + axis(KeyE, KeyQ) * dt).clamp(0.09, 1.38);
        goal.pitch = goal.pitch.clamp(0.335, 0.786);
        let step = if wheel.unit == MouseScrollUnit::Line {
            0.079
        } else {
            0.0018
        };
        goal.scale = (goal.scale - scroll * step
            + dt * (axis(Minus, Equal) + axis(NumpadSubtract, NumpadAdd)))
        .clamp(0.56, 1.37);
        if mouse.pressed(MouseButton::Middle) {
            let pan = -delta * 0.011 * goal.scale;
            goal.focus += Quat::from_rotation_y(goal.yaw) * vec3(pan.x, 0., pan.y);
        }
        goal.focus = goal.focus.clamp(vec3(-2.4, 1., -2.), vec3(2.4, 1.4, 2.));
    }
    let mut goal = rig.goal;
    if game.editor.active {
        // Leave the front row of tiles above the catalog without changing
        // the player's saved camera target.
        goal.scale *= 1.13;
        goal.focus.y -= 0.85;
    }
    let cur = &mut rig.current;
    let a = 1. - (-dt * 11.).exp();
    cur.focus = cur.focus.lerp(goal.focus, a);
    cur.yaw += (goal.yaw - cur.yaw) * a;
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

#[derive(Component)]
pub struct Card(usize);
#[derive(Component)]
pub struct Shadow(usize);
#[derive(Component)]
pub struct Ripple;

#[allow(clippy::too_many_arguments)]
pub fn picking(
    window: Single<&Window, With<PrimaryWindow>>,
    cam: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    rig: Res<Rig>,
    session: Res<Session>,
    mut game: ResMut<Game>,
    mut raycast: MeshRayCast,
    props: Query<&Prop>,
    cards: Query<&Card>,
    link: Option<ResMut<Connection>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if !window.focused || !game.ready || rig.over_ui || session.captures.is_some() {
        return;
    }
    let click = mouse.just_pressed(MouseButton::Left);
    if !click && game.editor.selection.is_none() {
        return;
    }
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(ray) = cam.0.viewport_to_world(cam.1, cursor) else {
        return;
    };
    let Some(distance) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) else {
        return;
    };
    let cell = tile(ray.get_point(distance));
    if let Some((_, t)) = &mut game.editor.selection {
        let (w, d) = t.size();
        t.x = cell.x - w / 2;
        t.z = cell.y - d / 2;
        if click {
            game.edit(Edit::Place);
        }
        return;
    }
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
    let hit = raycast
        .cast_ray(ray, &MeshRayCastSettings::default().with_filter(&filter))
        .first()
        .map(|(e, _)| *e);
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
    let index = hit
        .and_then(|e| props.get(e).ok())
        .map(|p| p.0)
        .or_else(|| {
            game.items()
                .iter()
                .rposition(|t| !t.kind.is_rug() && t.contains(cell))
        });
    if game.editor.active {
        if let Some(i) = index {
            game.edit(Edit::Select(i));
        }
    } else if index.is_some() || game.grid.open(cell) {
        game.go(cell, index);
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
            } else if let Some(id) = a.target.take() {
                self.interact(i, id, now);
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
    }
}
type OldCards = Or<(With<Card>, With<Shadow>, With<Ripple>)>;
#[allow(clippy::too_many_arguments)]
pub fn cast(
    mut c: Commands,
    game: Res<Game>,
    mut skins: Local<Option<(Style, Vec<String>)>>,
    old: Query<Entity, OldCards>,
    mut lib: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if skins.as_ref().is_some_and(|(style, keys)| {
        *style == game.style && keys.iter().eq(game.actors.iter().map(|a| &a.skin))
    }) {
        return;
    }
    for e in &old {
        c.entity(e).despawn();
    }
    *skins = Some((
        game.style,
        game.actors.iter().map(|a| a.skin.clone()).collect(),
    ));
    let quad = meshes.add(Rectangle::new(1., 1.));
    let shade = lib.material(
        Decal(0x481d2b, Pattern::Shadow, 162),
        &mut mats,
        &mut images,
    );
    for (i, key) in skins.as_ref().unwrap().1.iter().enumerate() {
        c.spawn((
            Card(i),
            Mesh3d(quad.clone()),
            MeshMaterial3d(mats.add(super::skins::card(
                key,
                &mut images,
                game.style == Style::Aero,
            ))),
            Transform::default(),
        ));
        c.spawn((
            Shadow(i),
            NotShadowCaster,
            Mesh3d(quad.clone()),
            MeshMaterial3d(shade.clone()),
            Transform::default(),
        ));
    }
    let glow = lib.material(Decal(0xfff7b3, Pattern::Ring, 235), &mut mats, &mut images);
    c.spawn((
        Ripple,
        NotShadowCaster,
        Mesh3d(quad),
        MeshMaterial3d(glow),
        Transform::default(),
    ));
}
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
        tr.translation = a.feet + Vec3::Y * (h * 0.399 + 0.041 + bounce);
        tr.rotation = Quat::from_rotation_y(rig.current.yaw) * Quat::from_rotation_z(tilt);
        tr.scale = vec3(w * a.facing / breathe, h, 1.);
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
mod tests {
    use super::*;

    fn room() -> (Game, Rig) {
        let mut game = Game::default();
        game.sync(Snapshot::default());
        (game, Rig::default())
    }

    #[test]
    fn new_furniture_reuses_relevant_existing_interactions() {
        use Interaction::*;
        for (kind, expected) in [
            (Kind::Armchair, Sit),
            (Kind::Pouf, Sit),
            (Kind::Easel, Read),
            (Kind::FloorMirror, Admire),
            (Kind::Fridge, Refresh),
            (Kind::Range, Refresh),
            (Kind::Sink, Refresh),
            (Kind::Cupboard, Refresh),
            (Kind::CoffeeCart, Refresh),
            (Kind::Piano, Relax),
            (Kind::Tv, Relax),
            (Kind::RecordPlayer, Relax),
            (Kind::Arcade, Relax),
            (Kind::PlantStand, Water),
            (Kind::Cactus, Water),
            (Kind::MoonLamp, ToggleLight),
        ] {
            assert_eq!(kind.interaction(), expected, "{kind:?}");
        }
        for rug in [Kind::Rug, Kind::Runner, Kind::CheckRug, Kind::CloudRug] {
            assert!(rug.is_rug());
            assert_eq!(rug.interaction(), Relax);
        }
    }

    #[test]
    fn moon_lamp_toggles_off_state() {
        let (mut game, _) = room();
        game.layouts
            .insert(SceneId::Loft, vec![item(Kind::MoonLamp, 7, 7, 0)]);
        game.interact(0, 0, 1.);
        assert!(game.effects[&0].off);
        game.interact(0, 0, 2.);
        assert!(!game.effects[&0].off);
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
            game.go(ivec2(8, 10), None);
            assert!(!game.actors[0].route.is_empty());
            game.steer(&keys, &mut rig, 0.05);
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
            game.steer(&keys, &mut rig, 0.05);
            assert_eq!(game.mode, ControlMode::Camera);
            assert_ne!(rig.goal.focus, focus);
            assert_eq!(game.actors[0].pos, start);
            game.go(ivec2(8, 10), None);
            keys.clear();
            game.steer(&keys, &mut rig, 0.05);
            game.advance(0.05, 1., rig.current.yaw, true);
            assert_ne!(game.actors[0].pos, start);
            assert_eq!(game.mode, ControlMode::Camera);
        }
    }

    #[test]
    fn steering_leaves_seats_and_beds_without_snapping() {
        for kind in [Kind::Sofa, Kind::Bed] {
            let (mut game, mut rig) = room();
            let prop = game.items().iter().position(|t| t.kind == kind).unwrap();
            game.interact(0, prop, 0.);
            game.advance(1., 1., 0., false);
            let seated = game.actors[0].feet;
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::KeyD);
            game.steer(&keys, &mut rig, 0.05);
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
        assert_eq!(tile(grid.slide(next, Vec3::NEG_X * 8.)).x, 0);
    }

    fn input_app(focused: bool) -> App {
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
            .add_systems(Update, (chat::input, hud::buttons, controls).chain());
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
            assert_eq!(rig.goal.scale != View::default().scale, active);
            assert_eq!(rig.goal.yaw != View::default().yaw, active);
            assert_eq!(rig.goal.focus != View::default().focus, active);
            assert_eq!(game.actors[0].pos, origin);
        }
    }
}
