use bevy::app::AppExit;
use bevy::winit::WinitSettings;
use bevy::prelude::*;
use std::time::{Duration, Instant};

fn main() {
    let px = std::env::var("PIGGY_X").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let py = std::env::var("PIGGY_Y").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let present = match std::env::var("PIGGY_PRESENT").as_deref() {
        Ok("immediate") => bevy::window::PresentMode::Immediate,
        Ok("mailbox") => bevy::window::PresentMode::Mailbox,
        _ => bevy::window::PresentMode::Fifo,
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "piggy bevy spike".into(),
                name: Some("piggy-bevy".into()),
                resolution: (512, 512).into(),
                transparent: true,
                decorations: false,
                present_mode: present,
                position: WindowPosition::At(IVec2::new(px, py)),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(WinitSettings::continuous())
        .insert_resource(FrameLog { last: Instant::now(), deltas: Vec::new() })
        .add_systems(Startup, setup)
        .add_systems(Update, log_frames)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_image(asset_server.load("pig.png")),
        Transform::from_scale(Vec3::splat(2.0)),
    ));
}


#[derive(Resource)]
struct FrameLog {
    last: Instant,
    deltas: Vec<f32>,
}

fn log_frames(mut log: ResMut<FrameLog>, mut exit: MessageWriter<AppExit>) {
    let now = Instant::now();
    let dt = now.duration_since(log.last);
    log.last = now;
    if dt >= Duration::from_millis(4) {
        log.deltas.push(dt.as_secs_f32() * 1000.0);
    }
    if log.deltas.len() < 600 {
        return;
    }
    let mut values = log.deltas.clone();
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
