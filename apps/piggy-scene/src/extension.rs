//! Read-only 3D preview. The inherited Unix socket is the sole state source.

use bevy::prelude::*;
use bevy::text::{Font, FontSize, FontSource};
use piggy_core::extension_ipc::{Message, Peer, Role, Snapshot};
use std::io;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::time::Instant;

#[derive(Resource)]
struct Connection(Peer);

#[derive(Resource, Default)]
struct PreviewState(Option<Snapshot>);

#[derive(Component)]
struct Pig;

#[derive(Component)]
struct Readout;

#[derive(Resource)]
struct Coat(Handle<StandardMaterial>);

pub(crate) fn run() -> io::Result<()> {
    // The host inherits a socket as stdin. A manual launch with a terminal or
    // pipe fails the peer-address check before opening a window.
    let stdin = io::stdin().as_fd().try_clone_to_owned()?;
    let stream = UnixStream::from(stdin);
    stream.peer_addr()?;
    let mut peer = Peer::new(stream, Role::Extension, Instant::now())?;
    peer.poll(Instant::now())?;

    let exit = App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "小猪的 3D 小屋".into(),
                        name: Some("piggy-3d".into()),
                        resolution: (680, 500).into(),
                        ..default()
                    }),
                    ..default()
                })
                .disable::<super::AudioPlugin>()
                .disable::<super::GilrsPlugin>()
                .disable::<super::AnimationPlugin>(),
        )
        .insert_resource(ClearColor(Color::srgb_u8(243, 226, 198)))
        .insert_resource(Connection(peer))
        .init_resource::<PreviewState>()
        .add_systems(Startup, setup)
        .add_systems(Update, (receive, refresh, animate).chain())
        .run();
    if exit.is_error() {
        Err(io::Error::other("3D preview exited with an error"))
    } else {
        Ok(())
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    commands.spawn((
        Camera3d::default(),
        AmbientLight {
            brightness: 170.,
            ..default()
        },
        Transform::from_xyz(4.1, 3.4, 7.4).looking_at(Vec3::new(0., 0.85, 0.), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3., 8., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let sphere = meshes.add(Sphere::new(1.).mesh().uv(32, 18));
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let cylinder = meshes.add(Cylinder::new(1., 1.).mesh().resolution(48));
    let coat = materials.add(Color::srgb_u8(246, 173, 157));
    let snout = materials.add(Color::srgb_u8(243, 135, 141));
    let eyes = materials.add(Color::srgb_u8(80, 50, 57));
    let floor = materials.add(Color::srgb_u8(234, 186, 132));
    let rug = materials.add(Color::srgb_u8(149, 183, 146));
    let wall = materials.add(Color::srgb_u8(252, 233, 202));
    let planter = materials.add(Color::srgb_u8(185, 123, 92));
    let leaf = materials.add(Color::srgb_u8(105, 145, 100));

    let mut room = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, pos, scale| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos).with_scale(scale),
        ));
    };
    room(
        &cube,
        &floor,
        Vec3::new(0., -0.13, 0.),
        Vec3::new(6., 0.25, 5.),
    );
    room(
        &cylinder,
        &rug,
        Vec3::new(0., 0.012, 0.15),
        Vec3::new(2.15, 0.04, 1.58),
    );
    room(
        &cube,
        &wall,
        Vec3::new(0., 1.42, -2.44),
        Vec3::new(6., 2.85, 0.14),
    );
    room(
        &cube,
        &wall,
        Vec3::new(-2.94, 1.42, 0.),
        Vec3::new(0.14, 2.85, 5.),
    );
    room(
        &cube,
        &floor,
        Vec3::new(0., 0.12, -2.34),
        Vec3::new(6., 0.24, 0.08),
    );
    room(
        &cylinder,
        &planter,
        Vec3::new(2.05, 0.24, -1.44),
        Vec3::new(0.28, 0.48, 0.28),
    );
    for (x, y, z) in [
        (1.91, 0.62, -1.44),
        (2.16, 0.66, -1.40),
        (2.02, 0.89, -1.46),
    ] {
        room(
            &sphere,
            &leaf,
            Vec3::new(x, y, z),
            Vec3::new(0.17, 0.29, 0.14),
        );
    }

    commands
        .spawn((
            Pig,
            Visibility::Inherited,
            Transform::from_xyz(0., 0.04, 0.),
        ))
        .with_children(|parent| {
            let mut part = |mat: &Handle<StandardMaterial>, pos, scale, roll| {
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(pos)
                        .with_scale(scale)
                        .with_rotation(Quat::from_rotation_z(roll)),
                ));
            };
            part(
                &coat,
                Vec3::new(0., 0.69, -0.27),
                Vec3::new(0.86, 0.64, 0.85),
                0.,
            );
            part(
                &coat,
                Vec3::new(0., 0.9, 0.48),
                Vec3::new(0.68, 0.58, 0.61),
                0.,
            );
            part(
                &snout,
                Vec3::new(0., 0.79, 1.01),
                Vec3::new(0.32, 0.21, 0.20),
                0.,
            );
            for side in [-1., 1.] {
                part(
                    &coat,
                    Vec3::new(side * 0.48, 1.41, 0.44),
                    Vec3::new(0.18, 0.32, 0.12),
                    -side * 0.38,
                );
                part(
                    &eyes,
                    Vec3::new(side * 0.31, 1.05, 1.005),
                    Vec3::new(0.051, 0.073, 0.034),
                    0.,
                );
                part(
                    &eyes,
                    Vec3::new(side * 0.09, 0.81, 1.19),
                    Vec3::new(0.035, 0.043, 0.018),
                    0.,
                );
                for z in [-0.73, 0.26] {
                    part(
                        &coat,
                        Vec3::new(side * 0.48, 0.25, z),
                        Vec3::new(0.20, 0.25, 0.21),
                        0.,
                    );
                }
            }
        });
    commands.insert_resource(Coat(coat));

    let fallback_font = fonts.add(Font::from_bytes(
        include_bytes!("../assets/NotoSansSC-subset.ttf").to_vec(),
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                bottom: px(22),
                right: px(22),
                min_height: px(52),
                padding: UiRect::axes(px(16), px(12)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb_u8(255, 249, 229)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Readout,
                Text::new("小猪正在进屋…"),
                TextFont {
                    font: FontSource::list([
                        FontSource::families("'Noto Sans CJK SC', 'Microsoft YaHei', sans-serif"),
                        FontSource::Handle(fallback_font),
                    ]),
                    font_size: FontSize::Px(17.),
                    ..default()
                },
                TextColor(Color::srgb_u8(112, 77, 51)),
            ));
        });
}

fn receive(
    mut link: ResMut<Connection>,
    mut state: ResMut<PreviewState>,
    mut exit: MessageWriter<AppExit>,
) {
    match link.0.poll(Instant::now()) {
        Ok(messages) => {
            for message in messages {
                match message {
                    Message::Snapshot(snapshot) => state.0 = Some(snapshot),
                    Message::Shutdown => {
                        exit.write(AppExit::Success);
                        break;
                    }
                    _ => {}
                }
            }
        }
        Err(error) => {
            if error.kind() != io::ErrorKind::UnexpectedEof {
                eprintln!("3D 预览连接结束：{error}");
            }
            exit.write(AppExit::Success);
        }
    }
}

fn refresh(
    state: Res<PreviewState>,
    coat: Res<Coat>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut text: Query<&mut Text, With<Readout>>,
) {
    if !state.is_changed() {
        return;
    }
    let Some(snapshot) = &state.0 else {
        return;
    };
    let (r, g, b) = coat_color(&snapshot.skin);
    if let Some(mut material) = materials.get_mut(&coat.0) {
        material.base_color = Color::srgb_u8(r, g, b);
    }
    let label = piggy_core::dex_catalog::SKINS
        .iter()
        .find(|skin| skin.key == snapshot.skin)
        .map_or(
            if snapshot.skin == "default" {
                "默认小猪"
            } else {
                "自选皮肤"
            },
            |skin| skin.label,
        );
    if let Ok(mut text) = text.single_mut() {
        text.0 = format!(
            "{}   ·   {}   ·   心情 {}%   ·   饱食 {}%",
            snapshot.name, label, snapshot.happiness, snapshot.satiety
        );
    }
}

fn coat_color(key: &str) -> (u8, u8, u8) {
    match key {
        "mint" => (156, 210, 173),
        "chef" => (239, 212, 178),
        "astronaut" => (201, 211, 235),
        "detective" => (201, 162, 128),
        "angel" => (253, 222, 213),
        "pirate" => (208, 143, 149),
        "wizard" => (195, 160, 218),
        "postman" => (235, 171, 123),
        "gardener" => (192, 202, 150),
        "raincoat" => (246, 215, 118),
        "painter" => (162, 211, 217),
        "firefighter" => (233, 143, 120),
        "musician" => (216, 167, 213),
        _ => (246, 173, 157),
    }
}

fn animate(time: Res<Time>, state: Res<PreviewState>, mut pig: Query<&mut Transform, With<Pig>>) {
    let Some(snapshot) = &state.0 else {
        return;
    };
    if let Ok(mut transform) = pig.single_mut() {
        let t = time.elapsed_secs();
        let energy = f32::from(snapshot.happiness) / 100.;
        transform.rotation = Quat::from_rotation_y((t * 0.72).sin() * 0.28);
        transform.translation.y = 0.04 + (t * 2.8).sin().max(0.) * energy * 0.10;
        transform.scale.y = 1.0 + (t * 2.).cos() * 0.018;
    }
}
