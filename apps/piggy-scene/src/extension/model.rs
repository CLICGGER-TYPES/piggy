//! Small parts use shared meshes/materials. Furniture is described in its
//! own local coordinates, with the same geometry used for placement previews.
use super::{
    Game, Mood,
    layout::*,
    surface::{self, Pattern, rgb},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    prelude::*,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum Finish {
    Matte(u32),
    Wood(u32),
    Cloth(u32),
    Brass,
    Glaze(u32),
    Glow(u32, u8),
    Map(u32, Pattern),
    Decal(u32, Pattern, u8),
    Flat(Pattern),
    Tint(bool),
    GridLine,
}
pub use Finish::*;
impl From<u32> for Finish {
    fn from(c: u32) -> Self {
        Matte(c)
    }
}

#[derive(Hash, Eq, PartialEq, Clone, Copy)]
enum Shape {
    Block([u32; 4]),
    Orb,
    Drum,
    Taper(u32),
    Plane,
    Hoop,
}

#[derive(Default, Resource)]
pub struct Library {
    meshes: HashMap<Shape, Handle<Mesh>>,
    materials: HashMap<Finish, Handle<StandardMaterial>>,
    images: HashMap<Pattern, Handle<Image>>,
}
impl Library {
    fn mesh(&mut self, shape: Shape, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.meshes
            .entry(shape)
            .or_insert_with(|| {
                meshes.add(match shape {
                    Shape::Block(key) => {
                        let [x, y, z, r] = key.map(f32::from_bits);
                        surface::bevel(vec3(x, y, z), r)
                    }
                    Shape::Orb => Sphere::new(0.5).mesh().uv(20, 14),
                    Shape::Drum => Cylinder::new(0.5, 1.).mesh().resolution(48).build(),
                    Shape::Taper(top) => ConicalFrustum {
                        radius_bottom: 0.5,
                        radius_top: f32::from_bits(top) * 0.5,
                        height: 1.,
                    }
                    .into(),
                    Shape::Plane => Rectangle::new(1., 1.).into(),
                    Shape::Hoop => Torus::new(0.38, 0.5).into(),
                })
            })
            .clone()
    }
    pub fn material(
        &mut self,
        key: Finish,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Handle<StandardMaterial> {
        self.materials
            .entry(key)
            .or_insert_with(|| {
                let mut m = StandardMaterial {
                    perceptual_roughness: 0.88,
                    ..default()
                };
                let mut map = None;
                let color = match key {
                    Matte(c) => c,
                    Wood(c) => {
                        map = Some(Pattern::Oak);
                        m.perceptual_roughness = 0.46;
                        c
                    }
                    Cloth(c) => {
                        map = Some(Pattern::Fabric);
                        m.perceptual_roughness = 0.98;
                        c
                    }
                    Brass => {
                        m.metallic = 0.62;
                        m.perceptual_roughness = 0.32;
                        0xedaf53
                    }
                    Glaze(c) => {
                        m.perceptual_roughness = 0.21;
                        c
                    }
                    Glow(c, strength) => {
                        m.emissive = LinearRgba::from(rgb(c)) * strength as f32;
                        c
                    }
                    Map(c, p) => {
                        map = Some(p);
                        if p == Pattern::River {
                            m.perceptual_roughness = 0.32
                        }
                        if p == Pattern::Carpet {
                            m.alpha_mode = AlphaMode::Mask(0.5)
                        }
                        c
                    }
                    Flat(p) => {
                        map = Some(p);
                        m.unlit = true;
                        0xffffff
                    }
                    Decal(c, p, alpha) => {
                        map = Some(p);
                        m.unlit = true;
                        m.alpha_mode = AlphaMode::Blend;
                        m.base_color = rgb(c).with_alpha(alpha as f32 / 255.);
                        c
                    }
                    Tint(valid) => {
                        m.alpha_mode = AlphaMode::Blend;
                        m.unlit = true;
                        if valid { 0x00e98a } else { 0xff163e }
                    }
                    GridLine => {
                        m.alpha_mode = AlphaMode::Blend;
                        m.unlit = true;
                        0xf7fff7
                    }
                };
                m.base_color = rgb(color).with_alpha(match key {
                    Tint(_) => 0.54,
                    GridLine => 0.74,
                    Decal(_, _, a) => a as f32 / 255.,
                    _ => 1.,
                });
                m.base_color_texture = map.map(|p| {
                    self.images
                        .entry(p)
                        .or_insert_with(|| images.add(surface::texture(p)))
                        .clone()
                });
                materials.add(m)
            })
            .clone()
    }
}

struct Part {
    shape: Shape,
    finish: Finish,
    pose: Transform,
}
#[derive(Default)]
pub struct Model {
    parts: Vec<Part>,
    lights: Vec<(Vec3, f32)>,
}
impl Model {
    fn part(
        &mut self,
        shape: Shape,
        p: Vec3,
        size: Vec3,
        finish: impl Into<Finish>,
    ) -> &mut Transform {
        self.parts.push(Part {
            shape,
            finish: finish.into(),
            pose: Transform::from_translation(p).with_scale(size),
        });
        &mut self.parts.last_mut().unwrap().pose
    }
    pub fn block(&mut self, p: Vec3, s: Vec3, r: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(
            Shape::Block([s.x, s.y, s.z, r].map(f32::to_bits)),
            p,
            Vec3::ONE,
            c,
        )
    }
    pub fn orb(&mut self, p: Vec3, s: Vec3, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Orb, p, s, c)
    }
    pub fn drum(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Drum, p, vec3(w, h, w), c)
    }
    pub fn taper(
        &mut self,
        p: Vec3,
        base: f32,
        top: f32,
        h: f32,
        c: impl Into<Finish>,
    ) -> &mut Transform {
        self.part(
            Shape::Taper((top / base).to_bits()),
            p,
            vec3(base, h, base),
            c,
        )
    }
    pub fn hoop(&mut self, p: Vec3, w: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Hoop, p, Vec3::splat(w), c)
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, d: f32, c: impl Into<Finish>) {
        self.drum((a + b) * 0.5, d, a.distance(b), c).rotation =
            Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
    }
    pub fn panel(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Plane, p, vec3(w, h, 1.), c)
    }
    pub fn mat(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) {
        self.panel(p, w, h, c)
            .rotate_x(-std::f32::consts::FRAC_PI_2)
    }
    pub fn shade(&mut self, p: Vec3, w: f32, d: f32, opacity: u8) {
        self.mat(p, w, d, Decal(0x411b24, Pattern::Shadow, opacity));
    }
    pub fn light(&mut self, p: Vec3, lumens: f32) {
        self.lights.push((p, lumens))
    }
}

#[derive(Component)]
pub struct Prop(pub usize);
#[derive(Component)]
pub struct Scenery;
#[derive(Component)]
pub struct Ghost;
#[derive(Component)]
pub struct Glint(pub Vec3);
#[derive(Component)]
pub struct Water;

#[derive(bevy::ecs::system::SystemParam)]
pub struct Atelier<'w, 's> {
    commands: Commands<'w, 's>,
    lib: ResMut<'w, Library>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

impl Atelier<'_, '_> {
    fn draw(
        &mut self,
        model: Model,
        pose: Transform,
        pick: Option<usize>,
        ghost: Option<bool>,
        mood: Mood,
    ) {
        let root = self.commands.spawn((pose, Visibility::Inherited)).id();
        if ghost.is_some() {
            self.commands.entity(root).insert(Ghost);
        } else {
            self.commands.entity(root).insert(Scenery);
        }
        for part in model.parts {
            let decal = matches!(part.finish, Decal(..) | GridLine);
            if ghost.is_some() && decal {
                continue;
            }
            let key = ghost.map_or(part.finish, Tint);
            let mesh = self.lib.mesh(part.shape, &mut self.meshes);
            let material = self
                .lib
                .material(key, &mut self.materials, &mut self.images);
            let mut entity = self.commands.spawn((
                ChildOf(root),
                Mesh3d(mesh),
                MeshMaterial3d(material),
                part.pose,
            ));
            if ghost.is_some() || decal || matches!(key, Flat(_)) {
                entity.insert(NotShadowCaster);
            }
            if let Some(index) = pick
                && !decal
            {
                entity.insert(Prop(index));
            }
            if matches!(key, Map(_, Pattern::River)) {
                entity.insert(Water);
            }
            if matches!(key, Glow(0xc2ffff, _)) {
                entity.insert(Glint(part.pose.translation));
            }
        }
        if ghost.is_none() {
            for (position, brightness) in model.lights {
                self.commands.spawn((
                    ChildOf(root),
                    PointLight {
                        color: rgb(0xffab58),
                        intensity: brightness
                            * match mood {
                                Mood::Day => 0.29,
                                Mood::Sunset => 0.92,
                                Mood::Night => 1.84,
                            },
                        radius: 0.16,
                        range: 5.,
                        ..default()
                    },
                    Transform::from_translation(position),
                ));
            }
        }
    }
}
fn pose(t: Item) -> Transform {
    Transform::from_translation(t.center()).with_rotation(Quat::from_rotation_y(t.angle()))
}
pub fn rebuild(
    mut art: Atelier,
    game: Res<Game>,
    roots: Query<Entity, With<Scenery>>,
    mut last: Local<Option<u64>>,
) {
    if *last == Some(game.revision) {
        return;
    }
    *last = Some(game.revision);
    for e in &roots {
        art.commands.entity(e).despawn();
    }
    let mood = game.mood;
    let (sun, angle, strength, sky, ambient) = match mood {
        Mood::Day => (0xffebd2, vec3(4., 7., 2.), 4100., 0xfff7ef, 292.),
        Mood::Sunset => (0xffad60, vec3(6., 3.1, 1.2), 4520., 0xf0bccb, 251.),
        Mood::Night => (0x97b8ff, vec3(4., 6., -3.), 1750., 0x97a5ff, 394.),
    };
    art.commands.insert_resource(GlobalAmbientLight {
        color: rgb(sky),
        brightness: ambient,
        ..default()
    });
    art.commands.spawn((
        Scenery,
        DirectionalLight {
            illuminance: strength,
            color: rgb(sun),
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.015,
            shadow_normal_bias: 0.65,
            ..default()
        },
        Transform::from_translation(angle).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 34.,
            ..default()
        }
        .build(),
    ));
    let mut model = Model::default();
    model.environment(game.scene, game.mood);
    if game.editor.active {
        for k in 0..=WIDTH {
            model.block(
                vec3(k as f32 * CELL - 4., 0.049, 0.),
                vec3(0.012, 0.002, 7.),
                0.0005,
                GridLine,
            );
        }
        for k in 0..=DEPTH {
            model.block(
                vec3(0., 0.049, k as f32 * CELL - 3.5),
                vec3(8., 0.002, 0.012),
                0.0005,
                GridLine,
            );
        }
    }
    art.draw(model, Transform::IDENTITY, None, None, mood);
    for (i, &t) in game.items().iter().enumerate() {
        if game.editor.selection.is_some_and(|(id, _)| id == Some(i)) {
            continue;
        }
        let mut model = Model::default();
        let (w, d) = t.kind.info_size();
        if t.kind != Kind::Rug {
            model.shade(Vec3::Y * 0.043, w * 1.54, d * 1.61, 117);
        }
        model.furniture(t.kind, !game.off.contains(&i), mood);
        art.draw(model, pose(t), Some(i), None, mood);
    }
}
impl Kind {
    pub fn info_size(self) -> (f32, f32) {
        let (_, _, w, d) = self.info();
        (w as f32 * CELL, d as f32 * CELL)
    }
}
pub fn preview(
    mut art: Atelier,
    game: Res<Game>,
    old: Query<Entity, With<Ghost>>,
    mut last: Local<Option<(Item, bool)>>,
) {
    let next = game
        .editor
        .selection
        .map(|(id, t)| (t, game.allowed(id, t)));
    if *last == next {
        return;
    }
    *last = next;
    for e in &old {
        art.commands.entity(e).despawn();
    }
    if let Some((t, valid)) = next {
        let mut model = Model::default();
        model.furniture(t.kind, false, game.mood);
        let (w, d) = t.kind.info_size();
        model.block(Vec3::Y * 0.059, vec3(w, 0.015, d), 0.006, Matte(0));
        art.draw(model, pose(t), None, Some(valid), game.mood);
    }
}
pub fn shimmer(
    time: Res<Time>,
    mut glints: Query<(&Glint, &mut Transform)>,
    mut water: Query<&mut Transform, (With<Water>, Without<Glint>)>,
) {
    let t = time.elapsed_secs();
    for (p, mut tr) in &mut glints {
        let phase = t * 1.6 + p.0.x * 8. + p.0.z * 11.;
        tr.translation = p.0 + vec3(phase.cos() * 0.09, phase.sin() * 0.019, 0.);
        tr.scale.x = 0.025 + 0.27 * (phase.sin() * 0.5 + 0.5).powi(3);
    }
    for mut tr in &mut water {
        tr.translation.y = -0.39 + 0.022 * t.sin();
        tr.translation.x = 0.088 * (t * 0.6).sin();
    }
}
