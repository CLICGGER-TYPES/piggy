//! Wall-clock intervals between rendered app updates, including presentation
//! back-pressure. Never use the virtual clock used by scripted screenshots.
use super::*;
use std::time::Duration;

#[derive(Resource)]
struct Benchmark {
    duration: Duration,
    start: Option<Instant>,
    previous: Option<Instant>,
    intervals: Vec<Duration>,
}

pub(super) fn configure(app: &mut App, args: &[std::ffi::OsString]) -> io::Result<()> {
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
