//! M0.5 scene checkpoint: transparent Bevy window, pig sprite, idle bob,
//! hover response, click bounce, and optional frame-interval report.

use bevy::animation::AnimationPlugin;
use bevy::anti_alias::AntiAliasPlugin;
use bevy::app::AppExit;
use bevy::audio::AudioPlugin;
use bevy::gilrs::GilrsPlugin;
use bevy::gltf::GltfPlugin;
use bevy::pbr::PbrPlugin;
use bevy::post_process::PostProcessPlugin;
use bevy::prelude::*;
use bevy::sprite::Text2d;
use bevy::text::{FontSize, FontSource, Justify, TextColor, TextFont, TextLayout};
use bevy::window::{PresentMode, PrimaryWindow};
use bevy::winit::WinitSettings;
use piggy_core::dialogue::{Mood, event_line, line_for, mood_for};
use piggy_core::event_auth::{PersistentReplayCache, ProcessSigner, Role};
use piggy_core::save::SaveStore;
use piggy_core::scene_actions;
use std::fs;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
mod extension;
mod platform;

const WINDOW: f32 = 512.0;
const BOUNCE_SECS: f32 = 0.45;

static PROCESS_START: OnceLock<Instant> = OnceLock::new();

#[derive(Component)]
struct Pig {
    base_y: f32,
    scale: f32,
    walk: bool,
}

#[derive(Component, Default)]
struct Bounce {
    remaining: f32,
}

#[derive(Component)]
struct DialogueText;

#[derive(Component)]
struct BubblePop {
    elapsed: f32,
    duration: f32,
    base: Vec3,
}

#[derive(Resource)]
struct ActionCooldown {
    last: Option<Instant>,
    window: Duration,
}

fn cooldown_ready(last: Option<Instant>, now: Instant, window: Duration) -> bool {
    last.is_none_or(|last| now.duration_since(last) >= window)
}

impl ActionCooldown {
    fn ready(&self, now: Instant) -> bool {
        cooldown_ready(self.last, now, self.window)
    }

    fn mark(&mut self, now: Instant) {
        self.last = Some(now);
    }
}

#[derive(Resource)]
struct EventAuth {
    signer: Option<ProcessSigner>,
    replay: Option<PersistentReplayCache>,
}

#[derive(Resource)]
struct DialogueState {
    mood: Mood,
    index: usize,
    elapsed: f32,
    cycle_secs: f32,
    pinned: bool,
    poll_elapsed: f32,
    event_line: Option<&'static str>,
    event_remaining: f32,
    event_seq: i64,
    event_poll: f32,
}

fn save_root() -> Option<std::path::PathBuf> {
    if let Some(dir) = std::env::var_os("PIGGY_SAVE_DIR") {
        Some(std::path::PathBuf::from(dir))
    } else if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        Some(std::path::PathBuf::from(dir).join("piggy"))
    } else {
        Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".local/share/piggy"))
    }
}

fn scene_event_from_save(
    replay: &mut Option<PersistentReplayCache>,
) -> Option<(i64, &'static str)> {
    let root = save_root()?;
    let path = root.join("piggy.scene-event.json");
    let value: serde_json::Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let seq = value.get("seq")?.as_i64()?;
    let kind = value.get("kind")?.as_str()?;
    let ts = value.get("ts")?.as_i64()?;
    let nonce = value.get("nonce")?.as_str()?;
    let signature = value.get("sig")?.as_str()?;
    if !piggy_core::event_auth::verify_signature(
        &root,
        Role::Panel,
        seq,
        kind,
        ts,
        nonce,
        signature,
    ) || !replay
        .as_mut()
        .is_some_and(|cache| cache.accept(nonce, ts, now_ms()))
    {
        return None;
    }
    event_line(kind).map(|line| (seq, line))
}

fn mood_from_save() -> Option<Mood> {
    let root = save_root()?;
    let save: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("piggy.save.json")).ok()?).ok()?;
    let pig = save.get("pig")?;
    let satiety = pig
        .get("satiety")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(50) as u8;
    let happiness = pig
        .get("happiness")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(50) as u8;
    let health = pig
        .get("health")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(5) as u8;
    Some(mood_for(satiety, happiness, health))
}

fn desktop_walk_from_save() -> bool {
    let Some(path) = save_root().map(|root| root.join("piggy.save.json")) else {
        return false;
    };
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    let Ok(save) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return false;
    };
    save.get("pig")
        .and_then(|pig| pig.get("desktopWalk"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn scene_scale_from_save() -> Option<f32> {
    let path = save_root()?.join("piggy.save.json");
    let save: serde_json::Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let percent = save.get("pig")?.get("sceneScale")?.as_f64()? as f32;
    Some((percent / 100.0).clamp(0.5, 2.0))
}

fn scale_percent_to_factor(value: &str) -> Option<f32> {
    value
        .parse::<f32>()
        .ok()
        .map(|percent| (percent / 100.0).clamp(0.5, 2.0))
}

fn event_window_ms() -> i64 {
    std::env::var("PIGGY_EVENT_WINDOW_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(60)
        .max(1)
        * 1000
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn panel_alive(root: &std::path::Path) -> bool {
    piggy_core::panel_lock::active_panel_pid(root, now_ms()).is_some()
}

fn scene_click(kind: &str, signer: Option<&ProcessSigner>) {
    let Some(root) = save_root() else {
        return;
    };
    if panel_alive(&root) {
        if let Some(signer) = signer {
            publish_scene_ping(&root, kind, signer);
        }
    } else {
        apply_scene_action(&root, kind);
    }
}

fn apply_scene_action(root: &std::path::Path, kind: &str) {
    let store = SaveStore::new(root);
    let Ok(Some(mut save)) = store.read_native() else {
        return;
    };
    match kind {
        "pet" => {
            scene_actions::pet(&mut save, 10);
        }
        "feed" => {
            if scene_actions::feed_first_food(&mut save).is_none() {
                return;
            }
        }
        _ => return,
    }
    let _ = store.write_native_with_backup(&save, now_ms());
}

fn publish_scene_ping(root: &std::path::Path, kind: &str, signer: &ProcessSigner) {
    let _ = fs::create_dir_all(root);
    let seq = now_ms();
    let ts = seq;
    let nonce = piggy_core::event_auth::new_nonce();
    let signature = signer.sign(seq, kind, ts, &nonce);
    let path = root.join("piggy.scene-ping.json");
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let Ok(bytes) = serde_json::to_vec(&serde_json::json!({
        "seq": seq,
        "kind": kind,
        "ts": ts,
        "nonce": nonce,
        "sig": signature,
    })) else {
        return;
    };
    if fs::write(&temp, bytes).is_ok() {
        let _ = fs::rename(&temp, &path);
    }
}

fn set_dialogue_text(texts: &mut Query<&mut Text2d, With<DialogueText>>, state: &DialogueState) {
    if let Ok(mut text) = texts.single_mut() {
        text.0 = state
            .event_line
            .map(str::to_string)
            .unwrap_or_else(|| line_for(state.mood, state.index).to_string());
    }
}

#[derive(Resource)]
struct FrameLog {
    started: Instant,
    last: Instant,
    warmup_secs: f64,
    run_secs: f64,
    target_hz: f64,
    deltas: Vec<f32>,
    limit: usize,
    path: Option<std::path::PathBuf>,
    startup_logged: bool,
}

fn main() {
    #[cfg(unix)]
    if std::env::args().any(|arg| {
        matches!(
            arg.as_str(),
            "--extension"
                | "--standalone"
                | "--bench"
                | "--bench-seconds"
                | "--screenshot-dir"
                | "--demo-visitors"
        )
    }) {
        if piggy_core::gpu::integrated_requested() {
            piggy_core::gpu::prefer_integrated_vulkan();
        }
        if let Err(error) = extension::run() {
            eprintln!("无法打开 3D 小屋：{error}");
            std::process::exit(1);
        }
        return;
    }
    piggy_core::gpu::prefer_integrated_vulkan();
    let _ = PROCESS_START.set(Instant::now());
    let frames = std::env::var("PIGGY_FRAMES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0usize);
    let frame_seconds = std::env::var("PIGGY_FRAME_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0);
    let frame_warmup = std::env::var("PIGGY_FRAME_WARMUP_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2.0);
    let frame_path = std::env::var("PIGGY_FRAME_LOG").ok().map(Into::into);
    let frame_target_hz = std::env::var("PIGGY_FRAME_TARGET_HZ")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0);
    let px = std::env::var("PIGGY_X")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let py = std::env::var("PIGGY_Y")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let platform = platform::ScenePlatform::detect();
    if !platform.supports_always_on_top() {
        eprintln!(
            "piggy-scene: Wayland compositor controls stacking; always-on-top is unavailable (use XWayland for layered mode)"
        );
    }
    let present = match std::env::var("PIGGY_PRESENT").as_deref() {
        Ok("immediate") => PresentMode::Immediate,
        Ok("mailbox") => PresentMode::Mailbox,
        _ => PresentMode::Fifo,
    };

    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "piggy scene".into(),
                name: Some("piggy-scene".into()),
                resolution: (WINDOW as u32, WINDOW as u32).into(),
                transparent: true,
                composite_alpha_mode: platform.composite_alpha_mode(),
                decorations: false,
                present_mode: present,
                position: platform.window_position(px, py),
                window_level: platform.window_level(),
                ..default()
            }),
            ..default()
        })
        // A transparent 2D sprite/text scene never uses these: dropping the
        // plugins skips their resources, render pipelines and background
        // workers without touching the visible scene.
        .disable::<AudioPlugin>()
        .disable::<GilrsPlugin>()
        .disable::<GltfPlugin>()
        .disable::<AnimationPlugin>()
        .disable::<PbrPlugin>();
    // M4.1 RSS attribution: opt-in measurement switches. Unset means the
    // shipped behaviour above is unchanged.
    macro_rules! maybe_disable {
        ($flag:literal, $ty:ty) => {
            if std::env::var_os($flag).is_some() {
                plugins = plugins.disable::<$ty>();
            }
        };
    }
    maybe_disable!("PIGGY_NO_POST", PostProcessPlugin);
    maybe_disable!("PIGGY_NO_AA", AntiAliasPlugin);

    App::new()
        .add_plugins(plugins)
        .insert_resource(ClearColor(Color::NONE))
        .insert_resource(WinitSettings::continuous())
        .insert_resource(FrameLog {
            started: Instant::now(),
            last: Instant::now(),
            warmup_secs: frame_warmup,
            run_secs: frame_seconds,
            target_hz: frame_target_hz,
            deltas: Vec::new(),
            limit: frames,
            path: frame_path,
            startup_logged: false,
        })
        .insert_resource(EventAuth {
            signer: save_root().and_then(|root| ProcessSigner::start(&root, Role::Scene).ok()),
            replay: save_root().map(|root| {
                PersistentReplayCache::open(
                    root.join("piggy.nonce-ledger-scene.jsonl"),
                    event_window_ms(),
                    now_ms(),
                )
            }),
        })
        .insert_resource(ActionCooldown {
            last: None,
            window: Duration::from_millis(
                std::env::var("PIGGY_ACTION_COOLDOWN_MS")
                    .ok()
                    .and_then(|value| value.parse::<u64>().ok())
                    .unwrap_or(800),
            ),
        })
        .insert_resource(DialogueState {
            mood: match std::env::var("PIGGY_DIALOGUE_MOOD").as_deref() {
                Ok("hungry") => Some(Mood::Hungry),
                Ok("sad") => Some(Mood::Sad),
                Ok("sick") => Some(Mood::Sick),
                Ok("happy") => Some(Mood::Happy),
                Ok("idle") => Some(Mood::Idle),
                _ => None,
            }
            .or_else(mood_from_save)
            .unwrap_or(Mood::Idle),
            index: std::env::var("PIGGY_DIALOGUE_INDEX")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0),
            elapsed: 0.0,
            cycle_secs: std::env::var("PIGGY_DIALOGUE_CYCLE_SECS")
                .ok()
                .and_then(|value| value.parse::<f32>().ok())
                .filter(|value| *value > 0.0)
                .unwrap_or(8.0),
            pinned: std::env::var("PIGGY_DIALOGUE_MOOD").is_ok(),
            poll_elapsed: 0.0,
            event_line: None,
            event_remaining: 0.0,
            event_seq: -1,
            event_poll: 0.0,
        })
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                animate_pig,
                auto_advance_dialogue,
                refresh_dialogue_mood,
                poll_scene_event,
                animate_bubble,
                report_frames,
            ),
        )
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>, dialogue: Res<DialogueState>) {
    commands.spawn(Camera2d);
    let line = line_for(dialogue.mood, dialogue.index);
    let scene_scale = std::env::var("PIGGY_SCENE_SCALE")
        .ok()
        .and_then(|value| scale_percent_to_factor(&value))
        .or_else(scene_scale_from_save)
        .unwrap_or(1.0);
    let bubble_pops = std::env::var("PIGGY_BUBBLE_POP_SECS")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| *value > 0.0)
        .unwrap_or(0.8);
    commands.spawn((
        Sprite {
            image: asset_server.load("bubble.png"),
            color: Color::srgba(0.12, 0.08, 0.04, 0.22),
            ..default()
        },
        Transform::from_xyz(6.0, 164.0, 0.5),
        BubblePop {
            elapsed: 0.0,
            duration: bubble_pops,
            base: Vec3::new(6.0, 164.0, 0.5),
        },
    ));
    commands.spawn((
        Sprite::from_image(asset_server.load("bubble.png")),
        Transform::from_xyz(0.0, 170.0, 1.0),
        BubblePop {
            elapsed: 0.0,
            duration: bubble_pops,
            base: Vec3::new(0.0, 170.0, 1.0),
        },
    ));
    commands.spawn((
        Text2d::new(line),
        DialogueText,
        TextFont {
            font: FontSource::Handle(asset_server.load("NotoSansSC-subset.ttf")),
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.47, 0.31, 0.15)),
        TextLayout::justify(Justify::Center),
        Transform::from_xyz(0.0, 161.0, 2.0),
    ));
    commands.spawn((
        Sprite::from_color(Color::srgba(0.15, 0.1, 0.05, 0.16), Vec2::new(190.0, 28.0)),
        Transform::from_xyz(0.0, -118.0, -1.0),
    ));
    commands.spawn((
        Sprite::from_image(asset_server.load("pig.png")),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.35 * scene_scale)),
        Pig {
            base_y: 0.0,
            scale: scene_scale,
            walk: desktop_walk_from_save(),
        },
        Bounce::default(),
    ));
}

#[allow(clippy::too_many_arguments)]
fn animate_pig(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut pigs: Query<(&mut Transform, &Pig, &mut Bounce)>,
    mut dialogue: ResMut<DialogueState>,
    mut texts: Query<&mut Text2d, With<DialogueText>>,
    mut bubbles: Query<&mut BubblePop>,
    mut cooldown: ResMut<ActionCooldown>,
    auth: Res<EventAuth>,
) {
    let cursor = windows.single().ok().and_then(Window::cursor_position);
    for (mut transform, pig, mut bounce) in &mut pigs {
        let hovered = cursor
            .map(|point| point.distance(Vec2::new(WINDOW / 2.0, WINDOW / 2.0)) < 130.0)
            .unwrap_or(false);
        let now = Instant::now();
        let left = mouse.just_pressed(MouseButton::Left);
        let right = mouse.just_pressed(MouseButton::Right);
        if hovered && (left || right) && cooldown.ready(now) {
            cooldown.mark(now);
            bounce.remaining = BOUNCE_SECS;
            if right {
                scene_click("feed", auth.signer.as_ref());
            } else {
                scene_click("pet", auth.signer.as_ref());
                dialogue.index = dialogue.index.wrapping_add(1);
                dialogue.elapsed = 0.0;
                set_dialogue_text(&mut texts, &dialogue);
                reset_bubble_anims(&mut bubbles);
            }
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
        transform.translation.x = if pig.walk {
            (time.elapsed_secs() * 0.45).sin() * 46.0
        } else {
            0.0
        };
        transform.scale = Vec3::splat(1.35 * pig.scale * scale);
    }
}

fn reset_bubble_anims(bubbles: &mut Query<&mut BubblePop>) {
    for mut pop in bubbles {
        pop.elapsed = 0.0;
    }
}

fn animate_bubble(time: Res<Time>, mut bubbles: Query<(&mut Transform, &mut BubblePop)>) {
    let bob = (time.elapsed_secs() * 1.8).sin() * 2.0;
    for (mut transform, mut pop) in &mut bubbles {
        pop.elapsed += time.delta_secs();
        let progress = (pop.elapsed / pop.duration).min(1.0);
        let eased = 1.0 - (1.0 - progress).powi(3);
        transform.translation = Vec3::new(pop.base.x, pop.base.y + bob, pop.base.z);
        transform.scale = Vec3::splat(0.65 + 0.35 * eased);
    }
}

fn poll_scene_event(
    time: Res<Time>,
    mut auth: ResMut<EventAuth>,
    mut dialogue: ResMut<DialogueState>,
    mut texts: Query<&mut Text2d, With<DialogueText>>,
    mut bubbles: Query<&mut BubblePop>,
) {
    dialogue.event_poll += time.delta_secs();
    if dialogue.event_poll < 0.8 {
        return;
    }
    dialogue.event_poll = 0.0;
    let Some((seq, line)) = scene_event_from_save(&mut auth.replay) else {
        return;
    };
    if seq == dialogue.event_seq {
        return;
    }
    dialogue.event_seq = seq;
    dialogue.event_line = Some(line);
    dialogue.event_remaining = 5.0;
    dialogue.elapsed = 0.0;
    set_dialogue_text(&mut texts, &dialogue);
    reset_bubble_anims(&mut bubbles);
}

fn refresh_dialogue_mood(
    time: Res<Time>,
    mut dialogue: ResMut<DialogueState>,
    mut texts: Query<&mut Text2d, With<DialogueText>>,
    mut bubbles: Query<&mut BubblePop>,
    mut pigs: Query<&mut Pig>,
) {
    dialogue.poll_elapsed += time.delta_secs();
    if dialogue.poll_elapsed < 5.0 {
        return;
    }
    dialogue.poll_elapsed = 0.0;
    if std::env::var_os("PIGGY_SCENE_SCALE").is_none()
        && let Some(scale) = scene_scale_from_save()
    {
        for mut pig in &mut pigs {
            pig.scale = scale;
        }
    }
    if dialogue.pinned {
        return;
    }
    if let Some(mood) = mood_from_save()
        && mood != dialogue.mood
    {
        dialogue.mood = mood;
        dialogue.index = 0;
        dialogue.elapsed = 0.0;
        set_dialogue_text(&mut texts, &dialogue);
        reset_bubble_anims(&mut bubbles);
    }
}

fn auto_advance_dialogue(
    time: Res<Time>,
    mut dialogue: ResMut<DialogueState>,
    mut texts: Query<&mut Text2d, With<DialogueText>>,
    mut bubbles: Query<&mut BubblePop>,
) {
    if dialogue.event_line.is_some() {
        dialogue.event_remaining -= time.delta_secs();
        if dialogue.event_remaining <= 0.0 {
            dialogue.event_line = None;
            dialogue.elapsed = 0.0;
            set_dialogue_text(&mut texts, &dialogue);
            reset_bubble_anims(&mut bubbles);
        }
        return;
    }
    dialogue.elapsed += time.delta_secs();
    if dialogue.elapsed >= dialogue.cycle_secs {
        dialogue.elapsed = 0.0;
        dialogue.index = dialogue.index.wrapping_add(1);
        set_dialogue_text(&mut texts, &dialogue);
        reset_bubble_anims(&mut bubbles);
    }
}

fn report_frames(mut log: ResMut<FrameLog>, mut exit: MessageWriter<AppExit>) {
    if !log.startup_logged
        && let Ok(path) = std::env::var("PIGGY_STARTUP_LOG")
    {
        log.startup_logged = true;
        let start = PROCESS_START.get().copied().unwrap_or_else(Instant::now);
        let millis = start.elapsed().as_secs_f64() * 1000.0;
        let _ = std::fs::write(path, format!("{millis:.3}\n"));
        println!("SCENE_STARTUP_MS {millis:.3}");
        exit.write(AppExit::Success);
        return;
    }
    if log.limit == 0 && log.run_secs <= 0.0 {
        return;
    }
    if log.target_hz > 0.0 {
        let period = Duration::from_secs_f64(1.0 / log.target_hz);
        let since_last = Instant::now().duration_since(log.last);
        if since_last < period {
            std::thread::sleep(period - since_last);
        }
    }
    let now = Instant::now();
    let elapsed = now.duration_since(log.started).as_secs_f64();
    let delta = now.duration_since(log.last);
    log.last = now;
    if elapsed >= log.warmup_secs {
        log.deltas.push(delta.as_secs_f32() * 1000.0);
    }
    let enough_frames = log.limit > 0 && log.deltas.len() >= log.limit;
    let enough_time = log.limit == 0 && elapsed >= log.warmup_secs + log.run_secs.max(0.0);
    if !enough_frames && !enough_time {
        return;
    }
    let mut values = std::mem::take(&mut log.deltas);
    if let Some(path) = &log.path {
        let mut out = String::from("index,frame_ms,elapsed_ms\n");
        let mut total = 0.0f32;
        for (index, value) in values.iter().enumerate() {
            total += *value;
            out.push_str(&format!("{index},{value:.4},{total:.4}\n"));
        }
        let _ = std::fs::write(path, out);
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f32| values[((values.len() - 1) as f32 * q) as usize];
    println!(
        "SCENE_FRAME_MS n={} p50={:.2} p95={:.2} p99={:.2} max={:.2} min={:.2}",
        values.len(),
        p(0.50),
        p(0.95),
        p(0.99),
        values[values.len() - 1],
        values[0]
    );
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::{cooldown_ready, scale_percent_to_factor};
    use std::time::{Duration, Instant};

    #[test]
    fn cooldown_blocks_rapid_actions() {
        let start = Instant::now();
        let window = Duration::from_millis(800);
        assert!(cooldown_ready(None, start, window));
        assert!(!cooldown_ready(
            Some(start),
            start + Duration::from_millis(500),
            window
        ));
        assert!(cooldown_ready(
            Some(start),
            start + Duration::from_millis(900),
            window
        ));
    }

    #[test]
    fn scene_scale_is_clamped() {
        assert_eq!(scale_percent_to_factor("130"), Some(1.3));
        assert_eq!(scale_percent_to_factor("10"), Some(0.5));
        assert_eq!(scale_percent_to_factor("300"), Some(2.0));
        assert_eq!(scale_percent_to_factor("nope"), None);
    }
}
