#!/usr/bin/env python3
"""M4.1 performance harness: startup, idle RSS, frame pacing, package size.

Machine-readable by design: every run writes raw CSV plus one results.json,
and `summary.csv` / `checks.txt` are derived from the same numbers.

Environments are measured on the local host only (the 222 soak is untouched):

  x11      X11 protocol via the local XWayland display (:0), Wayland disabled
  wayland  native Wayland backend (WAYLAND_DISPLAY, DISPLAY unset)

Both panel and scene are measured. The scene needs its asset directory as the
working directory, matching bin/run-scene.sh from the release tarball.

Examples:

  uv run scripts/bench/bench.py --out /tmp/bench --passes 2
  uv run scripts/bench/bench.py --out /tmp/bench --modes frames --legs x11
"""

from __future__ import annotations

import argparse
import csv
import json
import os
import platform
import re
import shutil
import signal
import statistics
import subprocess
import sys
import time
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
PANEL = REPO / "target" / "release" / "piggy-gpui"
SCENE_DIR = REPO / "apps" / "piggy-scene"
SCENE = SCENE_DIR / "target" / "release" / "piggy-scene"
# Staged copies matching the release layout (bin/piggy-*, bin/assets) so the
# scene's asset server resolves assets exactly as it does in the tarball.
RUN_PANEL = PANEL
RUN_SCENE_DIR = SCENE_DIR
RUN_SCENE = SCENE
WAYLAND_DISPLAY = os.environ.get("WAYLAND_DISPLAY", "wayland-0")
X11_DISPLAY = os.environ.get("DISPLAY", ":0")
FRAME_TARGET_HZ = 0.0  # software pacing cap; 0 relies on the 60Hz display
SCENE_PRESENT = ""  # optional PIGGY_PRESENT override for the scene
TARGET_HZ = 60.0
PERIOD_MS = 1000.0 / TARGET_HZ
LATE_MS = PERIOD_MS * 1.5


@dataclass
class Leg:
    name: str
    env: dict[str, str]


def leg_env(name: str, displays: dict) -> Leg:
    env = dict(os.environ)
    if name == "x11":
        env.pop("WAYLAND_DISPLAY", None)
        env["DISPLAY"] = displays["x11"]
        env["XAUTHORITY"] = displays.get("xauth", "")
        env["XDG_SESSION_TYPE"] = "x11"
        env["WINIT_UNIX_BACKEND"] = "x11"
    elif name == "wayland":
        env.pop("DISPLAY", None)
        env["WAYLAND_DISPLAY"] = displays["wayland"]
        env["XDG_SESSION_TYPE"] = "wayland"
        env["WINIT_UNIX_BACKEND"] = "wayland"
    elif name == "host-xwayland":
        env.pop("WAYLAND_DISPLAY", None)
        env["DISPLAY"] = os.environ.get("DISPLAY", ":0")
        env["XDG_SESSION_TYPE"] = "x11"
        env["WINIT_UNIX_BACKEND"] = "x11"
    else:
        raise SystemExit(f"unknown leg: {name}")
    return Leg(name, env)


def run_env(leg: Leg, run_dir: Path) -> dict[str, str]:
    env = dict(leg.env)
    env["PIGGY_SAVE_DIR"] = str(run_dir / "save")
    # Keep transient benchmark state out of the real profile.
    env["XDG_STATE_HOME"] = str(run_dir / "state")
    return env


def read_proc_status(pid: int) -> dict[str, int]:
    out: dict[str, int] = {}
    try:
        text = Path(f"/proc/{pid}/status").read_text()
    except OSError:
        return out
    for line in text.splitlines():
        m = re.match(r"(VmRSS|VmHWM|VmPeak|Threads|FDSize):\s+(\d+)\s+kB", line)
        if m:
            out[m.group(1)] = int(m.group(2))
    return out


def sample_rss(pid: int) -> int | None:
    status = read_proc_status(pid)
    value = status.get("VmRSS")
    return value  # KiB


def wait_for_exit(proc: subprocess.Popen, timeout: float) -> int:
    try:
        return proc.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        stop_process(proc)
        raise


def stop_process(proc: subprocess.Popen, grace: float = 5.0) -> None:
    if proc.poll() is not None:
        return
    try:
        proc.send_signal(signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        proc.wait(timeout=grace)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait(timeout=grace)


def read_startup_ms(path: Path) -> float | None:
    try:
        return float(path.read_text().strip())
    except (OSError, ValueError):
        return None


def run_startup_once(leg: Leg, run_dir: Path, timeout: float = 30.0) -> dict:
    run_dir.mkdir(parents=True, exist_ok=True)
    log = run_dir / "startup_ms.txt"
    env = run_env(leg, run_dir)
    env["PIGGY_STARTUP_LOG"] = str(log)
    env["PIGGY_X"] = "200"
    env["PIGGY_Y"] = "150"
    started = time.monotonic()
    proc = subprocess.Popen(
        [str(RUN_PANEL)], env=env, cwd=str(RUN_SCENE_DIR),
        stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
    )
    try:
        _, err = proc.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        stop_process(proc)
        raise RuntimeError(f"panel startup timed out after {timeout}s")
    wall_ms = (time.monotonic() - started) * 1000.0
    internal = read_startup_ms(log)
    return {
        "wall_ms": wall_ms,
        "internal_ms": internal,
        "exit": proc.returncode,
        "stderr": (err or "")[-400:],
    }


def err_tail(proc: subprocess.Popen) -> str:
    try:
        if proc.stderr:
            return proc.stderr.read()[-400:]
    except Exception:
        pass
    return ""


def startup(leg: Leg, pass_dir: Path, runs: int) -> dict:
    samples = []
    for i in range(runs + 1):  # first run is warm-up, discarded
        run_dir = pass_dir / f"startup-{leg.name}-{i}"
        sample = run_startup_once(leg, run_dir)
        sample["warmup"] = i == 0
        samples.append(sample)
    measured = [s for s in samples if not s["warmup"]]
    internal = [s["internal_ms"] for s in measured if s["internal_ms"] is not None]
    wall = [s["wall_ms"] for s in measured]
    with (pass_dir / f"startup-{leg.name}.csv").open("w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["run", "warmup", "internal_ms", "wall_ms", "exit"])
        for i, s in enumerate(samples):
            w.writerow([i, int(s["warmup"]), fmt(s["internal_ms"]), fmt(s["wall_ms"]), s["exit"]])
    return {
        "runs": len(measured),
        "internal_ms": stats(internal),
        "wall_ms": stats(wall),
        "raw": internal,
        "failures": [s for s in measured if s["exit"] != 0],
    }


def stats(values: list[float]) -> dict:
    if not values:
        return {"n": 0}
    ordered = sorted(values)
    def pct(q: float) -> float:
        return ordered[min(len(ordered) - 1, int((len(ordered) - 1) * q))]
    return {
        "n": len(values),
        "mean": round(statistics.fmean(values), 3),
        "p50": round(pct(0.50), 3),
        "p95": round(pct(0.95), 3),
        "p99": round(pct(0.99), 3),
        "min": round(ordered[0], 3),
        "max": round(ordered[-1], 3),
    }


def fmt(value) -> str:
    return "" if value is None else f"{value:.3f}"


def rss(leg: Leg, pass_dir: Path, seconds: float) -> dict:
    """Panel alone and panel+scene idle RSS, sampled for `seconds`."""
    result = {}
    for with_scene in (False, True):
        label = "panel+scene" if with_scene else "panel"
        run_dir = pass_dir / f"rss-{leg.name}-{'both' if with_scene else 'panel'}"
        run_dir.mkdir(parents=True, exist_ok=True)
        save_dir = run_dir / "save"
        save_dir.mkdir(parents=True, exist_ok=True)
        env = run_env(leg, run_dir)
        panel = subprocess.Popen(
            [str(RUN_PANEL)], env=env, cwd=str(RUN_SCENE_DIR),
            stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
        )
        scene = None
        pids: list[tuple[str, subprocess.Popen]] = [("panel", panel)]
        # Let the panel finish mapping its window before the scene starts.
        time.sleep(1.0)
        if with_scene:
            scene = subprocess.Popen(
                [str(RUN_SCENE)], env=env, cwd=str(RUN_SCENE_DIR),
                stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
            )
            pids.append(("scene", scene))
        rows = []
        started = time.monotonic()
        try:
            while True:
                elapsed = time.monotonic() - started
                if elapsed > seconds:
                    break
                values = {}
                for name, proc in pids:
                    if proc.poll() is None:
                        values[name] = sample_rss(proc.pid)
                total = sum(v for v in values.values() if v is not None)
                rows.append([round(elapsed, 3), values.get("panel"), values.get("scene"), total])
                time.sleep(0.5)
        finally:
            for _, proc in pids:
                stop_process(proc)
        hwm = {}
        with (run_dir / "rss.csv").open("w", newline="") as fh:
            w = csv.writer(fh)
            w.writerow(["elapsed_s", "panel_kib", "scene_kib", "total_kib"])
            w.writerows(rows)
        # Steady state: mean of the last 20 seconds after 5s warm-up.
        steady = [r[3] for r in rows if r[0] >= max(5.0, seconds - 20.0) and r[3]]
        peak = max((r[3] for r in rows if r[3]), default=0)
        result[label] = {
            "steady_mib": round(statistics.fmean(steady) / 1024.0, 2) if steady else None,
            "peak_sampled_mib": round(peak / 1024.0, 2) if peak else None,
            "samples": len(rows),
            "exit": {"panel": panel.returncode, "scene": scene.returncode if scene else None},
        }
    return result


def run_frames_panel(leg: Leg, run_dir: Path, seconds: float) -> dict:
    run_dir.mkdir(parents=True, exist_ok=True)
    log = run_dir / "frames.csv"
    env = run_env(leg, run_dir)
    env.update({
        "PIGGY_FRAME_LOG": str(log),
        "PIGGY_FRAME_SECONDS": str(seconds),
        "PIGGY_FRAME_WARMUP_SECS": "2",
        "PIGGY_FRAME_TARGET_HZ": str(FRAME_TARGET_HZ),
        "PIGGY_X": "200",
        "PIGGY_Y": "150",
    })
    proc = subprocess.Popen(
        [str(RUN_PANEL)], env=env, cwd=str(RUN_SCENE_DIR),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
    )
    try:
        out, err = proc.communicate(timeout=seconds + 60)
    except subprocess.TimeoutExpired:
        stop_process(proc)
        raise RuntimeError("panel frame bench timed out")
    return parse_frames(log, out, err)


def run_frames_scene(leg: Leg, run_dir: Path, seconds: float) -> dict:
    run_dir.mkdir(parents=True, exist_ok=True)
    log = run_dir / "frames.csv"
    env = run_env(leg, run_dir)
    env.update({
        "PIGGY_FRAME_LOG": str(log),
        "PIGGY_FRAME_SECONDS": str(seconds),
        "PIGGY_FRAME_WARMUP_SECS": "2",
        "PIGGY_FRAME_TARGET_HZ": str(FRAME_TARGET_HZ),
        "PIGGY_X": "200",
        "PIGGY_Y": "150",
    })
    if SCENE_PRESENT:
        env["PIGGY_PRESENT"] = SCENE_PRESENT
    proc = subprocess.Popen(
        [str(RUN_SCENE)], env=env, cwd=str(RUN_SCENE_DIR),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
    )
    try:
        out, err = proc.communicate(timeout=seconds + 60)
    except subprocess.TimeoutExpired:
        stop_process(proc)
        raise RuntimeError("scene frame bench timed out")
    return parse_frames(log, out, err)


def parse_frames(path: Path, stdout: str, stderr: str) -> dict:
    values: list[float] = []
    try:
        with path.open(newline="") as fh:
            for row in csv.DictReader(fh):
                values.append(float(row["frame_ms"]))
    except (OSError, KeyError, ValueError):
        pass
    if not values:
        return {"n": 0, "error": (stderr or stdout)[-400:]}
    ordered = sorted(values)
    def pct(q: float) -> float:
        return ordered[min(len(ordered) - 1, int((len(ordered) - 1) * q))]
    late = sum(1 for v in values if v > LATE_MS)
    dropped = sum(max(0, round(v / PERIOD_MS) - 1) for v in values if v > PERIOD_MS)
    return {
        "n": len(values),
        "duration_s": round(sum(values) / 1000.0, 2),
        "fps": round(len(values) / (sum(values) / 1000.0), 2),
        "p50_ms": round(pct(0.50), 3),
        "p95_ms": round(pct(0.95), 3),
        "p99_ms": round(pct(0.99), 3),
        "max_ms": round(ordered[-1], 3),
        "late_frames": late,
        "dropped_vsyncs": dropped,
        "target_hz": TARGET_HZ,
    }


def frames(leg: Leg, pass_dir: Path, seconds: float) -> dict:
    return {
        "panel": run_frames_panel(leg, pass_dir / f"frames-{leg.name}-panel", seconds),
        "scene": run_frames_scene(leg, pass_dir / f"frames-{leg.name}-scene", seconds),
    }


def dir_size(path: Path) -> int:
    total = 0
    for entry in path.rglob("*"):
        if entry.is_file() and not entry.is_symlink():
            total += entry.stat().st_size
    return total


def package(pass_dir: Path) -> dict:
    out = pass_dir / "package"
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    env = dict(os.environ, OUT_DIR=str(out))
    proc = subprocess.run(
        [str(REPO / "scripts" / "package-linux.sh")],
        cwd=str(REPO), env=env, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    )
    if proc.returncode != 0:
        return {"error": proc.stderr[-1000:]}
    version = (REPO / "VERSION").read_text().strip()
    stage = out / f"piggy-{version}-linux-x86_64"
    tarball = out / f"piggy-{version}-linux-x86_64.tar.gz"
    files = {}
    for rel in ["bin/piggy-panel", "bin/piggy-scene"]:
        files[rel] = (stage / rel).stat().st_size
    files["assets"] = dir_size(stage / "bin/assets")
    result = {
        "version": version,
        "binary_bytes": files,
        "stage_uncompressed_bytes": dir_size(stage),
        "tarball_bytes": tarball.stat().st_size,
        "tarball_mib": round(tarball.stat().st_size / (1024 * 1024), 2),
        "path": str(tarball),
    }
    # Package output is a build artifact, not evidence: record the sizes and
    # drop the tree so a 2-pass run does not leave hundreds of MiB behind.
    shutil.rmtree(stage, ignore_errors=True)
    tarball.unlink(missing_ok=True)
    return result


def metadata() -> dict:
    def cmd(*args: str) -> str:
        try:
            return subprocess.run(args, text=True, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL, timeout=10).stdout.strip()
        except Exception:
            return ""
    commit = cmd("git", "-C", str(REPO), "rev-parse", "HEAD")
    status = cmd("git", "-C", str(REPO), "status", "--porcelain")
    return {
        "generated_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "commit": commit,
        "dirty": bool(status),
        "kernel": platform.release(),
        "distro": cmd("sh", "-c", ". /etc/os-release && echo $PRETTY_NAME"),
        "cpu": cmd("sh", "-c", "lscpu | sed -n 's/^Model name:[[:space:]]*//p' | head -1"),
        "cores": os.cpu_count(),
        "mem_mib": round(os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") / (1024 * 1024)),
        "gpu": cmd("nvidia-smi", "--query-gpu=name,memory.total", "--format=csv,noheader"),
        "session": {"XDG_SESSION_TYPE": os.environ.get("XDG_SESSION_TYPE"),
                    "DISPLAY": os.environ.get("DISPLAY"),
                    "WAYLAND_DISPLAY": os.environ.get("WAYLAND_DISPLAY")},
        "x11_display": X11_DISPLAY,
        "wayland_display": WAYLAND_DISPLAY,
        "display_mode": cmd("timeout", "5", "xrandr", "--current"),
        "rustc": cmd("rustc", "--version"),
        "cargo": cmd("cargo", "--version"),
        "binaries": {
            "panel": {"path": str(PANEL), "bytes": PANEL.stat().st_size if PANEL.exists() else None},
            "scene": {"path": str(SCENE), "bytes": SCENE.stat().st_size if SCENE.exists() else None},
        },
        "target_hz": TARGET_HZ,
        "late_threshold_ms": LATE_MS,
    }


def compare(a: float | None, b: float | None) -> float | None:
    if a is None or b is None:
        return None
    mean = (a + b) / 2.0
    if mean == 0:
        return 0.0
    return abs(a - b) / mean * 100.0


def flatten_leg(data: dict) -> dict[str, float]:
    out = {}
    startup_data = data.get("startup")
    if isinstance(startup_data, dict):
        # p50 is the stable startup metric; p95 is sensitive to a single
        # outlier in a 10-run sample and is reported as information only.
        for key in ("p50",):
            v = startup_data.get("internal_ms", {}).get(key)
            if v is not None:
                out[f"startup.{key}_ms"] = v
    rss_data = data.get("rss")
    if isinstance(rss_data, dict):
        for scope in ("panel", "panel+scene"):
            for key in ("steady_mib", "peak_sampled_mib"):
                v = rss_data.get(scope, {}).get(key)
                if v is not None:
                    out[f"rss.{scope}.{key}"] = v
    frames_data = data.get("frames")
    if isinstance(frames_data, dict):
        for app in ("panel", "scene"):
            # Tail counts (late/dropped) are inherently bursty; compare the
            # interval percentiles and report the counts separately.
            for key in ("p50_ms", "p95_ms", "p99_ms"):
                v = frames_data.get(app, {}).get(key)
                if v is not None:
                    out[f"frames.{app}.{key}"] = v
    return out


def stability(results: dict) -> dict:
    out = {}
    for leg, passes in results.get("passes", {}).items():
        if len(passes) < 2:
            continue
        a, b = flatten_leg(passes[0]), flatten_leg(passes[1])
        for name in sorted(set(a) & set(b)):
            diff = compare(a[name], b[name])
            out[f"{leg}.{name}"] = {
                "values": [a[name], b[name]],
                "diff_pct": round(diff, 2) if diff is not None else None,
            }
    return out


def summary_csv(results: dict, path: Path) -> None:
    with path.open("w", newline="") as fh:
        w = csv.writer(fh)
        count = max((len(v) for v in results.get("passes", {}).values()), default=0)
        w.writerow(["metric", *[f"pass{p+1}" for p in range(count)]])
        for leg, passes in results.get("passes", {}).items():
            flats = [flatten_leg(p) for p in passes]
            for name in sorted(set().union(*[set(f) for f in flats])):
                row = [f"{leg}.{name}"]
                row.extend(flats[i].get(name, "") for i in range(count))
                w.writerow(row)


def checks(results: dict, path: Path) -> None:
    lines = ["M4.1 perf checks", ""]
    meta = results["meta"]
    lines.append(f"commit: {meta['commit']} dirty={meta['dirty']}")
    lines.append(f"binaries: panel={meta['binaries']['panel']['bytes']} bytes "
                 f"scene={meta['binaries']['scene']['bytes']} bytes")
    pkg = results.get("package", {})
    tarball_mib = None
    if pkg and "tarball_mib" in pkg:
        tarball_mib = pkg["tarball_mib"]
        lines.append(f"package: tarball={tarball_mib} MiB "
                     f"uncompressed={pkg['stage_uncompressed_bytes'] / (1024*1024):.1f} MiB")
    for leg in results.get("passes", {}):
        passes = results["passes"][leg]
        data = passes[0]
        lines.append("")
        lines.append(f"[{leg}]")
        startup = data.get("startup", {})
        if startup.get("internal_ms", {}).get("n"):
            s = startup["internal_ms"]
            lines.append(f"startup internal p50={s['p50']}ms p95={s['p95']}ms "
                         f"(wall p50={startup['wall_ms']['p50']}ms)")
        rss = data.get("rss", {})
        if "panel+scene" in rss:
            both = rss["panel+scene"]
            lines.append(f"idle RSS panel+scene steady={both['steady_mib']}MiB "
                         f"peak={both['peak_sampled_mib']}MiB")
        if "panel" in rss:
            p = rss["panel"]
            lines.append(f"idle RSS panel steady={p['steady_mib']}MiB "
                         f"peak={p['peak_sampled_mib']}MiB")
        fr = data.get("frames", {})
        for app in ("panel", "scene"):
            if fr.get(app, {}).get("n"):
                f = fr[app]
                lines.append(f"{app} 60Hz: n={f['n']} p50={f['p50_ms']}ms "
                             f"p95={f['p95_ms']}ms p99={f['p99_ms']}ms "
                             f"late={f['late_frames']} dropped={f['dropped_vsyncs']}")
    st = results.get("stability", {})
    if st:
        lines.append("")
        lines.append("[repeatability: pass1 vs pass2, <10% required]")
        for name, item in st.items():
            if item["diff_pct"] is None:
                continue
            flag = "OK" if item["diff_pct"] < 10.0 else "FAIL"
            lines.append(f"{flag} {name}: {item['values'][0]} vs {item['values'][1]} "
                         f"= {item['diff_pct']}%")
        lines.append("")
        lines.append("[tail events, information only: bursty by nature]")
        for leg, passes in results.get("passes", {}).items():
            if len(passes) < 2:
                continue
            for app in ("panel", "scene"):
                a = passes[0].get("frames", {}).get(app, {})
                b = passes[1].get("frames", {}).get(app, {})
                if a.get("late_frames") is None or b.get("late_frames") is None:
                    continue
                lines.append(f"INFO {leg}.{app}.late_frames: "
                             f"{a['late_frames']} vs {b['late_frames']} "
                             f"(n={a.get('n')})")
                lines.append(f"INFO {leg}.{app}.dropped_vsyncs: "
                             f"{a['dropped_vsyncs']} vs {b['dropped_vsyncs']}")

    # Contract gate (ANNEX-B): 3s startup, 250MB idle, 80MB package, 60fps.
    lines.append("")
    lines.append("[contract gate]")
    for leg, passes in results.get("passes", {}).items():
        data = passes[0]
        startup = data.get("startup", {}).get("internal_ms", {})
        if startup.get("p95") is not None:
            v = startup["p95"]
            lines.append(f"{'PASS' if v <= 3000 else 'FAIL'} {leg} startup p95 "
                         f"{v:.0f}ms / 3000ms (margin {3000 - v:+.0f}ms)")
        rss = data.get("rss", {}).get("panel+scene", {})
        if rss.get("steady_mib") is not None:
            v = rss["steady_mib"]
            lines.append(f"{'PASS' if v <= 250 else 'FAIL'} {leg} idle RSS "
                         f"panel+scene {v:.0f}MiB / 250MiB (gap {v - 250:+.0f}MiB)")
        fr = data.get("frames", {})
        for app in ("panel", "scene"):
            item = fr.get(app, {})
            if item.get("n"):
                ok = item["late_frames"] == 0 and item["p95_ms"] <= PERIOD_MS * 1.5
                lines.append(f"{'PASS' if ok else 'FAIL'} {leg} {app} 60Hz "
                             f"p95 {item['p95_ms']}ms late {item['late_frames']}")
    if tarball_mib is not None:
        lines.append(f"{'PASS' if tarball_mib <= 80 else 'FAIL'} package "
                     f"{tarball_mib}MiB / 80MiB (margin {80 - tarball_mib:+.1f}MiB)")
    path.write_text("\n".join(lines) + "\n")


def xwayland_auth(display: str) -> str:
    """Find the -auth file of the Xwayland serving `display` (e.g. :2)."""
    try:
        out = subprocess.run(["ps", "-eo", "args"], text=True,
                             stdout=subprocess.PIPE, timeout=10).stdout
    except Exception:
        return ""
    pattern = re.compile(rf"Xwayland {re.escape(display)}\s.*?-auth (\S+)")
    for line in out.splitlines():
        m = pattern.search(line)
        if m:
            return m.group(1)
    return ""


def start_headless_compositor(out: Path) -> tuple[subprocess.Popen, dict]:
    """Private 60Hz mutter compositor, isolated from the live desktop.

    Returns the process plus the display coordinates for both legs. The
    compositor gets a fresh wayland name and its own Xwayland, so benchmark
    windows can never hide behind the user's full-screen windows.
    """
    runtime = os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")
    name = f"wayland-m41-{os.getpid()}"
    log = (out / "mutter.log").open("w")
    proc = subprocess.Popen(
        ["mutter", "--headless", "--wayland", f"--wayland-display={name}",
         "--virtual-monitor", "1280x800@60"],
        env=dict(os.environ, XDG_RUNTIME_DIR=runtime),
        stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
    )
    deadline = time.monotonic() + 20
    x11 = ""
    while time.monotonic() < deadline:
        log.flush()
        text = (out / "mutter.log").read_text(errors="replace")
        m = re.search(r"Using public X11 display :(\d+)", text)
        if m:
            x11 = f":{m.group(1)}"
        if os.path.exists(f"{runtime}/{name}") and x11:
            # Xwayland is started lazily by mutter on the first X11 client
            # connection; poke it so its -auth file exists before we need it.
            try:
                subprocess.run(["xdpyinfo", "-display", x11], timeout=3,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            except Exception:
                pass
            deadline2 = time.monotonic() + 5
            while time.monotonic() < deadline2:
                auth = xwayland_auth(x11)
                if auth:
                    return proc, {"wayland": name, "x11": x11,
                                  "xauth": auth, "pid": proc.pid}
                time.sleep(0.2)
            return proc, {"wayland": name, "x11": x11, "xauth": "", "pid": proc.pid}
        if proc.poll() is not None:
            raise RuntimeError(f"mutter exited: {(out / 'mutter.log').read_text()[-800:]}")
        time.sleep(0.2)
    stop_process(proc)
    raise RuntimeError("mutter did not create its displays in time")


def stop_compositor(proc: subprocess.Popen) -> None:
    stop_process(proc, grace=8.0)


def stage_binaries(out: Path) -> Path:
    stage = out / "stage" / "bin"
    if stage.exists():
        shutil.rmtree(stage)
    (stage / "assets").mkdir(parents=True)
    shutil.copy2(PANEL, stage / "piggy-panel")
    shutil.copy2(SCENE, stage / "piggy-scene")
    for asset in (SCENE_DIR / "assets").iterdir():
        if asset.is_file():
            shutil.copy2(asset, stage / "assets" / asset.name)
    return stage


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--passes", type=int, default=2)
    ap.add_argument("--legs", default="x11,wayland")
    ap.add_argument("--modes", default="startup,rss,frames,package")
    ap.add_argument("--compositor", choices=("headless", "host"), default="headless")
    ap.add_argument("--frame-target-hz", type=float, default=0.0)
    ap.add_argument("--scene-present", choices=("fifo", "immediate", "mailbox"),
                    default="", help="override PIGGY_PRESENT for the scene")
    ap.add_argument("--startup-runs", type=int, default=10)
    ap.add_argument("--rss-seconds", type=float, default=60.0)
    ap.add_argument("--frame-seconds", type=float, default=15.0)
    args = ap.parse_args()
    global FRAME_TARGET_HZ, SCENE_PRESENT
    FRAME_TARGET_HZ = args.frame_target_hz
    SCENE_PRESENT = args.scene_present

    for binary in (PANEL, SCENE):
        if not binary.exists():
            raise SystemExit(f"missing release binary: {binary}")
    modes = [m for m in args.modes.split(",") if m]
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    (out / "raw").mkdir(exist_ok=True)

    compositor = None
    if args.compositor == "headless":
        compositor, displays = start_headless_compositor(out)
    else:
        displays = {"wayland": WAYLAND_DISPLAY, "x11": X11_DISPLAY,
                    "xauth": os.environ.get("XAUTHORITY", "")}
    legs = [leg_env(name, displays) for name in args.legs.split(",") if name]
    stage = stage_binaries(out)
    global RUN_PANEL, RUN_SCENE_DIR, RUN_SCENE
    RUN_PANEL = stage / "piggy-panel"
    RUN_SCENE_DIR = stage
    RUN_SCENE = stage / "piggy-scene"

    results: dict = {"meta": metadata(), "displays": displays, "passes": {}}
    try:
        for leg in legs:
            leg_passes: list[dict] = []
            for p in range(args.passes):
                pass_dir = out / "raw" / f"p{p+1}"
                pass_dir.mkdir(parents=True, exist_ok=True)
                data: dict = {}
                if "startup" in modes:
                    print(f"[{leg.name} p{p+1}] startup", flush=True)
                    data["startup"] = startup(leg, pass_dir, args.startup_runs)
                if "rss" in modes:
                    print(f"[{leg.name} p{p+1}] rss {args.rss_seconds:.0f}s", flush=True)
                    data["rss"] = rss(leg, pass_dir, args.rss_seconds)
                if "frames" in modes:
                    print(f"[{leg.name} p{p+1}] frames {args.frame_seconds:.0f}s", flush=True)
                    data["frames"] = frames(leg, pass_dir, args.frame_seconds)
                leg_passes.append(data)
            results["passes"][leg.name] = leg_passes
        if "package" in modes:
            print("[package]", flush=True)
            results["package"] = package(out / "raw")
    finally:
        if compositor is not None:
            stop_compositor(compositor)
        shutil.rmtree(out / "stage", ignore_errors=True)

    results["stability"] = stability(results)

    (out / "results.json").write_text(json.dumps(results, indent=2, ensure_ascii=False))
    summary_csv(results, out / "summary.csv")
    checks(results, out / "checks.txt")
    print(f"wrote {out / 'results.json'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
