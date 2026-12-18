//! Wall-clock intervals between rendered app updates, including presentation
//! back-pressure. Never use the virtual clock used by scripted screenshots.
use super::*;
use std::time::Duration;

#[derive(bevy::ecs::system::SystemParam)]
struct BenchAssets<'w> {
    meshes: Res<'w, Assets<Mesh>>,
    materials: Res<'w, Assets<StandardMaterial>>,
    images: Res<'w, Assets<Image>>,
}

#[derive(Resource)]
struct Benchmark {
    duration: Duration,
    start: Option<Instant>,
    previous: Option<Instant>,
    intervals: Vec<Duration>,
}

pub(super) fn configure(app: &mut App, args: &[std::ffi::OsString]) -> io::Result<()> {
    if let Some(i) = args.iter().position(|s| s == "--bench-room-cycles") {
        let cycles = args
            .get(i + 1)
            .and_then(|s| s.to_str()?.parse::<u32>().ok())
            .filter(|s| (1..=100).contains(s))
            .ok_or_else(|| io::Error::other("expected --bench-room-cycles 1..100"))?;
        if args
            .iter()
            .any(|s| s == "--extension" || s == "--screenshot-dir")
        {
            return Err(io::Error::other(
                "room-cycle benchmark requires standalone mode without screenshots",
            ));
        }
        app.insert_resource(RoomCycle {
            remaining: cycles,
            room: 0,
            frames: 0,
            samples: 0,
        })
        .add_systems(Last, cycle_rooms);
        return Ok(());
    }
    let seconds = if let Some(i) = args.iter().position(|s| s == "--bench-seconds") {
        args.get(i + 1)
            .and_then(|s| s.to_str()?.parse::<u32>().ok())
            .filter(|s| (1..=3600).contains(s))
            .ok_or_else(|| io::Error::other("expected --bench-seconds 1..3600"))?
    } else if args.iter().any(|s| s == "--bench") {
        10
    } else {
        return Ok(());
    };
    if args
        .iter()
        .any(|s| s == "--screenshot-dir" || s == "--extension")
    {
        return Err(io::Error::other(
            "benchmark requires standalone mode without screenshots",
        ));
    }
    app.insert_resource(Benchmark {
        duration: Duration::from_secs(seconds as u64),
        start: None,
        previous: None,
        intervals: Vec::with_capacity(240 * seconds as usize),
    })
    .add_systems(Last, measure);
    Ok(())
}

/// Opt-in leak check: hold each of the five home rooms for 30 rendered frames,
/// then report live ECS entities and process RSS before switching onward.
#[derive(Resource)]
struct RoomCycle {
    remaining: u32,
    room: usize,
    frames: u32,
    samples: u32,
}

fn cycle_rooms(
    mut cycle: ResMut<RoomCycle>,
    mut game: ResMut<Game>,
    entities: Query<Entity>,
    assets: BenchAssets<'_>,
    fonts: Res<bevy::text::FontAtlasSet>,
    library: Res<super::model::Library>,
    mut exit: MessageWriter<AppExit>,
) {
    let BenchAssets {
        meshes,
        materials,
        images,
    } = assets;
    const ROOMS: [SceneId; 5] = [
        SceneId::ParlorOne,
        SceneId::ParlorTwo,
        SceneId::ParlorThree,
        SceneId::Upstairs,
        SceneId::Basement,
    ];
    if cycle.frames == 0 {
        game.switch(ROOMS[cycle.room]);
        cycle.frames = 1;
        return;
    }
    cycle.frames += 1;
    if cycle.frames < 30 {
        return;
    }
    cycle.frames = 0;
    let scene = ROOMS[cycle.room];
    let rss_kib = resident_kib().unwrap_or(0);
    let (cached_meshes, cached_materials, cached_images, cached_cards) =
        library.cached_asset_counts();
    let font_atlases: usize = fonts.values().map(Vec::len).sum();
    let font_bytes = fonts.total_bytes(&images);
    let mut font_keys: Vec<(u32, u32)> = fonts
        .keys()
        .map(|key| (key.id, key.font_size_bits))
        .collect();
    font_keys.sort_unstable();
    info!(
        "room-cycle cycle={} scene={scene:?} entities={} assets_meshes={} assets_materials={} assets_images={} font_keys={font_keys:?} font_atlas_keys={} font_atlases={} font_bytes={} cached_meshes={} cached_materials={} cached_pattern_images={} cached_cards={} rss_kib={rss_kib}",
        cycle.samples / ROOMS.len() as u32 + 1,
        entities.iter().count(),
        meshes.len(),
        materials.len(),
        images.len(),
        fonts.len(),
        font_atlases,
        font_bytes,
        cached_meshes,
        cached_materials,
        cached_images,
        cached_cards,
    );
    cycle.samples += 1;
    cycle.room += 1;
    if cycle.room == ROOMS.len() {
        cycle.room = 0;
        cycle.remaining -= 1;
    }
    if cycle.remaining == 0 {
        exit.write(AppExit::Success);
    } else {
        cycle.frames = 0;
    }
}

#[cfg(target_os = "linux")]
fn resident_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

#[cfg(not(target_os = "linux"))]
fn resident_kib() -> Option<u64> {
    None
}

fn measure(
    mut bench: ResMut<Benchmark>,
    window: Single<&Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    let start = *bench.start.get_or_insert(now + Duration::from_secs(3));
    if now < start {
        return;
    }
    let Some(previous) = bench.previous.replace(now) else {
        bench.start = Some(now);
        return;
    };
    bench.intervals.push(now - previous);
    let elapsed = now - start;
    if elapsed >= bench.duration {
        bench.intervals.sort_unstable();
        let n = bench.intervals.len();
        let p95 = bench.intervals[(95 * n).div_ceil(100) - 1];
        let fps = n as f64 / elapsed.as_secs_f64();
        println!(
            "piggy-scene {}x{} frames={n} seconds={:.3} avg_fps={fps:.2} avg_ms={:.2} p95_ms={:.2}",
            window.physical_width(),
            window.physical_height(),
            elapsed.as_secs_f64(),
            1000. / fps,
            p95.as_secs_f64() * 1000.
        );
        exit.write(AppExit::Success);
    }
}
