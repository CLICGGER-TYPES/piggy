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
        GlbInstance { prop, style },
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
        if children.is_none() {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
