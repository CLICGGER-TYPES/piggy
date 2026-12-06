#!/usr/bin/env python3
"""Compare a 24h soak run with the 2h M2.4 run and the M1.124 baseline."""
import argparse
import csv
from pathlib import Path


def read_summary(path):
    values = {}
    if path.exists():
        for line in path.read_text().splitlines():
            if "=" in line:
                key, value = line.split("=", 1)
                values[key] = value
    return values


def read_rss(path):
    rows = []
    if not path.exists():
        return rows
    with open(path, newline="") as handle:
        for row in csv.DictReader(handle):
            rows.append(row)
    return rows


def frame_stats(frames_path, summary):
    if summary.get("frame_p50_ms"):
        return (
            float(summary["frame_p50_ms"]),
            float(summary["frame_p95_ms"]),
            float(summary["frame_p99_ms"]),
        )
    values = []
    if frames_path.exists():
        with open(frames_path, newline="") as handle:
            for row in csv.DictReader(handle):
                values.append(float(row["frame_ms"]))
    if not values:
        return None
    values.sort()
    pick = lambda q: values[int((len(values) - 1) * q)]
    return pick(.5), pick(.95), pick(.99)


def run_row(label, directory, summary_path=None, rss_path=None):
    summary = read_summary(summary_path or (directory / "summary.txt")) if (summary_path or (directory / "summary.txt")).exists() else {}
    rss = read_rss(rss_path or (directory / "rss.csv"))
    if rss:
        first = int(rss[0]["rss_kb"])
        last = int(rss[-1]["rss_kb"])
        first_fd = int(rss[0]["fds"])
        last_fd = int(rss[-1]["fds"])
        first_threads = int(rss[0]["threads"])
        last_threads = int(rss[-1]["threads"])
        last_elapsed = float(rss[-1]["elapsed_s"])
    else:
        first = int(summary.get("rss_first_kb", 0))
        last = int(summary.get("rss_last_kb", 0))
        first_fd = int(summary.get("fd_first", 0))
        last_fd = int(summary.get("fd_last", 0))
        first_threads = int(summary.get("threads_first", 0))
        last_threads = int(summary.get("threads_last", 0))
        last_elapsed = float(summary.get("duration_s", 0))
    duration_min = max(last_elapsed / 60, 1 / 60)
    slope = (last - first) / duration_min
    frames = frame_stats(directory / "panel-frames.csv", summary)
    crashes = summary.get("crashes", "0")
    oom = summary.get("oom_kills", "0")
    return {
        "label": label,
        "duration": last_elapsed,
        "rss_first": first,
        "rss_last": last,
        "rss_delta": last - first,
        "slope": slope,
        "fd_first": first_fd,
        "fd_last": last_fd,
        "threads_first": first_threads,
        "threads_last": last_threads,
        "frames": frames,
        "crashes": crashes,
        "oom": oom,
    }


def fmt_frames(frames):
    if not frames:
        return "n/a"
    return f"{frames[0]:.2f} / {frames[1]:.2f} / {frames[2]:.2f}"


def fmt_delta(first, last):
    return f"{first}→{last} ({last - first:+d})"


def table(rows):
    lines = [
        "| 运行 | 时长 | RSS 首→末 (MiB) | RSS Δ (MiB) | RSS 斜率 (KiB/min) | fd 首→末 | 线程 首→末 | 帧 p50/p95/p99 (ms) | 崩溃/OOM |",
        "| --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- |",
    ]
    for row in rows:
        rss = f"{row['rss_first']/1024:.1f}→{row['rss_last']/1024:.1f}"
        crash = f"{row['crashes']}/{row['oom']}"
        duration = (
            f"{row['duration']/60:.1f} min"
            if row["duration"] < 3600
            else f"{row['duration']/3600:.2f} h"
        )
        lines.append(
            f"| {row['label']} | {duration} | {rss} | "
            f"{row['rss_delta']/1024:+.2f} | {row['slope']:+.2f} | "
            f"{fmt_delta(row['fd_first'], row['fd_last'])} | "
            f"{fmt_delta(row['threads_first'], row['threads_last'])} | "
            f"{fmt_frames(row['frames'])} | {crash} |"
        )
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--current", required=True, help="24h run directory")
    parser.add_argument("--two-hour", default="../m2.4-local-vm/evidence/soak")
    parser.add_argument("--baseline", default="../../repo/docs/notes")
    parser.add_argument("--out", default=None)
    args = parser.parse_args()
    current = Path(args.current)
    two_hour = Path(args.two_hour)
    baseline = Path(args.baseline)
    rows = [
        run_row("24h current", current),
        run_row("M2.4 2h", two_hour),
        run_row(
            "M1.124 baseline",
            baseline,
            summary_path=baseline / "m1.124-summary.txt",
            rss_path=baseline / "m1.124-rss.csv",
        ),
    ]
    output = table(rows)
    print(output)
    out = Path(args.out) if args.out else current / "comparison.md"
    out.write_text(output)
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
