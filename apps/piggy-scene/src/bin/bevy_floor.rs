//! M4.1 RSS attribution: minimal Bevy 2D window with the same plugin set as
//! `piggy-scene` but no sprites, text, assets, or gameplay systems.
//!
//! This binary is a measurement tool, not part of the release package.

use bevy::animation::AnimationPlugin;
use bevy::app::AppExit;
use bevy::audio::AudioPlugin;
use bevy::gilrs::GilrsPlugin;
use bevy::gltf::GltfPlugin;
use bevy::pbr::PbrPlugin;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowLevel, WindowPlugin, WindowPosition};
use bevy::winit::WinitSettings;

const WINDOW: f32 = 512.0;

#[derive(Resource)]
struct FloorTimer(f32);

fn main() {
    piggy_core::gpu::prefer_integrated_vulkan();
    let seconds = std::env::var("PIGGY_FLOOR_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    let present = match std::env::var("PIGGY_PRESENT").as_deref() {
        Ok("immediate") => PresentMode::Immediate,
        Ok("mailbox") => PresentMode::Mailbox,
        _ => PresentMode::Fifo,
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "piggy bevy floor".into(),
                        name: Some("piggy-bevy-floor".into()),
                        resolution: (WINDOW as u32, WINDOW as u32).into(),
                        transparent: true,
                        decorations: false,
                        present_mode: present,
                        position: WindowPosition::At(IVec2::new(200, 150)),
                        window_level: WindowLevel::AlwaysOnTop,
                        ..default()
                    }),
                    ..default()
                })
                .disable::<AudioPlugin>()
                .disable::<GilrsPlugin>()
                .disable::<GltfPlugin>()
                .disable::<AnimationPlugin>()
                .disable::<PbrPlugin>(),
        )
        .insert_resource(ClearColor(Color::NONE))
        .insert_resource(WinitSettings::continuous())
        .insert_resource(FloorTimer(seconds))
        .add_systems(Startup, setup)
        .add_systems(Update, exit_after)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn exit_after(time: Res<Time>, timer: Res<FloorTimer>, mut exit: MessageWriter<AppExit>) {
    if timer.0 > 0.0 && time.elapsed_secs() >= timer.0 {
        exit.write(AppExit::Success);
    }
}
