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

pub struct Actor {
    id: String,
    pub name: String,
    skin: String,
    action: String,
    chat: Option<String>,
    pub pos: Vec3,
    route: VecDeque<IVec2>,
    idle: f32,
    facing: f32,
    target: Option<usize>,
    reaction: Option<(String, f32)>,
    nap: bool,
}
impl Actor {
    pub fn reset(&mut self, grid: &Grid) {
        self.route.clear();
        self.target = None;
        self.pos = point(grid.nearest(tile(self.pos)).unwrap());
        self.idle = 6.;
    }
    fn say(&mut self, line: impl Into<String>) {
        self.reaction = Some((line.into(), 3.5));
        self.nap = false;
        self.idle = 7.;
    }
    pub fn bubble(&self) -> Option<&str> {
        self.reaction
            .as_ref()
            .map(|(line, _)| line.as_str())
            .or(self.chat.as_deref())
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
                let spawn = [ivec2(8, 8), ivec2(3, 11), ivec2(12, 6), ivec2(12, 12)][i];
                let pos = point(self.grid.nearest(spawn).unwrap());
                Actor {
                    id: id.into(),
                    name: String::new(),
                    skin: String::new(),
                    action: String::new(),
                    chat: None,
                    pos,
                    route: default(),
                    idle: 6. + i as f32 * 1.1,
                    facing: if i == 1 { -1. } else { 1. },
                    target: None,
                    reaction: None,
                    nap: false,
                }
            };
            actor.name = name.clone();
            actor.skin = skin.clone();
            actor.action = action.into();
            actor.chat = chat.clone();
            self.actors.push(actor);
        }
    }
    fn interact(&mut self, i: usize) {
        use Kind::*;
        let kind = self.items()[i].kind;
        let line = match kind {
            Sofa | Bench | Chair => "沙发软乎乎的，好舒服～",
            Bed => "💤 小憩一会儿…",
            Desk | Shelf => "📚 翻一本绘本看看",
            Tea | Bistro | Umbrella => "☕ 喝口热茶配小饼干！",
            Lamp | Lights | Lantern => {
                if !self.off.insert(i) {
                    self.off.remove(&i);
                }
                self.revision += 1;
                "💡 灯光切好啦！"
            }
            Flowers | Monstera | Citrus | Succulent => "🌱 给小花浇点水～",
            Fountain | Pier => "🌊 吹吹河风真惬意",
            Rug => "踩起来软绵绵的～",
        };
        self.actors[0].say(line);
        self.actors[0].nap = kind == Bed;
    }
    fn go(&mut self, cell: IVec2, pick: Option<usize>) {
        let start = tile(self.actors[0].pos);
        let path = match pick {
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
        host.route = path;
        host.target = pick;
        host.idle = 7.;
        host.reaction = None;
        host.nap = false;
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
                self.editor.selection = Some((None, item(kind, 9, 8, 0)));
                self.revision += 1;
            }
            Edit::Select(i) => {
                self.editor.selection = Some((Some(i), self.items()[i]));
                self.revision += 1;
            }
            Edit::Cancel => {
                self.editor.selection = None;
                self.revision += 1;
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
            Edit::Reset => self.commit(self.scene.definition().furniture.to_vec()),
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
            scale: 1.,
            focus: Vec3::Y * 1.19,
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
    let goal = &mut rig.goal;
    let delta = motion.delta;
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
    goal.scale = (goal.scale - wheel.delta.y * step
        + dt * (axis(Minus, Equal) + axis(NumpadSubtract, NumpadAdd)))
    .clamp(0.56, 1.37);
    let mut pan = vec2(
        axis(KeyD, KeyA) + axis(ArrowRight, ArrowLeft),
        axis(KeyS, KeyW) + axis(ArrowDown, ArrowUp),
    ) * dt
        * 2.78;
    if mouse.pressed(MouseButton::Middle) {
        pan -= delta * 0.011 * goal.scale;
    }
    goal.focus += Quat::from_rotation_y(goal.yaw) * vec3(pan.x, 0., pan.y);
    goal.focus = goal.focus.clamp(vec3(-2.4, 1., -2.), vec3(2.4, 1.4, 2.));
    let goal = *goal;
    let cur = &mut rig.current;
    let a = 1. - (-dt * 11.).exp();
    cur.focus = cur.focus.lerp(goal.focus, a);
    cur.yaw += (goal.yaw - cur.yaw) * a;
    cur.pitch += (goal.pitch - cur.pitch) * a;
    cur.scale += (goal.scale - cur.scale) * a;
    let rot = Quat::from_rotation_y(cur.yaw) * Quat::from_rotation_x(-cur.pitch);
    *camera.0 = Transform::from_translation(cur.focus + rot * Vec3::Z * 18.).with_rotation(rot);
    if let Projection::Orthographic(proj) = &mut *camera.1 {
        proj.scale = cur.scale;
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
) {
    if !game.ready || rig.over_ui || session.captures.is_some() {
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
    let click = mouse.just_pressed(MouseButton::Left);
    if let Some((_, t)) = &mut game.editor.selection {
        let (w, d) = t.size();
        t.x = cell.x - w / 2;
        t.z = cell.y - d / 2;
        if click {
            game.edit(Edit::Place);
        }
        return;
    }
    if !click {
        return;
    }
    let filter = |e| {
        props.get(e).is_ok_and(|p| {
            game.items()
                .get(p.0)
                .is_some_and(|t| game.editor.active || t.kind != Kind::Rug)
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
        let host = &mut game.actors[0];
        host.route.clear();
        host.target = None;
        host.say(format!("👋 和 {name} 打了个招呼！"));
        return;
    }
    let index = hit
        .and_then(|e| props.get(e).ok())
        .map(|p| p.0)
        .or_else(|| {
            game.items()
                .iter()
                .rposition(|t| t.kind != Kind::Rug && t.contains(cell))
        });
    if game.editor.active {
        if let Some(i) = index {
            game.edit(Edit::Select(i));
        }
    } else if index.is_some() || game.grid.open(cell) {
        game.go(cell, index);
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
    if game.editor.active {
        return;
    }
    let game = &mut *game;
    let mut arrived = None;
    for (i, a) in game.actors.iter_mut().enumerate() {
        if let Some((_, ttl)) = &mut a.reaction {
            *ttl -= dt;
            if *ttl <= 0. {
                a.reaction = None;
                a.nap = false;
            }
        }
        if let Some(&next) = a.route.front() {
            let to = point(next) - a.pos;
            let horizontal = to.dot(Quat::from_rotation_y(rig.current.yaw) * Vec3::X);
            if horizontal.abs() > 0.006 {
                a.facing = -horizontal.signum();
            }
            let step = dt * if i == 0 { 1.82 } else { 1.16 };
            if to.length() <= step {
                a.pos = point(next);
                a.route.pop_front();
            } else {
                a.pos += step * to.normalize();
            }
        } else if let Some(id) = a.target.take() {
            arrived = Some(id);
        } else if session.captures.is_none() && a.action != "sleep" {
            a.idle -= dt;
            if a.idle <= 0. {
                let tick = (time.elapsed_secs() * 10.) as i32 + i as i32 * 31;
                let start = tile(a.pos);
                for n in 0..12 {
                    let k = tick + n;
                    let goal = start + ivec2(k * 5 % 9 - 4, k * 13 % 7 - 3);
                    if let Some(path) = game.grid.path(start, goal)
                        && (2..=7).contains(&path.len())
                    {
                        a.route = path;
                        break;
                    }
                }
                a.idle = 5. + (tick % 6) as f32;
            }
        }
    }
    if let Some(id) = arrived {
        game.interact(id);
    }
}

type OldCards = Or<(With<Card>, With<Shadow>, With<Ripple>)>;
#[allow(clippy::too_many_arguments)]
pub fn cast(
    mut c: Commands,
    game: Res<Game>,
    mut skins: Local<Vec<String>>,
    old: Query<Entity, OldCards>,
    mut lib: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if skins.iter().eq(game.actors.iter().map(|a| &a.skin)) {
        return;
    }
    for e in &old {
        c.entity(e).despawn();
    }
    *skins = game.actors.iter().map(|a| a.skin.clone()).collect();
    let quad = meshes.add(Rectangle::new(1., 1.));
    let shade = lib.material(
        Decal(0x481d2b, Pattern::Shadow, 162),
        &mut mats,
        &mut images,
    );
    for (i, key) in skins.iter().enumerate() {
        c.spawn((
            Card(i),
            Mesh3d(quad.clone()),
            MeshMaterial3d(mats.add(super::skins::card(key, &mut images))),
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
        let walk =
            !a.route.is_empty() || matches!(a.action.as_str(), "play" | "walk" | "pet" | "wave");
        let nap = a.nap || a.action == "sleep";
        let (tilt, bounce) = if nap {
            (0.197, 0.)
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
        tr.translation = a.pos + Vec3::Y * (h * 0.399 + 0.041 + bounce);
        tr.rotation = Quat::from_rotation_y(rig.current.yaw) * Quat::from_rotation_z(tilt);
        tr.scale = vec3(w * a.facing / breathe, h, 1.);
    }
    for (id, mut tr) in &mut shadows {
        tr.translation = game.actors[id.0].pos + Vec3::Y * 0.051;
        tr.rotation = Quat::from_rotation_y(rig.current.yaw) * Quat::from_rotation_x(-FRAC_PI_2);
        tr.scale = vec3(1.46, 0.759, 1.);
    }
    for mut tr in &mut rings {
        if let Some((p, t)) = game.ripple {
            tr.rotation = Quat::from_rotation_x(-FRAC_PI_2);
            tr.translation = p + Vec3::Y * 0.063;
            tr.scale = Vec3::splat(0.335 + t * 0.79);
        } else {
            tr.translation = Vec3::NEG_Y * 6.;
        }
    }
}
