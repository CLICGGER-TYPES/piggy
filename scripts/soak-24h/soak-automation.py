#!/usr/bin/env python3
"""24h soak driver: interactions, RSS/fd/thread samples, checkpoints.

The panel writes its frame CSV only when its frame benchmark finishes, so the
live checkpoints record a CPU-tick heartbeat and the frame file size; the
post-run processor validates the final frame CSV coverage.
"""
import argparse
import ctypes
import os
import re
import subprocess
import time
from datetime import datetime, timezone
from pathlib import Path

X11 = ctypes.CDLL("libX11.so.6")
Xtst = ctypes.CDLL("libXtst.so.6")
X11.XOpenDisplay.restype = ctypes.c_void_p
DISPLAY = None
PID = 0
OUT = Path()
RSS = Path()
ACTIONS = Path()
CHECKPOINTS = Path()
FRAME_LOG = Path()


def now_iso():
    return datetime.now(timezone.utc).isoformat()


def geometry():
    out = subprocess.check_output(["xwininfo", "-root", "-tree"], text=True)
    for line in out.splitlines():
        if '"piggy-panel"' in line:
            match = re.search(r"(\d+)x(\d+)\+(-?\d+)\+(-?\d+)", line)
            if match:
                return tuple(int(value) for value in match.groups())
    raise RuntimeError("piggy-panel window not found")


def click(x, y):
    _, _, ox, oy = geometry()
    Xtst.XTestFakeMotionEvent(DISPLAY, -1, ox + x, oy + y, 0)
    X11.XFlush(DISPLAY)
    time.sleep(0.12)
    Xtst.XTestFakeButtonEvent(DISPLAY, 1, True, 0)
    X11.XFlush(DISPLAY)
    time.sleep(0.07)
    Xtst.XTestFakeButtonEvent(DISPLAY, 1, False, 0)
    X11.XFlush(DISPLAY)
    time.sleep(0.18)


def scroll(delta):
    _, _, ox, oy = geometry()
    Xtst.XTestFakeMotionEvent(DISPLAY, -1, ox + 146, oy + 300, 0)
    X11.XFlush(DISPLAY)
    button = 5 if delta > 0 else 4
    for _ in range(abs(delta)):
        Xtst.XTestFakeButtonEvent(DISPLAY, button, True, 0)
        X11.XFlush(DISPLAY)
        time.sleep(0.04)
        Xtst.XTestFakeButtonEvent(DISPLAY, button, False, 0)
        X11.XFlush(DISPLAY)
        time.sleep(0.06)


def height():
    return geometry()[1]


def log_action(label, extra=""):
    with open(ACTIONS, "a") as handle:
        handle.write(f"{now_iso()} pid={PID} h={height()} {label} {extra}\n")
    return extra.startswith("ok")


def ensure_home():
    for _ in range(6):
        if not os.path.exists(f"/proc/{PID}"):
            return False
        h = height()
        if h == 416:
            return True
        if h == 607:
            click(25, 80)
        elif h == 420:
            click(25, 22)
        elif h == 960:
            click(25, 22)
        elif h == 168:
            click(25, 25)
        elif h in (207, 292):
            click(25, 70)
        else:
            click(25, 25)
        time.sleep(0.5)
    log_action("ensure_home_failed")
    return False


def page1():
    click(152, 389)
    time.sleep(0.35)
    click(137, 307)
    time.sleep(0.35)


def page2():
    click(152, 389)
    time.sleep(0.35)


def care():
    if not ensure_home():
        return "home-fail"
    page1()
    click(71, 162)
    time.sleep(0.8)
    click(80, 552)
    time.sleep(0.8)
    h = height()
    if h == 168:
        click(25, 25)
    elif h in (207, 292):
        click(25, 70)
    else:
        click(25, 25)
    time.sleep(0.5)
    click(25, 80)
    time.sleep(0.5)
    return f"ok h={height()}"


def pomodoro(turn):
    if not ensure_home():
        return "home-fail"
    page2()
    click(71, 162)
    time.sleep(0.8)
    options = [(80, 178), (212, 178), (80, 268), (212, 268)]
    x, y = options[turn % len(options)]
    click(x, y)
    time.sleep(0.5)
    click(25, 22)
    time.sleep(0.5)
    return f"ok option={turn % 4} h={height()}"


def update_check():
    if not ensure_home():
        return "home-fail"
    page2()
    click(142, 244)
    time.sleep(0.9)
    if height() == 700:
        scroll(30)
        time.sleep(0.4)
        click(45, 614)
        time.sleep(0.9)
        scroll(-30)
        time.sleep(0.4)
    else:
        click(52, 820)
        time.sleep(0.9)
    click(25, 22)
    time.sleep(0.5)
    return f"ok h={height()}"


def read_oom_kills():
    try:
        with open("/proc/vmstat") as handle:
            for line in handle:
                if line.startswith("oom_kill "):
                    return int(line.split()[1])
    except OSError:
        pass
    return 0


def proc_cpu_ticks():
    try:
        fields = Path(f"/proc/{PID}/stat").read_text().split()
        return int(fields[13]) + int(fields[14])
    except (OSError, IndexError, ValueError):
        return None


def proc_sample():
    status = {}
    try:
        with open(f"/proc/{PID}/status") as handle:
            for line in handle:
                if line.startswith(("VmRSS:", "Threads:")):
                    key, value = line.split(":", 1)
                    status[key] = value.strip()
    except OSError:
        return None
    rss = int(status.get("VmRSS", "0 kB").split()[0])
    try:
        fds = len(os.listdir(f"/proc/{PID}/fd"))
        threads = len(os.listdir(f"/proc/{PID}/task"))
    except OSError:
        return None
    try:
        h = height()
    except (RuntimeError, subprocess.CalledProcessError):
        h = 0
    try:
        frame_bytes = FRAME_LOG.stat().st_size
    except OSError:
        frame_bytes = 0
    return {
        "rss_kb": rss,
        "fds": fds,
        "threads": threads,
        "height": h,
        "cpu_ticks": proc_cpu_ticks() or 0,
        "frame_log_bytes": frame_bytes,
        "oom_kill": read_oom_kills(),
        "alive": 1 if os.path.exists(f"/proc/{PID}") else 0,
    }


def append_checkpoint(elapsed, stage, status, sample, note=""):
    first = not CHECKPOINTS.exists()
    values = sample or {
        "rss_kb": 0,
        "fds": 0,
        "threads": 0,
        "height": 0,
        "cpu_ticks": 0,
        "frame_log_bytes": 0,
        "oom_kill": 0,
    }
    with open(CHECKPOINTS, "a") as handle:
        if first:
            handle.write(
                "time,elapsed_s,stage,status,rss_kb,fds,threads,height,"
                "cpu_ticks,frame_log_bytes,oom_kill,note\n"
            )
        handle.write(
            f"{now_iso()},{elapsed},{stage},{status},{values['rss_kb']},"
            f"{values['fds']},{values['threads']},{values['height']},"
            f"{values['cpu_ticks']},{values['frame_log_bytes']},"
            f"{values['oom_kill']},{note}\n"
        )


def write_rss_header():
    if RSS.exists():
        return
    RSS.parent.mkdir(parents=True, exist_ok=True)
    with open(RSS, "w") as handle:
        handle.write(
            "time,elapsed_s,rss_kb,fds,threads,height,phase,"
            "cpu_ticks,frame_log_bytes,oom_kill,alive\n"
        )


def write_sample(elapsed, phase, sample):
    with open(RSS, "a") as handle:
        handle.write(
            f"{now_iso()},{elapsed},{sample['rss_kb']},{sample['fds']},"
            f"{sample['threads']},{sample['height']},{phase},"
            f"{sample['cpu_ticks']},{sample['frame_log_bytes']},"
            f"{sample['oom_kill']},{sample['alive']}\n"
        )


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--pid", type=int, required=True)
    parser.add_argument("--duration", type=int, default=86400)
    parser.add_argument("--sample-every", type=int, default=600)
    parser.add_argument("--action-every", type=int, default=30)
    parser.add_argument("--out", required=True)
    return parser.parse_args()


def main():
    global PID, OUT, RSS, ACTIONS, CHECKPOINTS, FRAME_LOG, DISPLAY
    args = parse_args()
    PID = args.pid
    OUT = Path(args.out)
    RSS = OUT / "rss.csv"
    ACTIONS = OUT / "actions.log"
    CHECKPOINTS = OUT / "checkpoints.log"
    FRAME_LOG = OUT / "panel-frames.csv"
    OUT.mkdir(parents=True, exist_ok=True)
    write_rss_header()

    display = os.environ.get("DISPLAY")
    DISPLAY = X11.XOpenDisplay(display.encode() if display else None)
    if not DISPLAY:
        raise SystemExit("cannot open display")

    duration = args.duration
    sample_every = args.sample_every
    action_every = args.action_every
    start = time.monotonic()
    next_action = start + 5
    next_sample = start
    turn = 0
    samples = []
    actions_total = 0
    actions_failed = 0
    last_cpu = None
    stalled = 0
    abnormal = []
    crash = 0
    oom_first = read_oom_kills()

    first = proc_sample()
    if first is None:
        raise SystemExit("panel process disappeared before start")
    samples.append((0, first))
    write_sample(0, "start", first)
    append_checkpoint(0, "start", "ok", first, "panel-ready")

    try:
        while True:
            now = time.monotonic()
            elapsed = int(now - start)
            if elapsed > duration:
                break
            if now >= next_sample:
                sample = proc_sample()
                if sample is None:
                    abnormal.append("panel_exit")
                    crash = 1
                    append_checkpoint(elapsed, "10min", "abnormal", None, "panel_exit")
                    break
                if sample["oom_kill"] > oom_first:
                    abnormal.append("oom_kill")
                    append_checkpoint(elapsed, "10min", "abnormal", sample, "oom_kill")
                    break
                if last_cpu is not None and sample["cpu_ticks"] <= last_cpu:
                    stalled += 1
                    if stalled >= 2:
                        abnormal.append("frame_tick_stalled")
                        append_checkpoint(
                            elapsed, "10min", "abnormal", sample, "frame_tick_stalled"
                        )
                        break
                else:
                    stalled = 0
                last_cpu = sample["cpu_ticks"]
                samples.append((elapsed, sample))
                write_sample(elapsed, "interval", sample)
                append_checkpoint(
                    elapsed,
                    "10min",
                    "abnormal" if abnormal else "ok",
                    sample,
                    "frame_log_pending" if sample["frame_log_bytes"] == 0 else "",
                )
                next_sample = now + sample_every
            if now >= next_action:
                phase = turn % 3
                if phase == 0:
                    result = care()
                    label = "care"
                elif phase == 1:
                    result = pomodoro(turn)
                    label = "pomodoro"
                else:
                    result = update_check()
                    label = "update"
                actions_total += 1
                if not log_action(label, result):
                    actions_failed += 1
                turn += 1
                next_action = now + action_every
            time.sleep(0.5)
    except Exception as error:  # keep a checkpoint even if X/window access dies
        abnormal.append(f"harness_error:{error}")
        append_checkpoint(int(time.monotonic() - start), "abnormal", "abnormal", None, str(error))

    final = proc_sample()
    if final is None:
        abnormal.append("panel_exit")
        crash = 1
        final = samples[-1][1] if samples else None
        append_checkpoint(duration, "end", "abnormal", None, "panel_exit")
    else:
        samples.append((duration, final))
        write_sample(duration, "final", final)
        append_checkpoint(duration, "end", "ok" if not abnormal else "abnormal", final, "")

    if samples:
        first_sample = samples[0][1]
        last_sample = samples[-1][1]
        minutes = max(duration / 60.0, 1.0 / 60.0)
        slope = (last_sample["rss_kb"] - first_sample["rss_kb"]) / minutes
    else:
        first_sample = last_sample = {
            "rss_kb": 0,
            "fds": 0,
            "threads": 0,
        }
        slope = 0
    with open(OUT / "summary.txt", "w") as handle:
        handle.write(f"duration_s={duration}\n")
        handle.write(f"samples={len(samples)}\n")
        for elapsed, sample in samples:
            handle.write(
                f"{elapsed},{sample['rss_kb']},{sample['fds']},{sample['threads']}\n"
            )
        handle.write(f"rss_first_kb={first_sample['rss_kb']}\n")
        handle.write(f"rss_last_kb={last_sample['rss_kb']}\n")
        handle.write(f"rss_min_kb={min(s['rss_kb'] for _, s in samples)}\n")
        handle.write(f"rss_max_kb={max(s['rss_kb'] for _, s in samples)}\n")
        handle.write(f"rss_delta_kb={last_sample['rss_kb'] - first_sample['rss_kb']}\n")
        handle.write(f"rss_slope_kb_per_min={slope:.3f}\n")
        handle.write(f"fd_first={first_sample['fds']}\n")
        handle.write(f"fd_last={last_sample['fds']}\n")
        handle.write(f"threads_first={first_sample['threads']}\n")
        handle.write(f"threads_last={last_sample['threads']}\n")
        handle.write(f"actions_total={actions_total}\n")
        handle.write(f"actions_failed={actions_failed}\n")
        handle.write(f"crashes={crash}\n")
        handle.write(f"oom_kills={read_oom_kills() - oom_first}\n")
        handle.write(f"abnormal={'|'.join(abnormal) if abnormal else 'none'}\n")
    print(
        f"done samples={len(samples)} rss_first={first_sample['rss_kb']} "
        f"rss_last={last_sample['rss_kb']} actions={actions_total} failed={actions_failed}"
    )


if __name__ == "__main__":
    main()
