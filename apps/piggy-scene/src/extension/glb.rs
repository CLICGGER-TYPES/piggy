//! Runtime support for catalog furniture exported as glTF binary scenes.
use super::{
    Game, Style,
    catalog::FurnitureCatalog,
    model::{Prop, Scenery},
};
use bevy::{gltf::GltfAssetLabel, prelude::*};

#[derive(Component)]
pub struct GlbInstance {
    pub prop: Option<usize>,
    pub style: Style,
    /// Set synchronously before the root is queued for despawn. Asset scene
    /// children are attached asynchronously, so this prevents the attach
    /// system from queuing inserts for a hierarchy that is already retiring.
    pub pending_despawn: bool,
}

#[derive(Component)]
pub(crate) struct GlbMesh {
    source: Handle<StandardMaterial>,
    style: Style,
}

fn other_style(style: Style) -> Style {
    match style {
        Style::Warm => Style::Aero,
        Style::Aero => Style::Warm,
    }
}

pub fn spawn(
    commands: &mut Commands,
    asset_server: &AssetServer,
    model: &str,
    pose: Transform,
    prop: Option<usize>,
    style: Style,
    ghost: bool,
) -> Entity {
    let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(model.to_owned()));
    let mut entity = commands.spawn((
        Scenery,
        GlbInstance {
            prop,
            style,
            pending_despawn: false,
        },
        WorldAssetRoot(scene),
        pose,
        Visibility::Inherited,
    ));
    if ghost {
        entity.insert(super::model::Ghost);
    }
    entity.id()
}

fn visit(
    entity: Entity,
    child_nodes: &Query<&Children>,
    meshes: &Query<(&MeshMaterial3d<StandardMaterial>, Option<&GlbMesh>)>,
    out: &mut Vec<(Entity, Handle<StandardMaterial>)>,
) {
    if let Ok((material, marker)) = meshes.get(entity)
        && marker.is_none()
    {
        out.push((entity, material.0.clone()));
    }
    if let Ok(child_list) = child_nodes.get(entity) {
        for child in child_list.iter() {
            visit(child, child_nodes, meshes, out);
        }
    }
}

/// Mark loaded glTF mesh entities as props after the asynchronous scene has
/// materialised. This keeps picking and despawn behaviour identical to the
/// hand-built furniture path.
pub fn attach(
    mut commands: Commands,
    roots: Query<(Entity, &GlbInstance, Option<&Children>)>,
    child_nodes: Query<&Children>,
    meshes: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GlbMesh>)>,
) {
    for (root, instance, children) in &roots {
        if instance.pending_despawn || children.is_none() {
            continue;
        }
        let mut found = Vec::new();
        visit(root, &child_nodes, &meshes, &mut found);
        for (entity, source) in found {
            let mut command = commands.entity(entity);
            command.insert(GlbMesh {
                source,
                // Force one pass after the asynchronous scene materialises.
                style: other_style(instance.style),
            });
            if let Some(prop) = instance.prop {
                command.insert(Prop(prop));
            }
        }
    }
}

/// Retire an asynchronous GLB root only after its scene children exist.
/// Bevy's world-asset queue keeps the parent entity until the asset is ready.
pub fn cleanup_pending(
    mut commands: Commands,
    roots: Query<(Entity, &GlbInstance, Option<&Children>)>,
) {
    for (entity, instance, children) in &roots {
        if instance.pending_despawn && children.is_some() {
            commands.entity(entity).despawn();
        }
    }
}

fn themed(source: &StandardMaterial, style: Style) -> StandardMaterial {
    let mut material = source.clone();
    let mut color = source.base_color.to_linear();
    let scale = match style {
        Style::Warm => [1.04, 0.98, 0.90],
        Style::Aero => [0.88, 1.04, 1.14],
    };
    color.red *= scale[0];
    color.green *= scale[1];
    color.blue *= scale[2];
    material.base_color = Color::LinearRgba(color);
    material
}

/// Give each instance its own theme material without mutating glTF's shared
/// source asset. The source handle stays on the marker for style changes.
pub fn materials(
    game: Res<Game>,
    mut meshes: Query<(&mut MeshMaterial3d<StandardMaterial>, &mut GlbMesh)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (mut handle, mut marker) in &mut meshes {
        if marker.style == game.style {
            continue;
        }
        let Some(source) = materials.get(&marker.source).cloned() else {
            continue;
        };
        handle.0 = materials.add(themed(&source, game.style));
        marker.style = game.style;
    }
}

pub fn model_path<'a>(catalog: &'a FurnitureCatalog, id: &str) -> Option<&'a str> {
    catalog
        .items()
        .iter()
        .find(|entry| entry.id.as_str() == id)
        .map(|entry| entry.model.as_str())
}

/// GLB ghost previews materialise their child meshes asynchronously, long
/// after the ghost root was spawned. Paint every mesh under a ghost root
/// with the shared translucent emerald/coral tint the moment it appears,
/// and refresh it whenever the valid/invalid edge flips. Keeping the style
/// marker aligned stops the theme system from re-colouring ghosts.
#[allow(clippy::too_many_arguments)]
pub fn ghost_tint(
    game: Res<Game>,
    mut lib: ResMut<super::model::Library>,
    roots: Query<&Children, (With<super::model::Ghost>, With<GlbInstance>)>,
    child_nodes: Query<&Children>,
    mut meshes: Query<(&mut MeshMaterial3d<StandardMaterial>, Option<&mut GlbMesh>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let valid = game
        .editor
        .selection
        .is_some_and(|(id, item)| game.allowed(id, item));
    let tint = lib.tint_material(valid, &mut materials, &mut images);
    for root in &roots {
        let mut stack: Vec<Entity> = root.iter().collect();
        while let Some(entity) = stack.pop() {
            if let Ok((mut handle, mut marker)) = meshes.get_mut(entity) {
                if handle.0 != tint {
                    handle.0 = tint.clone();
                }
                if let Some(marker) = marker.as_deref_mut() {
                    marker.style = game.style;
                }
            }
            if let Ok(list) = child_nodes.get(entity) {
                stack.extend(list.iter());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::catalog::Mount;

    #[test]
    fn theme_materials_keep_alpha_and_change_channels() {
        let source = StandardMaterial {
            base_color: Color::linear_rgba(0.5, 0.5, 0.5, 0.7),
            ..default()
        };
        let aero = themed(&source, Style::Aero).base_color.to_linear();
        let warm = themed(&source, Style::Warm).base_color.to_linear();
        assert_eq!(aero.alpha, 0.7);
        assert!(aero.blue > warm.blue);
        assert!(warm.red > aero.red);
    }

    #[test]
    fn catalog_glb_paths_and_mounts_are_preview_safe() {
        let catalog =
            FurnitureCatalog::from_json(include_str!("../../assets/furniture/catalog.json"))
                .expect("bundled furniture catalog must remain loadable");
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut mounts = [false; 4];
        for entry in catalog.items() {
            let kind = catalog
                .kind(entry)
                .expect("catalog ID must fit FurnitureKey");
            let id = kind
                .glb_id()
                .expect("catalog item must resolve to a GLB kind");
            assert_eq!(model_path(&catalog, id), Some(entry.model.as_str()));
            let model = assets.join(&entry.model);
            let thumb = assets.join(&entry.thumb);
            assert!(model.is_file(), "missing GLB: {}", model.display());
            assert!(thumb.is_file(), "missing thumb: {}", thumb.display());
            let bytes = std::fs::read(&model).expect("readable GLB");
            assert_eq!(&bytes[..4], b"glTF", "invalid GLB header: {}", entry.id);
            let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
            assert_eq!(length, bytes.len(), "GLB length mismatch: {}", entry.id);
            let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let gltf: serde_json::Value =
                serde_json::from_slice(&bytes[20..20 + json_len]).expect("GLB JSON chunk");
            assert!(
                gltf.get("buffers")
                    .and_then(serde_json::Value::as_array)
                    .is_none_or(|buffers| buffers.iter().all(|buffer| buffer.get("uri").is_none())),
                "external buffer in {}",
                entry.id
            );
            assert!(
                gltf.get("images")
                    .and_then(serde_json::Value::as_array)
                    .is_none_or(|images| images.iter().all(|image| image.get("uri").is_none())),
                "external image in {}",
                entry.id
            );
            assert!(
                gltf["materials"]
                    .as_array()
                    .is_some_and(|materials| materials.iter().all(|material| {
                        let pbr = &material["pbrMetallicRoughness"];
                        pbr["metallicFactor"].as_f64().unwrap_or(1.0) <= 0.15
                            && (0.62..=0.85)
                                .contains(&pbr["roughnessFactor"].as_f64().unwrap_or(1.0))
                    })),
                "material range in {}",
                entry.id
            );
            mounts[match kind.mount() {
                Mount::Floor => 0,
                Mount::Tabletop => 1,
                Mount::Wall => 2,
                Mount::Ceiling => 3,
            }] = true;
        }
        assert_eq!(mounts, [true; 4]);
    }
}
