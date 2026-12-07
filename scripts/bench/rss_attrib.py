#!/usr/bin/env python3
"""M4.1 RSS attribution harness.

Runs the panel, the scene, two engine-floor binaries, and several measurement
variants inside one private 60Hz headless mutter (same environment as
`bench.py`). For each run it keeps the 60s RSS series plus a `/proc` snapshot
(smaps groups, rollup, status, fds, nvidia-smi VRAM) so every number in the
report points at a raw file.

Examples:
  uv run --no-project python scripts/bench/rss_attrib.py --out ../output/m4.1-perf-rss/base
  ... --seconds 30 --configs panel,scene,gpui-floor,bevy-floor
"""

from __future__ import annotations

import argparse
import csv
import json
import os
import re
import shutil
import signal
import subprocess
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
OUT_BIN = None
RUNTIME = os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")
PANEL = REPO / "target/release/piggy-gpui"
GPUI_FLOOR = REPO / "target/release/gpui_floor"
SCENE = REPO / "apps/piggy-scene/target/release/piggy-scene"
BEVY_FLOOR = REPO / "apps/piggy-scene/target/release/bevy_floor"
ASSETS = REPO / "apps/piggy-scene/assets"

CONFIGS = {
    # engine floors
    "gpui-floor": {"bins": ["gpui_floor"], "env": {}},
    "bevy-floor": {"bins": ["bevy_floor"], "env": {}},
    # shipped defaults
    "panel": {"bins": ["panel"], "env": {}},
    "scene": {"bins": ["scene"], "env": {}},
    "panel+scene": {"bins": ["panel", "scene"], "env": {}},
    # adapter attribution
    "panel-intel": {"bins": ["panel"], "env": {"VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/intel_icd.json"}},
    "panel-nvidia": {"bins": ["panel"], "env": {"VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/nvidia_icd.json"}},
    "scene-intel": {"bins": ["scene"], "env": {"VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/intel_icd.json"}},
    "scene-nvidia": {"bins": ["scene"], "env": {"VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/nvidia_icd.json"}},
    "panel-discrete": {"bins": ["panel"], "env": {"PIGGY_GPU": "discrete"}},
    "scene-discrete": {"bins": ["scene"], "env": {"PIGGY_GPU": "discrete"}},
    "panel+scene-intel": {"bins": ["panel", "scene"], "env": {"VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/intel_icd.json"}},
    # evaluated variants
    "panel-no-font": {"bins": ["panel"], "env": {"PIGGY_NO_EMOJI_FONT": "1"}},
    "scene-nopost": {"bins": ["scene"], "env": {"PIGGY_NO_POST": "1", "PIGGY_NO_AA": "1"}},
}


def stage(out: Path) -> Path:
    bin_dir = out / "bin"
    if bin_dir.exists():
        shutil.rmtree(bin_dir)
    (bin_dir / "assets").mkdir(parents=True)
    for src, name in ((PANEL, "panel"), (GPUI_FLOOR, "gpui_floor"),
                      (SCENE, "scene"), (BEVY_FLOOR, "bevy_floor")):
        if not src.exists():
            raise SystemExit(f"missing release binary: {src}")
        shutil.copy2(src, bin_dir / name)
    for f in ASSETS.iterdir():
        if f.is_file():
            shutil.copy2(f, bin_dir / "assets" / f.name)
    return bin_dir


def start_compositor(out: Path):
    name = f"wayland-rss-{os.getpid()}"
    log = (out / "mutter.log").open("w")
    mutter = subprocess.Popen(
        ["mutter", "--headless", "--wayland", f"--wayland-display={name}",
         "--virtual-monitor", "1280x800@60"],
        env=dict(os.environ, XDG_RUNTIME_DIR=RUNTIME),
        stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
    )
    x11 = ""
    for _ in range(100):
        text = (out / "mutter.log").read_text(errors="replace")
        m = re.search(r"Using public X11 display :(\d+)", text)
        if m and Path(f"{RUNTIME}/{name}").exists():
            x11 = f":{m.group(1)}"
            break
        time.sleep(0.2)
    if not x11:
        mutter.kill()
        raise SystemExit("compositor did not start")
    # Xwayland starts lazily; poke it, then read its auth file.
    subprocess.run(["xdpyinfo", "-display", x11], capture_output=True)
    auth = ""
    for _ in range(50):
        text = subprocess.run(["ps", "-eo", "args"], text=True,
                              capture_output=True).stdout
        m = re.search(rf"Xwayland {x11}\s.*?-auth (\S+)", text)
        if m:
            auth = m.group(1)
            break
        time.sleep(0.2)
    return mutter, {"display": x11, "auth": auth}


def stop_process(proc: subprocess.Popen, grace: float = 6.0) -> None:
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


def classify_mapping(line: str, bin_dir: Path) -> str:
    parts = line.split(None, 5)
    path = parts[5].strip() if len(parts) > 5 else ""
    if path == "[heap]":
        return "heap"
    if path == "[stack]":
        return "stack"
    if path.startswith("/dev/nvidia") or path.startswith("/dev/dri"):
        return "gpu_device"
    if path.startswith("memfd:") or path.startswith("/dev/shm"):
        return "memfd"
    if path in (str(bin_dir / "panel"), str(bin_dir / "scene"),
                str(bin_dir / "gpui_floor"), str(bin_dir / "bevy_floor")):
        return "binary"
    if path.startswith("/") and (".so" in path or "/lib" in path):
        return "shared_libs"
    if path.startswith("/") and path.split("/")[-1] in ("panel", "scene",
                                                       "gpui_floor", "bevy_floor"):
        return "binary"
    if path == "[anon]" or path.startswith("[anon:") or path == "":
        return "anon"
    if path.startswith("["):
        return "special"
    if path.startswith("/"):
        return "other_file"
    return "anon"


def smaps_groups(pid: int, bin_dir: Path) -> dict:
    groups: dict[str, dict] = {}
    current = None
    with Path(f"/proc/{pid}/smaps").open(errors="replace") as fh:
        for line in fh:
            if re.match(r"^[0-9a-f]+-[0-9a-f]+ ", line):
                current = classify_mapping(line, bin_dir)
                groups.setdefault(current, {"rss": 0, "pss": 0,
                                            "private_dirty": 0, "shared_clean": 0,
                                            "count": 0})
                groups[current]["count"] += 1
                continue
            m = re.match(r"(Rss|Pss|Private_Dirty|Shared_Clean):\s+(\d+) kB", line)
            if m and current:
                key = m.group(1).lower()
                groups[current][key] += int(m.group(2))
    return groups


def vram() -> dict[int, int]:
    out = subprocess.run(
        ["nvidia-smi", "--query-compute-apps=pid,used_memory",
         "--format=csv,noheader"], text=True, capture_output=True).stdout
    result = {}
    for line in out.splitlines():
        m = re.match(r"(\d+),\s+(\d+) MiB", line.strip())
        if m:
            result[int(m.group(1))] = int(m.group(2))
    return result


def snapshot(pid: int, bin_dir: Path, vram_map: dict) -> dict:
    status = Path(f"/proc/{pid}/status").read_text(errors="replace")
    fds = subprocess.run(["ls", "-l", f"/proc/{pid}/fd"], text=True,
                         capture_output=True).stdout
    return {
        "pid": pid,
        "status": status,
        "smaps_rollup": Path(f"/proc/{pid}/smaps_rollup").read_text(errors="replace"),
        "groups": smaps_groups(pid, bin_dir),
        "vram_mib": vram_map.get(pid),
        "fd": fds,
    }


def run_config(label: str, cfg: dict, base_env: dict, out: Path, seconds: float):
    run_dir = out / "raw" / label
    run_dir.mkdir(parents=True, exist_ok=True)
    (run_dir / "cmd.txt").write_text(
        f"bins={cfg['bins']} env={cfg['env']} seconds={seconds}\n")
    procs: list[tuple[str, subprocess.Popen]] = []
    samples: list[list] = []
    snaps: dict[str, dict] = {}
    try:
        for name in cfg["bins"]:
            save = run_dir / f"save-{name}"
            save.mkdir(exist_ok=True)
            env = dict(base_env, PIGGY_SAVE_DIR=str(save), PIGGY_X="200",
                       PIGGY_Y="150")
            env.update(cfg["env"])
            if name == "bevy_floor":
                env["PIGGY_FLOOR_SECONDS"] = str(seconds)
            proc = subprocess.Popen([str(OUT_BIN / name)], env=env,
                                    cwd=str(OUT_BIN),
                                    stdout=(run_dir / f"{name}.log").open("w"),
                                    stderr=subprocess.STDOUT)
            procs.append((name, proc))
            time.sleep(0.8)
        started = time.monotonic()
        captured = False
        while time.monotonic() - started < seconds:
            elapsed = time.monotonic() - started
            if not captured and elapsed >= 5:
                captured = True
                try:
                    ids = re.findall(r"0x[0-9a-f]+", subprocess.run(
                        ["xprop", "-root", "_NET_CLIENT_LIST_STACKING"], env=base_env,
                        text=True, capture_output=True).stdout)
                    if not ids:
                        ids = re.findall(r"0x[0-9a-f]+", subprocess.run(
                            ["xprop", "-root", "_NET_CLIENT_LIST"], env=base_env,
                            text=True, capture_output=True).stdout)
                    names = []
                    for wid in ids:
                        name = subprocess.run(
                            ["xprop", "-id", wid, "_NET_WM_NAME"], env=base_env,
                            text=True, capture_output=True).stdout.strip()
                        names.append(f"{wid} {name}")
                        subprocess.run(["import", "-window", wid,
                                        str(run_dir / f"win-{wid}.png")],
                                       env=base_env, capture_output=True)
                    (run_dir / "windows.txt").write_text("\n".join(names) + "\n")
                except Exception as exc:
                    (run_dir / "windows.txt").write_text(f"capture failed: {exc}\n")
            row = {"elapsed_s": round(elapsed, 2)}
            for name, proc in procs:
                try:
                    status = Path(f"/proc/{proc.pid}/status").read_text()
                    rss = int(re.search(r"VmRSS:\s+(\d+)", status).group(1))
                    hwm = int(re.search(r"VmHWM:\s+(\d+)", status).group(1))
                    threads = int(re.search(r"Threads:\s+(\d+)", status).group(1))
                except (OSError, AttributeError):
                    continue
                row[f"{name}_rss_kib"] = rss
                row[f"{name}_hwm_kib"] = hwm
                row[f"{name}_threads"] = threads
            row["total_rss_kib"] = sum(v for k, v in row.items()
                                       if k.endswith("_rss_kib"))
            samples.append(row)
            if elapsed >= seconds - 10 and not snaps:
                vmap = vram()
                for name, proc in procs:
                    try:
                        snaps[name] = snapshot(proc.pid, OUT_BIN, vmap)
                    except OSError:
                        pass
            time.sleep(0.5)
    finally:
        for _, proc in procs:
            stop_process(proc)
    with (run_dir / "samples.csv").open("w", newline="") as fh:
        keys = sorted({k for row in samples for k in row})
        writer = csv.DictWriter(fh, fieldnames=keys)
        writer.writeheader()
        writer.writerows(samples)
    result = {"label": label, "seconds": seconds, "samples": len(samples),
              "per_process": {}}
    tail = [s for s in samples if s["elapsed_s"] >= seconds - 20]
    for name, _ in procs:
        vals = [s.get(f"{name}_rss_kib") for s in tail if s.get(f"{name}_rss_kib")]
        peak = max((s.get(f"{name}_hwm_kib", 0) for s in samples), default=0)
        result["per_process"][name] = {
            "steady_mib": round(sum(vals) / len(vals) / 1024, 2) if vals else None,
            "peak_hwm_mib": round(peak / 1024, 2) if peak else None,
        }
    totals = [s["total_rss_kib"] for s in tail if s.get("total_rss_kib")]
    result["total_steady_mib"] = round(sum(totals) / len(totals) / 1024, 2) if totals else None
    result["snapshot"] = snaps
    (run_dir / "snapshot.json").write_text(json.dumps(snaps, indent=2))
    summary = {
        "label": label,
        "total_steady_mib": result["total_steady_mib"],
        "per_process": result["per_process"],
        "groups": {name: snap["groups"] for name, snap in snaps.items()},
        "vram_mib": {name: snap["vram_mib"] for name, snap in snaps.items()},
    }
    (run_dir / "summary.json").write_text(json.dumps(summary, indent=2))
    print(f"[{label}] total {result['total_steady_mib']} MiB  "
          + "  ".join(f"{n} {v['steady_mib']} MiB" for n, v in result["per_process"].items()),
          flush=True)
    return result


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--seconds", type=float, default=60.0)
    ap.add_argument("--configs", default="gpui-floor,panel,panel-no-font,bevy-floor,scene")
    ap.add_argument("--shared", action="store_true",
                    help="reuse one compositor across configs (A/B mode)")
    args = ap.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    global OUT_BIN
    OUT_BIN = stage(out)
    labels = [x for x in args.configs.split(",") if x]
    unknown = [x for x in labels if x not in CONFIGS]
    if unknown:
        raise SystemExit(f"unknown configs: {unknown}")
    results = {}
    shared = args.shared
    mutter = None
    displays = None
    try:
        for label in labels:
            if shared and mutter is not None:
                pass
            else:
                if mutter is not None:
                    stop_process(mutter, grace=8.0)
                cdir = out if shared else out / f"mutter-{label}"
                cdir.mkdir(parents=True, exist_ok=True)
                mutter, displays = start_compositor(cdir)
            env = dict(os.environ, DISPLAY=displays["display"],
                       XAUTHORITY=displays["auth"], XDG_SESSION_TYPE="x11",
                       WINIT_UNIX_BACKEND="x11")
            results[label] = run_config(label, CONFIGS[label], env, out,
                                        args.seconds)
    finally:
        if mutter is not None:
            stop_process(mutter, grace=8.0)
    (out / "attribution.json").write_text(json.dumps(results, indent=2))
    (out / "env.json").write_text(json.dumps({
        "displays": displays,
        "seconds": args.seconds,
        "commit": subprocess.run(["git", "-C", str(REPO), "rev-parse", "HEAD"],
                                 text=True, capture_output=True).stdout.strip(),
        "binaries": {p.name: p.stat().st_size for p in (PANEL, GPUI_FLOOR, SCENE, BEVY_FLOOR)},
    }, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
