//! Small parts use shared meshes/materials. Furniture is described in its
//! own local coordinates, with the same geometry used for placement previews.
use super::{
    Game, Mood,
    effects::{Animated, Motion, PropState},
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
    Chrome,
    Pearl(u32),
    Lacquer(u32),
    Glass(u32, u8),
    Liquid(u32, u8),
    Lagoon,
    Bubble(u32),
    Display(Pattern, u8),
    Planet,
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
    SmallOrb,
    Glimmer,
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
    cards: HashMap<(bool, String), Handle<StandardMaterial>>,
    screens: [Vec<Handle<StandardMaterial>>; 6],
}
impl Library {
    pub fn cached_asset_counts(&self) -> (usize, usize, usize, usize) {
        (
            self.meshes.len(),
            self.materials.len(),
            self.images.len(),
            self.cards.len(),
        )
    }

    pub fn card_material(
        &mut self,
        skin: &str,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
        aero: bool,
    ) -> Handle<StandardMaterial> {
        let key = (aero, skin.to_owned());
        if let Some(material) = self.cards.get(&key) {
            return material.clone();
        }
        let material = materials.add(super::skins::card(skin, images, aero));
        self.cards.insert(key, material.clone());
        material
    }

    /// Shared translucent emerald/coral material for placement previews, so
    /// asynchronous GLB ghost meshes and the footprint pad can reuse the
    /// exact tint the hand-built preview path paints with.
    pub fn tint_material(
        &mut self,
        valid: bool,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Handle<StandardMaterial> {
        self.material(Tint(valid), materials, images)
    }

    // The desktop on a monitor is only about 65 pixels wide. Cache its
    // animated UV offsets once instead of re-preparing a GPU material every tick.
    fn prepare_screens(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        if !self.screens[0].is_empty() {
            return;
        }
        for (index, (pattern, strength)) in [
            (Pattern::Aurora, 2),
            (Pattern::Aurora, 5),
            (Pattern::Dusk, 2),
            (Pattern::Desktop, 2),
            (Pattern::Desktop, 4),
            (Pattern::Phosphor, 2),
        ]
        .into_iter()
        .enumerate()
        {
            let base = self.material(Display(pattern, strength), materials, images);
            let mut frame = materials.get(&base).unwrap().clone();
            for step in 0..=16 {
                frame.uv_transform = bevy::math::Affine2::from_scale_angle_translation(
                    vec2(0.68, 1.),
                    0.,
                    vec2(step as f32 * 0.02, 0.),
                );
                if pattern == Pattern::Desktop {
                    frame.uv_transform = bevy::math::Affine2::IDENTITY;
                    frame.emissive = LinearRgba::WHITE * (strength as f32 + step as f32 * 0.012);
                }
                self.screens[index].push(materials.add(frame.clone()));
            }
        }
    }
    pub fn screen(
        &self,
        scene: SceneId,
        style: Style,
        active: bool,
        time: f32,
    ) -> &Handle<StandardMaterial> {
        let index = (8. + 8. * (time * 0.94).sin()).round() as usize;
        let bank = if scene == SceneId::Basement {
            2
        } else {
            active as usize
        };
        &self.screens[bank + if style == Style::Aero { 3 } else { 0 }][index]
    }
    fn mesh(&mut self, shape: Shape, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.meshes
            .entry(shape)
            .or_insert_with(|| {
                meshes.add(match shape {
                    Shape::Block(key) => {
                        let [x, y, z, r] = key.map(f32::from_bits);
                        surface::bevel(vec3(x, y, z), r)
                    }
                    Shape::Glimmer => Circle::new(0.5).mesh().resolution(8).build(),
                    Shape::SmallOrb => Sphere::new(0.5).mesh().uv(16, 10),
                    Shape::Orb => Sphere::new(0.5).mesh().uv(20, 14),
                    Shape::Drum => Cylinder::new(0.5, 1.).mesh().resolution(24).build(),
                    Shape::Taper(top) => ConicalFrustum {
                        radius_bottom: 0.5,
                        radius_top: f32::from_bits(top) * 0.5,
                        height: 1.,
                    }
                    .into(),
                    Shape::Plane => Rectangle::new(1., 1.).into(),
                    Shape::Hoop => Torus::new(0.38, 0.5).mesh().minor_resolution(8).build(),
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
                if matches!(key, Chrome | Pearl(_) | Lacquer(_) | Planet) {
                    m.perceptual_roughness = 0.19;
                }
                if matches!(key, Glass(..) | Liquid(..) | Lagoon | Bubble(_) | Planet) {
                    m.clearcoat = 1.;
                    m.clearcoat_perceptual_roughness = 0.06;
                }
                if matches!(key, Glass(..) | Liquid(..) | Lagoon | Bubble(_)) {
                    m.alpha_mode = AlphaMode::Blend;
                    m.perceptual_roughness = 0.08;
                    m.reflectance = 0.9;
                }
                let color = match key {
                    Chrome => {
                        m.metallic = 0.84;
                        m.emissive = LinearRgba::rgb(0.165, 0.278, 0.336);
                        0xdaeeff
                    }
                    Pearl(c) => c,
                    Lacquer(c) => {
                        map = Some(Pattern::Oak);
                        c
                    }
                    Glass(c, _) | Liquid(c, _) | Bubble(c) => {
                        m.emissive = LinearRgba::from(rgb(c)) * 0.09;
                        c
                    }
                    Lagoon => {
                        // Draw caustics and the glossy top surface in one pass,
                        // behind the other transparent details on the deck.
                        map = Some(Pattern::Lagoon);
                        m.depth_bias = -30.;
                        m.emissive = LinearRgba::rgb(0., 0.086, 0.112);
                        0xc6ffff
                    }
                    Planet => {
                        map = Some(Pattern::Earth);
                        m.emissive = LinearRgba::WHITE * 0.62;
                        0xffffff
                    }
                    Display(p, intensity) => {
                        map = Some(p);
                        m.emissive = LinearRgba::WHITE * intensity as f32;
                        m.perceptual_roughness = 0.14;
                        0xffffff
                    }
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
                        if p == Pattern::Surf {
                            m.alpha_mode = AlphaMode::Mask(0.5);
                        }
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
                    Glass(_, a) | Liquid(_, a) => a as f32 / 255.,
                    Bubble(_) => 0.37,
                    Lagoon => 0.91,
                    Flat(Pattern::Horizon(Mood::Day)) => 1.,
                    Tint(_) => 0.54,
                    GridLine => 0.74,
                    Decal(_, _, a) => a as f32 / 255.,
                    _ => 1.,
                });
                if matches!(key, Flat(Pattern::Horizon(Mood::Day))) {
                    m.base_color = Color::linear_rgb(1.24, 1.29, 1.34);
                }
                m.base_color_texture = map.map(|p| {
                    self.images
                        .entry(p)
                        .or_insert_with(|| images.add(surface::texture(p)))
                        .clone()
                });
                if matches!(key, Display(..) | Planet) {
                    m.emissive_texture = m.base_color_texture.clone();
                }
                materials.add(m)
            })
            .clone()
    }
}

struct Part {
    shape: Shape,
    finish: Finish,
    pose: Transform,
    motion: Option<Motion>,
    casts_shadows: bool,
    wall: Option<WallMotion>,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum WallSurface {
    Back,
    Left,
    Front,
    Right,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum WallMotion {
    Shell(WallSurface),
    Detail(WallSurface),
}
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct WallPiece {
    motion: WallMotion,
    base: Transform,
}
fn wall_is_near(surface: WallSurface, forward: Vec3) -> bool {
    match surface {
        WallSurface::Back => forward.z > 0.,
        WallSurface::Front => forward.z < 0.,
        WallSurface::Left => forward.x > 0.,
        WallSurface::Right => forward.x < 0.,
    }
}
#[cfg(test)]
mod wall_tests {
    use super::{WallSurface, wall_is_near};
    use bevy::prelude::Vec3;

    #[test]
    fn camera_quadrants_lower_only_the_two_near_walls() {
        let cases = [
            (Vec3::new(-0.7, 0., -0.7), [false, false, true, true]),
            (Vec3::new(0.7, 0., -0.7), [false, true, true, false]),
            (Vec3::new(-0.7, 0., 0.7), [true, false, false, true]),
            (Vec3::new(0.7, 0., 0.7), [true, true, false, false]),
        ];
        let surfaces = [
            WallSurface::Back,
            WallSurface::Left,
            WallSurface::Front,
            WallSurface::Right,
        ];
        for (forward, expected) in cases {
            for (surface, near) in surfaces.into_iter().zip(expected) {
                assert_eq!(
                    wall_is_near(surface, forward),
                    near,
                    "{surface:?}, {forward:?}"
                );
            }
        }
    }
}
#[derive(Default)]
pub struct Model {
    parts: Vec<Part>,
    lights: Vec<(Vec3, f32, u32)>,
    pub aero: bool,
    pub basement: bool,
}
impl Model {
    fn new(style: Style) -> Self {
        Self {
            aero: style == Style::Aero,
            ..default()
        }
    }
    fn for_scene(scene: SceneId, style: Style) -> Self {
        let basement = scene == SceneId::Basement;
        Self {
            basement,
            ..Self::new(style)
        }
    }
    pub fn mark(&self) -> usize {
        self.parts.len()
    }
    pub(super) fn wall_since(&mut self, index: usize, motion: WallMotion) {
        for part in &mut self.parts[index..] {
            part.wall = Some(motion);
        }
    }
    pub fn animate_since(&mut self, index: usize, channel: Motion) {
        for part in &mut self.parts[index..] {
            part.motion = Some(channel);
        }
    }
    fn part(
        &mut self,
        shape: Shape,
        p: Vec3,
        size: Vec3,
        finish: impl Into<Finish>,
    ) -> &mut Transform {
        self.part_with_shadow(shape, p, size, finish, true)
    }
    fn part_with_shadow(
        &mut self,
        shape: Shape,
        p: Vec3,
        size: Vec3,
        finish: impl Into<Finish>,
        casts_shadows: bool,
    ) -> &mut Transform {
        self.parts.push(Part {
            shape,
            motion: None,
            finish: if self.aero {
                finish.into().dream()
            } else {
                finish.into()
            },
            pose: Transform::from_translation(p).with_scale(size),
            casts_shadows,
            wall: None,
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
    pub fn block_no_shadow(
        &mut self,
        p: Vec3,
        s: Vec3,
        r: f32,
        c: impl Into<Finish>,
    ) -> &mut Transform {
        self.part_with_shadow(
            Shape::Block([s.x, s.y, s.z, r].map(f32::to_bits)),
            p,
            Vec3::ONE,
            c,
            false,
        )
    }
    pub fn orb(&mut self, p: Vec3, s: Vec3, c: impl Into<Finish>) -> &mut Transform {
        self.part(
            if s.max_element() < 0.7 {
                Shape::SmallOrb
            } else {
                Shape::Orb
            },
            p,
            s,
            c,
        )
    }
    pub fn orb_no_shadow(&mut self, p: Vec3, s: Vec3, c: impl Into<Finish>) -> &mut Transform {
        self.part_with_shadow(
            if s.max_element() < 0.7 {
                Shape::SmallOrb
            } else {
                Shape::Orb
            },
            p,
            s,
            c,
            false,
        )
    }
    pub fn drum(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Drum, p, vec3(w, h, w), c)
    }
    pub fn drum_no_shadow(
        &mut self,
        p: Vec3,
        w: f32,
        h: f32,
        c: impl Into<Finish>,
    ) -> &mut Transform {
        self.part_with_shadow(Shape::Drum, p, vec3(w, h, w), c, false)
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
    pub fn taper_no_shadow(&mut self, p: Vec3, base: f32, top: f32, h: f32, c: impl Into<Finish>) {
        self.part_with_shadow(
            Shape::Taper((top / base).to_bits()),
            p,
            vec3(base, h, base),
            c,
            false,
        );
    }
    pub fn hoop(&mut self, p: Vec3, w: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Hoop, p, Vec3::splat(w), c)
    }
    pub fn hoop_no_shadow(&mut self, p: Vec3, w: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part_with_shadow(Shape::Hoop, p, Vec3::splat(w), c, false)
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, d: f32, c: impl Into<Finish>) {
        self.drum((a + b) * 0.5, d, a.distance(b), c).rotation =
            Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
    }
    pub fn rod_no_shadow(&mut self, a: Vec3, b: Vec3, d: f32, c: impl Into<Finish>) {
        self.part_with_shadow(
            Shape::Drum,
            (a + b) * 0.5,
            vec3(d, a.distance(b), d),
            c,
            false,
        )
        .rotation = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
    }
    pub fn panel(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) -> &mut Transform {
        self.part(Shape::Plane, p, vec3(w, h, 1.), c)
    }
    pub fn panel_no_shadow(
        &mut self,
        p: Vec3,
        w: f32,
        h: f32,
        c: impl Into<Finish>,
    ) -> &mut Transform {
        self.part_with_shadow(Shape::Plane, p, vec3(w, h, 1.), c, false)
    }
    pub fn mat(&mut self, p: Vec3, w: f32, h: f32, c: impl Into<Finish>) {
        self.panel(p, w, h, c)
            .rotate_x(-std::f32::consts::FRAC_PI_2)
    }
    pub fn glimmer(&mut self, pos: Vec3) {
        self.part(
            Shape::Glimmer,
            pos,
            vec3(0.186, 0.044, 1.),
            Glow(0xc2ffff, 1),
        )
        .rotate_x(-std::f32::consts::FRAC_PI_2);
    }
    pub fn shade(&mut self, p: Vec3, w: f32, d: f32, opacity: u8) {
        self.mat(p, w, d, Decal(0x411b24, Pattern::Shadow, opacity));
    }
    pub fn light(&mut self, p: Vec3, lumens: f32) {
        self.colored_light(p, lumens, 0xffab58)
    }
    pub fn colored_light(&mut self, p: Vec3, lumens: f32, color: u32) {
        self.lights.push((p, lumens, color))
    }
}

#[derive(Component)]
pub struct Prop(pub usize);
#[derive(Component)]
pub struct Scenery;
#[derive(Component)]
pub struct HouseSun;
#[derive(Component)]
pub struct Ghost;
#[derive(Component)]
pub struct FootprintPad;
#[derive(Component)]
pub struct Glint(pub Vec3);
#[derive(Component)]
pub struct Water;

#[derive(bevy::ecs::system::SystemParam)]
pub struct Atelier<'w, 's> {
    commands: Commands<'w, 's>,
    asset_server: Res<'w, AssetServer>,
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
            for valid in [true, false] {
                self.lib
                    .material(Tint(valid), &mut self.materials, &mut self.images);
            }
        } else {
            self.commands.entity(root).insert(Scenery);
        }
        for part in model.parts {
            let decal = matches!(part.finish, Decal(..) | GridLine);
            if ghost.is_some()
                && (decal
                    || matches!(
                        part.motion,
                        Some(
                            Motion::Bubble(..)
                                | Motion::Food(_)
                                | Motion::Droplet(_)
                                | Motion::Fish(_)
                        )
                    ))
            {
                continue;
            }
            if ghost.is_none() && matches!(part.motion, Some(Motion::Screen)) {
                self.lib
                    .prepare_screens(&mut self.materials, &mut self.images);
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
            if let Some(wall) = part.wall {
                entity.insert(WallPiece {
                    motion: wall,
                    base: part.pose,
                });
            }
            if !part.casts_shadows
                || ghost.is_some()
                || part.shape == Shape::Glimmer
                || decal
                || matches!(
                    key,
                    Flat(_) | Bubble(_) | Liquid(..) | Glass(..) | Lagoon | Map(_, Pattern::River)
                )
                || matches!(
                    part.motion,
                    Some(Motion::Food(_) | Motion::Droplet(_) | Motion::Foam)
                )
            {
                entity.insert(NotShadowCaster);
            }
            let mut pickable = !decal;
            if let Some(channel) = part.motion {
                pickable &= !matches!(
                    channel,
                    Motion::Bubble(..) | Motion::Food(_) | Motion::Droplet(_)
                );
                if ghost.is_none() {
                    entity.insert(Animated {
                        channel,
                        rest: part.pose,
                        prop: pick,
                        local: pose.rotation.inverse(),
                    });
                }
            }
            if let Some(index) = pick
                && pickable
            {
                entity.insert(Prop(index));
            }
            if matches!(key, Map(_, Pattern::River) | Lagoon) {
                entity.insert(Water);
            }
            if part.shape == Shape::Glimmer {
                entity.insert(Glint(part.pose.translation));
            }
        }
        if ghost.is_none() {
            for (position, brightness, color) in model.lights {
                if mood == Mood::Day && brightness < 5000. && !model.aero {
                    continue;
                }
                self.commands.spawn((
                    ChildOf(root),
                    PointLight {
                        color: rgb(color),
                        intensity: brightness
                            * match mood {
                                Mood::Day => 0.29,
                                Mood::Sunset => 0.92,
                                Mood::Night => 1.84,
                            },
                        shadow_maps_enabled: false,
                        radius: 0.16,
                        range: if mood == Mood::Day { 2.5 } else { 3.6 },
                        ..default()
                    },
                    Transform::from_translation(position),
                ));
            }
        }
    }
}
pub(super) fn walls(
    time: Res<Time>,
    camera: Single<&Transform, With<Camera3d>>,
    mut pieces: Query<
        (
            &WallPiece,
            &mut Transform,
            &mut Visibility,
            Option<&Animated>,
        ),
        Without<Camera3d>,
    >,
    mut cut: Local<[f32; 4]>,
) {
    // Rebuilt geometry inherits the current cut, even during a style change.
    let alpha = 1. - (-time.delta_secs() * 18.).exp();
    for side in [
        WallSurface::Back,
        WallSurface::Left,
        WallSurface::Front,
        WallSurface::Right,
    ] {
        let target = if wall_is_near(side, *camera.forward()) {
            1.
        } else {
            0.
        };
        let amount = &mut cut[side as usize];
        *amount += (target - *amount) * alpha;
        if (target - *amount).abs() < 0.002 {
            *amount = target;
        }
    }
    for (piece, mut transform, mut visibility, animation) in &mut pieces {
        match piece.motion {
            WallMotion::Shell(side) => {
                let ratio = 1. - cut[side as usize] * (1. - 0.32 / 3.1);
                transform.scale.y = piece.base.scale.y * ratio;
                transform.translation.y = piece.base.translation.y * ratio;
            }
            WallMotion::Detail(side) => {
                // Animated parts already have their current pose from effects.
                let k = (1. - cut[side as usize] * 1.35).max(0.);
                if k == 0. {
                    *visibility = Visibility::Hidden;
                } else {
                    if animation.is_none() {
                        *visibility = Visibility::Inherited;
                        *transform = piece.base;
                    }
                    transform.scale *= k;
                    transform.translation.y *= k;
                }
            }
        }
    }
}
fn pose(scene: SceneId, t: Item) -> Transform {
    super::house::item_pose(scene, t)
}
#[allow(clippy::type_complexity)]
pub fn rebuild(
    mut art: Atelier,
    game: Res<Game>,
    catalog: Res<super::catalog::FurnitureCatalog>,
    mut roots: Query<
        (
            Entity,
            Option<&HouseSun>,
            Option<&Children>,
            Option<&mut super::glb::GlbInstance>,
            Option<&mut Visibility>,
        ),
        // The in-hand ghost carries Scenery and GlbInstance for its
        // asynchronous meshes; rebuild must never retire it, or every
        // placement would despawn the preview the editor owns.
        (With<Scenery>, Without<Ghost>),
    >,
    mut last: Local<Option<u64>>,
) {
    if *last == Some(game.revision) {
        return;
    }
    *last = Some(game.revision);
    let mut sun_entity = None;
    for (entity, sun, children, mut glb, mut visibility) in &mut roots {
        if sun.is_some() {
            sun_entity = Some(entity);
        } else if let Some(mut glb) = glb.take() {
            glb.pending_despawn = true;
            if children.is_none()
                && let Some(mut visibility) = visibility.take()
            {
                *visibility = Visibility::Hidden;
            }
        } else {
            art.commands.entity(entity).despawn();
        }
    }
    let mood = game.mood;
    let (sun, angle, strength, sky, ambient) = match mood {
        _ if game.scene == SceneId::Basement && game.style == Style::Aero => {
            (0xf1ffe9, vec3(1.4, 8., 2.), 4700., 0xfff8db, 490.)
        }
        _ if game.scene == SceneId::Basement => (0xffd39b, vec3(4., 6., 2.), 3850., 0xffdfc0, 370.),
        Mood::Day if game.style == Style::Aero => {
            (0xfff9ec, vec3(4.5, 7., 2.), 5900., 0xdff4fc, 510.)
        }
        Mood::Sunset if game.style == Style::Aero => {
            (0xffbc94, vec3(6., 2.5, 1.), 4950., 0xd7bceb, 465.)
        }
        Mood::Night if game.style == Style::Aero => {
            (0x76cde0, vec3(4., 6., -3.), 1450., 0x829cda, 325.)
        }
        Mood::Day => (0xffebd2, vec3(4., 7., 2.), 4100., 0xfff7ef, 292.),
        Mood::Sunset => (0xffad60, vec3(6., 3.1, 1.2), 4520., 0xf0bccb, 251.),
        Mood::Night => (0x97b8ff, vec3(4., 6., -3.), 1750., 0x97a5ff, 394.),
    };
    art.commands.insert_resource(GlobalAmbientLight {
        color: rgb(sky),
        brightness: ambient,
        ..default()
    });
    let sun = (
        DirectionalLight {
            illuminance: strength,
            color: rgb(sun),
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.015,
            shadow_normal_bias: 1.15,
            ..default()
        },
        Transform::from_translation(angle).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 8.,
            maximum_distance: 28.,
            ..default()
        }
        .build(),
    );
    if let Some(entity) = sun_entity {
        art.commands.entity(entity).insert(sun);
    } else {
        art.commands.spawn((Scenery, HouseSun, sun));
    }
    let mut model = Model::for_scene(game.scene, game.style);
    model.environment(game.scene, game.mood, game.breeze);
    if game.editor.active {
        let (left, right, back, front) = super::house::room_bounds(game.scene).world_edges();
        let width = right - left;
        let depth = front - back;
        let columns = (width / CELL).round() as i32;
        let rows = (depth / CELL).round() as i32;
        for k in 0..=columns {
            model.block(
                vec3(left + k as f32 * CELL, 0.049, (back + front) * 0.5),
                vec3(0.012, 0.002, depth),
                0.0005,
                GridLine,
            );
        }
        for k in 0..=rows {
            model.block(
                vec3((left + right) * 0.5, 0.049, back + k as f32 * CELL),
                vec3(width, 0.002, 0.012),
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
        let mut model = Model::for_scene(game.scene, game.style);
        if let Some(id) = t.kind.glb_id() {
            let Some(path) = super::glb::model_path(&catalog, id) else {
                // A saved layout may still mention a retired catalog ID.
                continue;
            };
            let mut item_pose = super::house::glb_item_pose(game.scene, t, &catalog);
            if t.kind.mount() == super::catalog::Mount::Tabletop {
                item_pose.translation.y = super::house::tabletop_height(t, game.items(), &catalog);
            }
            super::glb::spawn(
                &mut art.commands,
                &art.asset_server,
                path,
                item_pose,
                Some(i),
                game.style,
                false,
            );
            continue;
        }
        let (w, d) = t.kind.info_size();
        if t.surface == super::house::Surface::Floor && !t.kind.is_rug() {
            model.shade(Vec3::Y * 0.043, w * 1.54, d * 1.61, 117);
        }
        let item_parts = model.mark();
        model.furniture(
            t.kind,
            game.effects.get(&i).copied().unwrap_or_default(),
            mood,
        );
        let wall = match t.surface {
            super::house::Surface::WallBack => Some(WallSurface::Back),
            super::house::Surface::WallLeft => Some(WallSurface::Left),
            super::house::Surface::WallFront => Some(WallSurface::Front),
            super::house::Surface::WallRight => Some(WallSurface::Right),
            _ => None,
        };
        if let Some(surface) = wall {
            model.wall_since(item_parts, WallMotion::Detail(surface));
        }
        art.draw(model, pose(game.scene, t), Some(i), None, mood);
    }
}
impl Kind {
    pub fn info_size(self) -> (f32, f32) {
        let (_, _, w, d) = self.info();
        (w as f32 * CELL, d as f32 * CELL)
    }
}
#[allow(clippy::type_complexity)]
pub fn preview(
    mut art: Atelier,
    game: Res<Game>,
    catalog: Res<super::catalog::FurnitureCatalog>,
    mut old: Query<
        (
            Entity,
            &mut Transform,
            Option<&Children>,
            Option<&mut super::glb::GlbInstance>,
        ),
        With<Ghost>,
    >,
    mut parts: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut last: Local<Option<(Item, bool, Style)>>,
) {
    let next = game
        .editor
        .selection
        .map(|(id, t)| (t, game.allowed(id, t), game.style));
    // Hand-built ghost previews seed both tint materials in Atelier::draw.
    // GLB previews are asynchronous and bypass that path, so seed the same
    // keys before the valid/invalid edge can be crossed.
    if next
        .as_ref()
        .is_some_and(|(item, _, _)| item.kind.glb_id().is_some())
    {
        for valid in [true, false] {
            art.lib
                .material(Tint(valid), &mut art.materials, &mut art.images);
        }
    }
    if *last == next {
        return;
    }
    let previous = std::mem::replace(&mut *last, next);
    for (entity, mut transform, children, glb) in &mut old {
        // Cursor movement and rotation only change the root pose. Keep the
        // preview meshes and swap their shared tint only at a valid/invalid
        // edge. A GLB root whose scene has not materialised yet matches too,
        // so it keeps receiving the pose instead of piling up duplicates.
        if let Some((item, valid, style)) = next
            && let Some((prior, was_valid, old_style)) = previous
            && item.kind == prior.kind
            && style == old_style
        {
            transform.set_if_neq(pose(game.scene, item));
            if valid != was_valid
                && let Some(children) = children
            {
                let tint = &art.lib.materials[&Tint(valid)];
                for child in children.iter() {
                    if let Ok(mut material) = parts.get_mut(child) {
                        material.0 = tint.clone();
                    }
                }
            }
            return;
        }
        // A GLB root whose scene has not materialised yet retires through
        // the guarded cleanup system, so the asset queue cannot attach
        // meshes to an already-despawned ghost.
        if let Some(mut glb) = glb {
            glb.pending_despawn = true;
        } else {
            art.commands.entity(entity).despawn();
        }
    }
    if let Some((t, valid, _)) = next {
        if let Some(id) = t.kind.glb_id() {
            let Some(path) = super::glb::model_path(&catalog, id) else {
                return;
            };
            let mut item_pose = super::house::glb_item_pose(game.scene, t, &catalog);
            if t.kind.mount() == super::catalog::Mount::Tabletop {
                item_pose.translation.y = super::house::tabletop_height(t, game.items(), &catalog);
            }
            super::glb::spawn(
                &mut art.commands,
                &art.asset_server,
                path,
                item_pose,
                None,
                game.style,
                true,
            );
            return;
        }
        let mut model = Model::for_scene(game.scene, game.style);
        model.furniture(t.kind, PropState::default(), game.mood);
        art.draw(model, pose(game.scene, t), None, Some(valid), game.mood);
    }
}

/// Floor footprint pad under the current selection: a soft emerald or coral
/// slab with a brighter outline at the snapped cells, so the landing spot
/// and orientation read instantly while the ghost follows the cursor. The
/// pad covers both freshly chosen catalog items and picked-up furniture,
/// including GLB previews whose meshes load asynchronously.
#[allow(clippy::too_many_arguments)]
pub fn pad(
    mut commands: Commands,
    game: Res<Game>,
    mut lib: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    pads: Query<Entity, With<FootprintPad>>,
) {
    for entity in &pads {
        commands.entity(entity).despawn();
    }
    let Some((id, t)) = game.editor.selection else {
        return;
    };
    if t.surface != super::house::Surface::Floor {
        return;
    }
    let valid = game.allowed(id, t);
    let (cells_w, cells_d) = t.size();
    let (w, d) = (cells_w as f32 * CELL, cells_d as f32 * CELL);
    let tint = lib.tint_material(valid, &mut materials, &mut images);
    let mut model = Model::for_scene(game.scene, game.style);
    model.block(Vec3::Y * 0.052, vec3(w, 0.012, d), 0.004, Matte(0));
    let bar = 0.045_f32;
    let (hw, hd) = (w * 0.5 + bar * 0.5, d * 0.5 + bar * 0.5);
    let edge = Vec3::Y * 0.062;
    model.block(
        edge + vec3(0., 0., hd),
        vec3(w + bar * 2., 0.014, bar),
        0.002,
        Matte(0),
    );
    model.block(
        edge - vec3(0., 0., hd),
        vec3(w + bar * 2., 0.014, bar),
        0.002,
        Matte(0),
    );
    model.block(
        edge + vec3(hw, 0., 0.),
        vec3(bar, 0.014, d + bar * 2.),
        0.002,
        Matte(0),
    );
    model.block(
        edge - vec3(hw, 0., 0.),
        vec3(bar, 0.014, d + bar * 2.),
        0.002,
        Matte(0),
    );
    let root = commands
        .spawn((FootprintPad, pose(game.scene, t), Visibility::Inherited))
        .id();
    for part in model.parts {
        commands.spawn((
            ChildOf(root),
            Mesh3d(lib.mesh(part.shape, &mut meshes)),
            MeshMaterial3d(tint.clone()),
            part.pose,
            NotShadowCaster,
        ));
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

// Swap surface finishes at model construction, before the library lookup.
// The original geometry and the saved footprint stay identical.
impl Finish {
    // Shared warm furniture uses natural timber, fruit-coloured cushions and
    // vivid leaves. Keep explicit room finishes, screens and tile maps intact.
    fn dream(self) -> Finish {
        match self {
            Brass => Matte(0xb6aaa0),
            Glass(0x54caff | 0x44dcff, _) => Matte(0xdbd7d3),
            Pearl(0x62edff) => Matte(0x888d95),
            Wood(0x99543a) | Matte(0x284846) => Matte(0x727885),
            Wood(0xe8a769 | 0xffcd89) => Matte(0xe9e5d8),
            Wood(c) => {
                let level = ((c >> 16) + ((c >> 8) & 255) + (c & 255)) / 3;
                let tone = 90 + level / 2;
                Matte(((tone + 16) << 16) | ((tone + 10) << 8) | tone)
            }
            Glaze(0xfff1d0 | 0xe4aa65 | 0xe17a4d | 0xf19a63) => Glaze(0xf1efea),
            Matte(0x23795a | 0x368558 | 0x3f9757 | 0x438e54 | 0x368451) => Matte(0x548571),
            Matte(0x66ab5c | 0x67b147 | 0x54a653 | 0x7cb752) => Matte(0x7ba785),
            Matte(0x9bc65b | 0x88c54d | 0x99d159) => Matte(0xa6bd83),
            Cloth(0x277267 | 0x48a28a | 0x58ae93 | 0x79c3a0) => Cloth(0x87aaa6),
            Cloth(0x76bd95 | 0x347965 | 0x68a998 | 0xdd735a | 0xe9826a | 0xdc6041) => {
                Cloth(0xa0b4c4)
            }
            Cloth(0xffbb54 | 0xffb44c | 0xee7763 | 0xe9a541 | 0xef8051) => Cloth(0xcaa6ac),
            Cloth(0xffd9af | 0xe59960 | 0xd75c43 | 0xf59c79) => Cloth(0xb9b3cd),
            Cloth(0xffd3a3 | 0xfff1d0) => Cloth(0xeeeae3),
            _ => self,
        }
    }
}

#[cfg(test)]
mod furniture_geometry_tests {
    use super::*;
    use crate::extension::{Mood, catalog::Kind, effects::PropState, layout::Style};

    fn part_half_extents(part: &Part) -> Vec3 {
        let local = match part.shape {
            Shape::Block(key) => {
                vec3(
                    f32::from_bits(key[0]),
                    f32::from_bits(key[1]),
                    f32::from_bits(key[2]),
                ) * 0.5
            }
            Shape::Orb | Shape::SmallOrb => part.pose.scale * 0.5,
            Shape::Drum | Shape::Taper(_) | Shape::Hoop => part.pose.scale * 0.5,
            Shape::Plane | Shape::Glimmer => {
                vec3(part.pose.scale.x * 0.5, 0., part.pose.scale.z * 0.5)
            }
        };
        let x = (part.pose.rotation * Vec3::X).abs();
        let y = (part.pose.rotation * Vec3::Y).abs();
        let z = (part.pose.rotation * Vec3::Z).abs();
        x * local.x + y * local.y + z * local.z
    }

    #[test]
    fn ceiling_fixtures_are_compact_horizontal_and_do_not_cast_dark_shadows() {
        for kind in [Kind::CeilingLamp, Kind::PendantLamp, Kind::PaperLantern] {
            let mut model = Model::new(Style::Warm);
            model.furniture(kind, PropState::default(), Mood::Day);
            assert!(!model.parts.is_empty(), "{kind:?} has no geometry");
            assert!(
                model.parts.iter().all(|part| !part.casts_shadows),
                "{kind:?} contains a shadow-casting part"
            );
            assert!(
                model
                    .parts
                    .iter()
                    .all(|part| part.pose.translation.y >= -0.9),
                "{kind:?} hangs too low"
            );
            assert_eq!(model.lights.len(), 1, "{kind:?} should retain light output");
            if kind == Kind::PaperLantern {
                assert!(
                    model
                        .parts
                        .iter()
                        .filter(|part| part.shape == Shape::Hoop)
                        .all(|part| (part.pose.rotation * Vec3::Y).dot(Vec3::Y) > 0.99),
                    "paper lantern hoops must stay horizontal"
                );
            }
        }
    }

    #[test]
    fn wall_mounted_furniture_stays_on_the_room_side_of_its_anchor() {
        for kind in [
            Kind::Painting,
            Kind::WallClock,
            Kind::HangingPlanter,
            Kind::WallShelf,
        ] {
            let mut model = Model::new(Style::Warm);
            model.furniture(kind, PropState::default(), Mood::Day);
            for (index, part) in model.parts.iter().enumerate() {
                assert!(
                    part.pose.translation.z >= 0.,
                    "{kind:?} part {index} is centered behind the +Z-facing wall anchor at {:?}",
                    part.pose.translation
                );
            }
        }
    }

    #[test]
    fn moon_lamp_front_inset_is_light_instead_of_a_dark_badge() {
        let mut model = Model::new(Style::Warm);
        model.furniture(Kind::MoonLamp, PropState::default(), Mood::Day);
        let inset = model
            .parts
            .iter()
            .find(|part| part.pose.translation == vec3(0.13, 1.53, 0.09))
            .expect("moon lamp front inset exists");
        assert!(inset.finish == Pearl(0xffefca));
    }

    #[test]
    fn new_wall_and_floor_furniture_keeps_geometry_on_its_mounting_surface() {
        for kind in [
            Kind::BathCabinet,
            Kind::NeonSign,
            Kind::Tapestry,
            Kind::BulletinBoard,
        ] {
            for style in [Style::Warm, Style::Aero] {
                let mut model = Model::new(style);
                model.furniture(kind, PropState::default(), Mood::Day);
                assert!(!model.parts.is_empty(), "{kind:?} has no geometry");
                for (index, part) in model.parts.iter().enumerate() {
                    let min_z = part.pose.translation.z - part_half_extents(part).z;
                    assert!(
                        min_z >= -0.025,
                        "{kind:?} ({style:?}) part {index} crosses wall plane: min z={min_z}"
                    );
                    assert!(
                        matches!(part.wall, Some(WallMotion::Detail(WallSurface::Back))),
                        "{kind:?} ({style:?}) part {index} must use detail wall motion"
                    );
                }
            }
        }
        for kind in [Kind::StarRug, Kind::YogaMat] {
            for style in [Style::Warm, Style::Aero] {
                let mut model = Model::new(style);
                model.furniture(kind, PropState::default(), Mood::Day);
                assert!(!model.parts.is_empty(), "{kind:?} has no geometry");
                for (index, part) in model.parts.iter().enumerate() {
                    let extents = part_half_extents(part);
                    let bottom = part.pose.translation.y - extents.y;
                    let top = part.pose.translation.y + extents.y;
                    assert!(
                        bottom >= -0.025,
                        "{kind:?} ({style:?}) part {index} sinks below floor: {bottom}"
                    );
                    assert!(
                        top <= 0.22,
                        "{kind:?} ({style:?}) rug/pad is too thick: top={top}"
                    );
                }
            }
        }
        for kind in [Kind::SkyMobile, Kind::DiscoBall] {
            for style in [Style::Warm, Style::Aero] {
                let mut model = Model::new(style);
                model.furniture(kind, PropState::default(), Mood::Day);
                assert!(!model.parts.is_empty(), "{kind:?} has no geometry");
                let ceiling = model
                    .parts
                    .iter()
                    .map(|part| part.pose.translation.y + part_half_extents(part).y)
                    .fold(f32::NEG_INFINITY, f32::max);
                let lowest = model
                    .parts
                    .iter()
                    .map(|part| part.pose.translation.y - part_half_extents(part).y)
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    (1.65..=2.15).contains(&ceiling),
                    "{kind:?} ({style:?}) is not attached near ceiling: top={ceiling}"
                );
                assert!(
                    lowest > 0.2,
                    "{kind:?} ({style:?}) hangs into furniture space: bottom={lowest}"
                );
            }
        }
        let mut menu = Model::new(Style::Warm);
        menu.furniture(Kind::MenuBoard, PropState::default(), Mood::Day);
        let base = menu
            .parts
            .iter()
            .map(|part| part.pose.translation.y - part_half_extents(part).y)
            .fold(f32::INFINITY, f32::min);
        assert!(
            base >= -0.025,
            "MenuBoard base crosses below the floor: y={base}"
        );
    }

    #[test]
    fn all_144_furniture_models_build_multi_part_geometry_in_both_themes() {
        use crate::extension::catalog::Category;
        let kinds: Vec<_> = Category::ALL
            .into_iter()
            .flat_map(Category::items)
            .collect();
        assert_eq!(kinds.len(), 144);
        for style in [Style::Warm, Style::Aero] {
            for kind in kinds.iter().copied() {
                let mut model = Model::new(style);
                model.furniture(kind, PropState::default(), Mood::Day);
                assert!(
                    model.parts.len() > 1,
                    "{kind:?} ({style:?}) should have a detailed multi-part model, got {} parts",
                    model.parts.len()
                );
                assert!(
                    model.parts.iter().all(
                        |part| part.pose.translation.is_finite() && part.pose.scale.is_finite()
                    ),
                    "{kind:?} ({style:?}) has non-finite part transforms"
                );
            }
        }
    }
}
