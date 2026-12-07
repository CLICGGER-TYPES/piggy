# M4.1 perf harness

Reproducible, machine-readable performance baseline for the GPUI panel and the
Bevy scene. It measures:

| Metric | How |
| --- | --- |
| startup to first frame | panel/scene `PIGGY_STARTUP_LOG` (ms since process start), 1 warm-up + 10 runs; p50 is the stable metric |
| idle RSS (60s) | `/proc/<pid>/status` every 0.5s for 60s; steady = mean of the last 20s |
| peak RSS | max sampled panel+scene total over the run |
| package size | `scripts/package-linux.sh` stage + tarball bytes |
| frame pacing @60Hz | `PIGGY_FRAME_LOG` CSV; p50/p95/p99 interval, late frames (>25ms), dropped vsyncs |

Outputs: `results.json`, `summary.csv`, `checks.txt` (contract gate), plus raw
CSVs under `raw/`. Staged binaries and the package tree are removed after
measuring, so only sizes are kept (see `results.json`).

## Measurement environment

The host is a GNOME Wayland session. Benchmarking on the live desktop is not
reproducible: the scene's transparent surface was occluded by the user's
full-screen windows, and FIFO present dropped to 1 fps. The harness therefore
starts a **private headless mutter** (`--headless --wayland
--virtual-monitor 1280x800@60`) and measures:

- `x11` — the private compositor's Xwayland display (X11 protocol)
- `wayland` — the private compositor's native Wayland display

Both run on a 60Hz virtual monitor, so the 60Hz pacing is real vsync pacing,
not a sleep cap. The compositor and its Xwayland are torn down when the run
ends. A native Xorg session is not available on this host (no Xvfb/dummy
driver, `sudo` requires a password); the `x11` leg is the only X11 server the
machine can provide.

Optional: `--compositor host --legs host-xwayland` measures the real desktop
XWayland (`:0`). Use `--frame-target-hz 60 --scene-present immediate` there:
the desktop runs at 143.94Hz, and the scene's FIFO present is throttled to
1fps when a full-screen window occludes its transparent surface. Immediate
plus the software 60Hz cap is the only usable desktop measurement; keep it as
a smoke/二次确认, not the signed baseline.

## Run

```bash
# full baseline, two passes for repeatability
/zyx/agents/opencode/scripts/uv.sh run --no-project python scripts/bench/bench.py \
  --out output/m4.1-perf/run-$(date +%Y%m%d-%H%M%S) --passes 2

# quick smoke
... bench.py --out ../.tmp/bench --passes 1 --startup-runs 2 \
  --rss-seconds 6 --frame-seconds 3
```

Requirements: release binaries at `target/release/piggy-gpui` and
`apps/piggy-scene/target/release/piggy-scene`, `mutter`, `xdpyinfo`, Python
3.10+ (stdlib only).

## Definitions

- **late frame**: interval > 1.5 × 16.667ms = 25ms.
- **dropped vsyncs**: `sum(max(0, round(interval / 16.667) - 1))`.
- **repeatability**: relative difference between pass 1 and pass 2; the gate
  is <10% for stable metrics (startup p50, RSS, frame p50/p95/p99). Startup
  p95 and late/dropped counts are tail metrics: one outlier changes them by
  20-30%, so `checks.txt` reports them as information only.
- Startup and frame CSVs are produced by the binary itself, so the harness adds
  no timing instrumentation to the hot path.

## RSS attribution (`rss_attrib.py`)

Runs the panel/scene, the two engine-floor binaries, and measurement variants,
each in a **fresh** private compositor (unless `--shared` is passed for A/B),
for 60 s. It keeps the RSS series plus a `/proc` snapshot (`smaps` groups,
rollup, status, fds, `nvidia-smi` VRAM) per process.

```bash
/zyx/agents/opencode/scripts/uv.sh run --no-project python scripts/bench/rss_attrib.py \
  --out output/m4.1-perf-rss/attrib --seconds 60 \
  --configs gpui-floor,bevy-floor,panel,scene,panel+scene,panel-nvidia,scene-nvidia

# same-compositor A/B (e.g. post/AA off)
... --shared --configs scene,scene-nopost --seconds 30
```

Floors: `apps/piggy-gpui/src/bin/gpui_floor.rs` (minimal GPUI window) and
`apps/piggy-scene/src/bin/bevy_floor.rs` (same Bevy plugins, no content).
They are measurement binaries and are not copied into the release package.

`VK_ICD_FILENAMES`/`PIGGY_GPU` select the GPU path; see
`crates/piggy-core/src/gpu.rs`.
