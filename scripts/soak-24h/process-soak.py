#!/usr/bin/env python3
"""Process a 24h soak run: frame percentiles, 10-minute buckets, final status."""
import argparse
import csv
from pathlib import Path


def pct(values, q):
    values = sorted(values)
    return values[int((len(values) - 1) * q)] if values else 0.0


def read_summary(path):
    values = {}
    if path.exists():
        for line in path.read_text().splitlines():
            if "=" in line:
                key, value = line.split("=", 1)
                values[key] = value
    return values


def read_frames(path):
    rows = []
    if not path.exists():
        return rows
    with open(path, newline="") as handle:
        for row in csv.DictReader(handle):
            rows.append((float(row["elapsed_ms"]) / 1000.0, float(row["frame_ms"])))
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True)
    parser.add_argument("--duration", type=int, default=86400)
    parser.add_argument("--frame-grace", type=int, default=15)
    args = parser.parse_args()
    out = Path(args.out)
    summary_path = out / "summary.txt"
    summary = read_summary(summary_path)
    frames = read_frames(out / "panel-frames.csv")
    duration = int(summary.get("duration_s", args.duration))

    p50 = pct([v for _, v in frames], 0.50)
    p95 = pct([v for _, v in frames], 0.95)
    p99 = pct([v for _, v in frames], 0.99)
    maximum = max((v for _, v in frames), default=0.0)
    last_ms = frames[-1][0] * 1000 if frames else 0.0
    expected_ms = (duration + args.frame_grace) * 1000
    coverage = last_ms / expected_ms if expected_ms else 0.0

    windows = []
    if frames:
        end = int(frames[-1][0] // 600) * 600
        start = 0
        while start <= end:
            values = [v for t, v in frames if start <= t < start + 600]
            if values:
                windows.append(
                    (start // 60, len(values), pct(values, .5), pct(values, .95), pct(values, .99))
                )
            start += 600
    with open(out / "frame-buckets.csv", "w", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow(["window_min", "frames", "p50_ms", "p95_ms", "p99_ms"])
        for row in windows:
            writer.writerow([row[0], row[1], f"{row[2]:.3f}", f"{row[3]:.3f}", f"{row[4]:.3f}"])

    reasons = []
    if summary.get("crashes", "0") not in ("0", ""):
        reasons.append("crash")
    if summary.get("oom_kills", "0") not in ("0", ""):
        reasons.append("oom")
    if not frames:
        reasons.append("frame_log_missing")
    elif coverage < 0.90:
        reasons.append("frame_log_short")
    if summary.get("abnormal", "none") not in ("none", ""):
        reasons.append(summary["abnormal"])
    if "rss_first_kb" not in summary or "rss_last_kb" not in summary:
        reasons.append("rss_missing")

    summary.update(
        {
            "frame_samples": str(len(frames)),
            "frame_p50_ms": f"{p50:.3f}",
            "frame_p95_ms": f"{p95:.3f}",
            "frame_p99_ms": f"{p99:.3f}",
            "frame_max_ms": f"{maximum:.3f}",
            "frame_last_ms": f"{last_ms:.3f}",
            "frame_coverage": f"{coverage:.4f}",
            "status": "PASS" if not reasons else "FAIL",
            "fail_reasons": "|".join(dict.fromkeys(reasons)) if reasons else "none",
        }
    )
    with open(summary_path, "w") as handle:
        for key, value in summary.items():
            handle.write(f"{key}={value}\n")
    print(
        f"frames={len(frames)} p50={p50:.3f} p95={p95:.3f} p99={p99:.3f} "
        f"last={last_ms/1000:.1f}s coverage={coverage:.3f} status={summary['status']}"
    )


if __name__ == "__main__":
    main()
