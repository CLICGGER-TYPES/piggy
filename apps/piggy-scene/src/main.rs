//! M0.5 scene checkpoint: transparent Bevy window, pig sprite, idle bob,
//! hover response, click bounce, and optional frame-interval report.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::sprite::Text2d;
use bevy::text::{FontSize, FontSource, Justify, TextColor, TextFont, TextLayout};
use bevy::window::{PresentMode, PrimaryWindow, WindowLevel, WindowPosition};
use bevy::winit::WinitSettings;
use piggy_core::dialogue::{Mood, line_for};
use std::time::Instant;

const WINDOW: f32 = 512.0;
const BOUNCE_SECS: f32 = 0.45;

#[derive(Component)]
struct Pig {
    base_y: f32,
}

#[derive(Component, Default)]
struct Bounce {
    remaining: f32,
}

#[derive(Resource)]
struct FrameLog {
    last: Instant,
    deltas: Vec<f32>,
    limit: usize,
}

fn main() {
    let frames = std::env::var("PIGGY_FRAMES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0usize);
    let px = std::env::var("PIGGY_X")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let py = std::env::var("PIGGY_Y")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let present = match std::env::var("PIGGY_PRESENT").as_deref() {
        Ok("immediate") => PresentMode::Immediate,
        Ok("mailbox") => PresentMode::Mailbox,
        _ => PresentMode::Fifo,
    };

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "piggy scene".into(),
                name: Some("piggy-scene".into()),
                resolution: (WINDOW as u32, WINDOW as u32).into(),
                transparent: true,
                decorations: false,
                present_mode: present,
                position: WindowPosition::At(IVec2::new(px, py)),
                window_level: WindowLevel::AlwaysOnTop,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::NONE))
        .insert_resource(WinitSettings::continuous())
        .insert_resource(FrameLog {
            last: Instant::now(),
            deltas: Vec::new(),
            limit: frames,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (animate_pig, report_frames))
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    let mood = match std::env::var("PIGGY_DIALOGUE_MOOD").as_deref() {
        Ok("hungry") => Mood::Hungry,
        Ok("sad") => Mood::Sad,
        Ok("sick") => Mood::Sick,
        Ok("happy") => Mood::Happy,
        _ => Mood::Idle,
    };
    let index = std::env::var("PIGGY_DIALOGUE_INDEX")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let line = line_for(mood, index);
    commands.spawn((
        Sprite::from_color(Color::srgba(0.76, 0.71, 0.62, 0.95), Vec2::new(302.0, 60.0)),
        Transform::from_xyz(0.0, 158.0, 1.0),
    ));
    commands.spawn((
        Sprite::from_color(Color::srgba(1.0, 0.98, 0.91, 0.98), Vec2::new(292.0, 52.0)),
        Transform::from_xyz(0.0, 158.0, 2.0),
    ));
    commands.spawn((
        Text2d::new(line),
        TextFont {
            font: FontSource::Handle(asset_server.load("NotoSansSC-subset.ttf")),
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.47, 0.31, 0.15)),
        TextLayout::justify(Justify::Center),
        Transform::from_xyz(0.0, 156.0, 3.0),
    ));
    commands.spawn((
        Sprite::from_color(Color::srgba(0.15, 0.1, 0.05, 0.16), Vec2::new(190.0, 28.0)),
        Transform::from_xyz(0.0, -118.0, -1.0),
    ));
    commands.spawn((
        Sprite::from_image(asset_server.load("pig.png")),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.35)),
        Pig { base_y: 0.0 },
        Bounce::default(),
    ));
}

fn animate_pig(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut pigs: Query<(&mut Transform, &Pig, &mut Bounce)>,
) {
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    for (mut transform, pig, mut bounce) in &mut pigs {
        let hovered = cursor
            .map(|point| point.distance(Vec2::new(WINDOW / 2.0, WINDOW / 2.0)) < 130.0)
            .unwrap_or(false);
        if hovered && mouse.just_pressed(MouseButton::Left) {
            bounce.remaining = BOUNCE_SECS;
        }

        let mut y = pig.base_y + (time.elapsed_secs() * 2.0).sin() * 3.0;
        let mut scale = if hovered { 1.04 } else { 1.0 };
        if bounce.remaining > 0.0 {
            bounce.remaining = (bounce.remaining - time.delta_secs()).max(0.0);
            let progress = 1.0 - bounce.remaining / BOUNCE_SECS;
            let arc = (progress * std::f32::consts::PI).sin();
            y += arc * 18.0;
            scale += arc * 0.08;
        }
        transform.translation.y = y;
        transform.scale = Vec3::splat(scale);
    }
}

fn report_frames(mut log: ResMut<FrameLog>, mut exit: MessageWriter<AppExit>) {
    if log.limit == 0 {
        return;
    }
    let now = Instant::now();
    let delta = now.duration_since(log.last);
    log.last = now;
    log.deltas.push(delta.as_secs_f32() * 1000.0);
    if log.deltas.len() < log.limit {
        return;
    }
    let mut values = std::mem::take(&mut log.deltas);
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f32| values[((values.len() - 1) as f32 * q) as usize];
    println!(
        "FRAME_MS n={} p50={:.2} p95={:.2} p99={:.2} max={:.2} min={:.2}",
        values.len(),
        p(0.50),
        p(0.95),
        p(0.99),
        values[values.len() - 1],
        values[0]
    );
    exit.write(AppExit::Success);
}
