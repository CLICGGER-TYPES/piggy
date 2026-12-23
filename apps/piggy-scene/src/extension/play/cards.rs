//! Card materials for the current roster. A costume owns only two GPU handles,
//! released with its entity rather than retained in the classic skin library.
use super::*;
use crate::extension::{
    model::{Decal, Library},
    surface::Pattern,
};
use bevy::light::NotShadowCaster;
use piggy_core::wardrobe::WardrobeSlot;
use std::collections::BTreeMap;

impl Card {
    // Cache the bottom opaque pixel of each column. Transparent padding and
    // the lowest foot differ between skins, and the nap tilts the billboard.
    fn from_image(index: usize, image: &Image) -> Self {
        let size = vec2(image.width() as f32, image.height() as f32);
        let edge = (0..image.width())
            .filter_map(|x| {
                let y = (0..image.height()).rev().find(|&y| {
                    image
                        .get_color_at(x, y)
                        .is_ok_and(|color| color.alpha() >= 0.5)
                })?;
                Some(vec2(x as f32 + 0.5, y as f32 + 1.) / size - Vec2::splat(0.5))
            })
            .collect();
        Self(index, edge)
    }

    pub(super) fn nap_lift(&self, width: f32, height: f32, tilt: f32) -> f32 {
        // Image Y points down. Project onto world -Y after scale and tilt.
        let (sin, cos) = tilt.sin_cos();
        let down = vec2(-width * sin, height * cos);
        self.1.iter().map(|p| p.dot(down)).fold(0., f32::max) + 0.012
    }
}

pub struct CastKey {
    style: Style,
    skins: Vec<String>,
    slots: BTreeMap<WardrobeSlot, String>,
    root: Option<String>,
}

impl CastKey {
    fn matches(&self, game: &Game) -> bool {
        self.style == game.style
            && self.slots == game.snapshot.wardrobe
            && self.root == game.snapshot.save_dir
            && self
                .skins
                .iter()
                .eq(game.actors.iter().map(|actor| &actor.skin))
    }
}

#[derive(Component)]
pub struct Frames {
    idle: Handle<StandardMaterial>,
    closed: Handle<StandardMaterial>,
}

pub fn blink(time: Res<Time>, mut cards: Query<(&Frames, &mut MeshMaterial3d<StandardMaterial>)>) {
    let closing = time.elapsed_secs().rem_euclid(4.0) > 3.86;
    for (frames, mut card) in &mut cards {
        let next = if closing {
            &frames.closed
        } else {
            &frames.idle
        };
        if &card.0 != next {
            card.0 = next.clone();
        }
    }
}

type OldCards = Or<(With<Card>, With<Shadow>, With<Ripple>)>;
#[allow(clippy::too_many_arguments)]
pub fn cast(
    mut c: Commands,
    game: Res<Game>,
    mut previous: Local<Option<CastKey>>,
    old: Query<Entity, OldCards>,
    mut lib: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if previous.as_ref().is_some_and(|key| key.matches(&game)) {
        return;
    }
    for e in &old {
        c.entity(e).despawn();
    }
    *previous = Some(CastKey {
        style: game.style,
        skins: game.actors.iter().map(|a| a.skin.clone()).collect(),
        slots: game.snapshot.wardrobe.clone(),
        root: game.snapshot.save_dir.clone(),
    });
    let quad = meshes.add(Rectangle::new(1., 1.));
    let shade = lib.material(
        Decal(0x481d2b, Pattern::Shadow, 162),
        &mut mats,
        &mut images,
    );
    let aero = game.style == Style::Aero;
    for (i, actor) in game.actors.iter().enumerate() {
        let pair = if i == 0 && !game.snapshot.wardrobe.is_empty() {
            costume(&game.snapshot, &mut images, &mut mats, aero)
        } else {
            None
        };
        let material = match &pair {
            Some(pair) => pair.idle.clone(),
            None if i == 0 && !game.snapshot.wardrobe.is_empty() => {
                lib.card_material("default", &mut images, &mut mats, aero)
            }
            None => lib.card_material(&actor.skin, &mut images, &mut mats, aero),
        };
        let sprite = mats
            .get(&material)
            .and_then(|mat| mat.base_color_texture.as_ref())
            .and_then(|handle| images.get(handle))
            .expect("pig cards must have a texture");
        let mut entity = c.spawn((
            Card::from_image(i, sprite),
            Mesh3d(quad.clone()),
            MeshMaterial3d(material),
            Transform::default(),
        ));
        if let Some(pair) = pair {
            entity.insert(pair);
        }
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

fn costume(
    snapshot: &Snapshot,
    images: &mut Assets<Image>,
    mats: &mut Assets<StandardMaterial>,
    aero: bool,
) -> Option<Frames> {
    use piggy_core::wardrobe::{WardrobeComposer, load_wardrobe_catalog};
    use std::path::Path;
    let root = Path::new(snapshot.save_dir.as_deref().unwrap_or_default());
    let catalog = load_wardrobe_catalog(root);
    let composer = WardrobeComposer::new(2);
    let mut frame = |blink| {
        let bytes = composer.compose(&catalog, &snapshot.wardrobe, blink)?;
        Some(mats.add(skins::from_png("", &bytes, images, aero)?))
    };
    Some(Frames {
        idle: frame(false)?,
        closed: frame(true)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_visitors_match_the_hosts_layered_idle_frame() {
        let catalog = piggy_core::wardrobe::load_official_wardrobe_catalog();
        let mut images = Assets::default();
        let mut mats = Assets::default();
        for skin in [
            "mint",
            "chef",
            "astronaut",
            "detective",
            "angel",
            "pirate",
            "wizard",
        ] {
            let wardrobe = if skin == "mint" {
                [(WardrobeSlot::Base, skin.into())].into()
            } else {
                catalog
                    .presets
                    .iter()
                    .find(|p| p.id == skin)
                    .unwrap()
                    .slots
                    .clone()
            };
            let snapshot = Snapshot {
                wardrobe,
                ..default()
            };
            let host = costume(&snapshot, &mut images, &mut mats, false).unwrap();
            let visitor = skins::card(skin, &mut images, false);
            let pixels = |mat: &StandardMaterial| {
                let image = images
                    .get(mat.base_color_texture.as_ref().unwrap())
                    .unwrap();
                assert_eq!((image.width(), image.height()), (256, 256), "{skin}");
                image.data.as_ref().unwrap()
            };
            let idle = pixels(mats.get(&host.idle).unwrap());
            assert!(pixels(&visitor) == idle, "wrong visitor layers for {skin}");
            assert!(
                pixels(mats.get(&host.closed).unwrap()) != idle,
                "no blink for {skin}"
            );
        }
    }

    #[test]
    fn napping_sprite_clears_the_mattress_through_tilt_and_breathing() {
        let mut images = Assets::default();
        for skin in ["default", "devil", "chef"] {
            let material = skins::card(skin, &mut images, false);
            let image = images
                .get(material.base_color_texture.unwrap().id())
                .unwrap();
            let card = Card::from_image(0, image);
            let mut pixels = Vec::new();
            for x in 0..image.width() {
                for y in 0..image.height() {
                    if image.get_color_at(x, y).unwrap().alpha() >= 0.5 {
                        pixels.push(vec3(
                            (x as f32 + 0.5) / image.width() as f32 - 0.5,
                            0.5 - (y as f32 + 0.5) / image.height() as f32,
                            0.,
                        ));
                    }
                }
            }
            for width in [-1.46, 1.46] {
                for (tilt, breath) in [(0.352, 0.98), (0.408, 1.02)] {
                    let scale = vec3(width / breath, 1.46 * 0.74 * breath, 1.);
                    let lift = card.nap_lift(scale.x, scale.y, tilt);
                    let rotation = Quat::from_rotation_z(tilt);
                    let bottom = pixels
                        .iter()
                        .map(|&point| (rotation * (scale * point)).y + lift)
                        .fold(f32::INFINITY, f32::min);
                    assert!((0.01..0.02).contains(&bottom), "{skin}: {bottom}");
                }
            }
        }
    }

    #[test]
    fn changing_slots_invalidates_host_card_and_both_frames_load() {
        let mut game = Game::default();
        game.sync(Snapshot {
            name: "桃子".into(),
            skin: "default".into(),
            wardrobe: [(WardrobeSlot::Base, "peach".into())].into(),
            ..default()
        });
        let old = CastKey {
            style: game.style,
            skins: game.actors.iter().map(|a| a.skin.clone()).collect(),
            slots: game.snapshot.wardrobe.clone(),
            root: None,
        };
        assert!(old.matches(&game));
        game.snapshot
            .wardrobe
            .insert(WardrobeSlot::Head, "beret".into());
        assert!(!old.matches(&game));
        let mut images = Assets::default();
        let mut mats = Assets::default();
        let pair = costume(&game.snapshot, &mut images, &mut mats, false).unwrap();
        let pixels = |handle| {
            let image = mats
                .get(handle)
                .unwrap()
                .base_color_texture
                .as_ref()
                .unwrap();
            let image = images.get(image).unwrap();
            assert_eq!((image.width(), image.height()), (256, 256));
            image.data.as_ref().unwrap()
        };
        assert_ne!(pixels(pair.idle.id()), pixels(pair.closed.id()));
        game.snapshot
            .wardrobe
            .insert(WardrobeSlot::Base, "missing".into());
        assert!(costume(&game.snapshot, &mut images, &mut mats, false).is_none());
    }
}
