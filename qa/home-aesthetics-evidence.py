#!/usr/bin/env python3
"""Run calibrated visible-input steps and build labeled GUI evidence sheets.

The scenario is deliberately data-driven: room/menu/camera coordinates must be
calibrated against the exact CI artifact before a full run. All input is sent
through xdotool to the visible X11 window; no DOM or application API is used.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path


def need_int(env_name: str) -> int:
    value = os.environ.get(env_name, "")
    if not value.isdigit():
        raise SystemExit(f"missing integer environment value: {env_name}")
    return int(value)


def run(*args: str, quiet: bool = False) -> None:
    subprocess.run(args, check=True, stdout=subprocess.DEVNULL if quiet else None)


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: home-aesthetics-evidence.py <scenario.json> <output-dir>")

    scenario_path = Path(sys.argv[1])
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    scenario = json.loads(scenario_path.read_text(encoding="utf-8"))
    if scenario.get("ready") is not True:
        raise SystemExit("scenario is a calibration template; set ready=true only after pinning the fixed artifact and visible coordinates")
    steps = scenario.get("steps")
    if not isinstance(steps, list) or not steps:
        raise SystemExit("scenario must contain the calibrated capture steps")
    for field, env_name in (("product_sha", "SOURCE_SHA"), ("product_ci_run_id", "SOURCE_RUN_ID"), ("product_artifact_sha256", "PACKAGE_SHA256")):
        expected = str(scenario.get(field, ""))
        actual = os.environ.get(env_name, "")
        if not expected or expected.startswith("FILL_") or expected != actual:
            raise SystemExit(f"scenario pin mismatch for {field}: manifest={expected!r}, run={actual!r}")
    x, y = need_int("GAME_WINDOW_X"), need_int("GAME_WINDOW_Y")
    width, height = need_int("GAME_WINDOW_WIDTH"), need_int("GAME_WINDOW_HEIGHT")
    window_id = need_int("GAME_WINDOW_ID")
    display = os.environ.get("DISPLAY", ":99")
    title = subprocess.check_output(["xdotool", "getwindowname", str(window_id)], text=True).strip()
    if not title:
        raise SystemExit("target window has no visible title")
    run("xdotool", "windowactivate", "--sync", str(window_id))
    manifest_sha = subprocess.check_output(["sha256sum", str(scenario_path)], text=True).split()[0]
    lines = [
        f"started_utc={datetime.now(timezone.utc).isoformat()}",
        f"source_sha={os.environ.get('SOURCE_SHA', 'pending')}",
        f"source_run_id={os.environ.get('SOURCE_RUN_ID', 'pending')}",
        f"qa_run_id={os.environ.get('GITHUB_RUN_ID', 'pending')}",
        f"qa_run_attempt={os.environ.get('GITHUB_RUN_ATTEMPT', 'pending')}",
        f"package_sha256={os.environ.get('PACKAGE_SHA256', 'pending')}",
        f"scenario_sha256={manifest_sha}",
        f"runner=GitHub-hosted Ubuntu/Xvfb; DISPLAY={display}",
        f"window_origin=({x},{y}) window_size={width}x{height}",
        f"visible_window_id={window_id} title={title}",
        "input_channel=visible X11 window via xdotool mouse/keyboard input",
    ]
    captures: list[Path] = []
    style_views: dict[str, Path] = {}

    for index, step in enumerate(steps, start=1):
        step_id = step["id"]
        if not step_id.replace("-", "").replace("_", "").isalnum():
            raise SystemExit(f"unsafe step id: {step_id!r}")
        lines.append(f"step={index} id={step_id} scene={step.get('scene', 'unspecified')} view={step.get('view', 'unspecified')}")
        lines.append(f"intent={step.get('intent', '')}")
        if not step.get("actions"):
            raise SystemExit(f"step {step_id} must use at least one calibrated visible input action")
        for action in step.get("actions", []):
            kind = action["type"]
            if kind == "click":
                gx, gy = int(action["x"]), int(action["y"])
                lines.append(f"real_mouse_click={action.get('label', '')} window=({gx},{gy}) absolute=({x+gx},{y+gy})")
                run("xdotool", "mousemove", "--sync", str(x + gx), str(y + gy))
                run("xdotool", "click", str(action.get("button", 1)))
            elif kind == "drag":
                sx, sy = int(action["start_x"]), int(action["start_y"])
                ex, ey = int(action["end_x"]), int(action["end_y"])
                lines.append(f"real_mouse_drag={action.get('label', '')} window=({sx},{sy})->({ex},{ey}) absolute=({x+sx},{y+sy})->({x+ex},{y+ey})")
                run("xdotool", "mousemove", "--sync", str(x + sx), str(y + sy))
                run("xdotool", "mousedown", str(action.get("button", 1)))
                run("xdotool", "mousemove", "--sync", "--duration", str(action.get("duration_ms", 800)), str(x + ex), str(y + ey))
                run("xdotool", "mouseup", str(action.get("button", 1)))
            elif kind == "key":
                key = action["key"]
                duration = float(action.get("duration_seconds", 0.15))
                lines.append(f"real_keyboard_input={action.get('label', '')} key={key} duration_seconds={duration:g}")
                run("xdotool", "keydown", key)
                time.sleep(duration)
                run("xdotool", "keyup", key)
            elif kind == "scroll":
                amount = int(action["steps"])
                if amount == 0:
                    raise SystemExit(f"scroll steps cannot be zero at {step_id}")
                button = "4" if amount > 0 else "5"
                lines.append(f"real_mouse_wheel={action.get('label', '')} direction={'up' if amount > 0 else 'down'} steps={abs(amount)} at_window=({x+int(action['x'])},{y+int(action['y'])})")
                run("xdotool", "mousemove", "--sync", str(x + int(action["x"])), str(y + int(action["y"])))
                run("xdotool", "click", "--repeat", str(abs(amount)), "--delay", str(action.get("delay_ms", 120)), button)
            elif kind == "wait":
                time.sleep(float(action.get("seconds", 1)))
            else:
                raise SystemExit(f"unsupported action type at {step_id}: {kind}")

        settle = float(step.get("settle_seconds", 1))
        time.sleep(settle)
        full = out / f"{index:02d}-{step_id}-screen.png"
        cropped = out / f"{index:02d}-{step_id}.png"
        run("scrot", str(full), quiet=True)
        run("convert", str(full), "-crop", f"{width}x{height}+{x}+{y}", "+repage", str(cropped), quiet=True)
        captures.append(cropped)
        if step_id in {"main-hall-aero-overview", "main-hall-warm-wood-overview"}:
            style_views[step_id] = cropped
        lines.append(f"capture={cropped.name} settle_seconds={settle:g}")
        lines.append(f"expected_feedback={step.get('expected_feedback', 'manual visual review required')}")
        lines.append("observed_feedback=manual review required; record in the final report against this capture")

    if captures:
        # Labels are derived from filenames, keeping a direct link between each
        # tile and the exact visible-input step recorded above.
        montage_args = ["montage", "-background", "#f4f0e8", "-fill", "#222222", "-font", "DejaVu-Sans", "-pointsize", "14", "-label", "%f"]
        montage_args += [str(p) for p in captures]
        montage_args += ["-tile", "3x", "-geometry", "480x300+10+24", str(out / "home-aesthetics-overview.png")]
        run(*montage_args, quiet=True)
        lines.append("overview=home-aesthetics-overview.png")
    if set(style_views) == {"main-hall-aero-overview", "main-hall-warm-wood-overview"}:
        compare_args = ["montage", "-background", "#f4f0e8", "-fill", "#222222", "-font", "DejaVu-Sans", "-pointsize", "16", "-label", "%f"]
        compare_args += [str(style_views["main-hall-aero-overview"]), str(style_views["main-hall-warm-wood-overview"])]
        compare_args += ["-tile", "2x1", "-geometry", "720x473+12+28", str(out / "main-hall-aero-vs-warm-wood.png")]
        run(*compare_args, quiet=True)
        lines.append("style_comparison=main-hall-aero-vs-warm-wood.png")

    lines.append(f"completed_utc={datetime.now(timezone.utc).isoformat()}")
    (out / "input-and-capture-log.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
