"""Read an atlas entry or pull exact decoded frames from a local approved clip."""
import argparse
import csv
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]


def brief(args):
    with (ROOT / "atlas/features.csv").open(encoding="utf-8-sig", newline="") as f:
        rows = [r for r in csv.DictReader(f) if r["key"] == args.key]
    if len(rows) != 1:
        raise ValueError("Expected exactly one atlas key. Search atlas/features.csv by name.")
    row = rows[0]
    plate = ROOT / "atlas" / row["art"]
    book = ROOT / "atlas/books" / (args.key[0] + ".json")
    if not plate.resolve().is_relative_to(ROOT / "atlas") or not book.resolve().is_relative_to(ROOT / "atlas"):
        raise ValueError("Expected an in-repository atlas entry.")
    if not plate.is_file() or not book.is_file():
        raise ValueError("Check the linked plate and book in the local atlas.")
    row["plate"] = plate.relative_to(ROOT).as_posix()
    row["book"] = book.relative_to(ROOT).as_posix()
    if not args.start:
        print(json.dumps(row, ensure_ascii=True, indent=2))
        return
    out = args.start.resolve()
    if out == ROOT / "output" or not out.is_relative_to(ROOT / "output"):
        raise ValueError("Start a new take underneath this project's ignored output/ folder.")
    # This record carries decisions across tools. It never submits a job or grants approval.
    with plate.open("rb") as f:
        row["plate_sha256"] = hashlib.file_digest(f, "sha256").hexdigest()
    record = {
        "atlas": row, "story": {"premise": None, "beats": [], "player_action": None},
        "stills": {"approved": [], "lighting": None, "palette": None, "grade_baked": None},
        "shot": {"camera": None, "scale_m": None, "techniques": [], "audio_cues": [],
                 "approved_clip": None, "fps": None, "frame_manifest": None},
        "tripo": {"provider": None, "authorized_scope": None, "credit_limit": None, "operations": []},
        "blender": {"before": None, "after": None, "verified_object": None, "take": None},
        "delivery": {"glb": None, "sha256": None, "clip_names": [], "preflight": None},
        "game": {"card": None, "renderer": None, "playtest": None, "grade_review": None,
                 "timing": None, "remaining_differences": []},
        "next_check": "Read the entry and verify what is playable before planning new work.",
    }
    out.mkdir(parents=True)
    with (out / "shot.json").open("x", encoding="utf-8") as f:
        json.dump(record, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print(out / "shot.json")


def frames(args):
    src = args.video.resolve(strict=True)
    if not src.is_file():
        raise ValueError("Use a local film file.")
    picks = sorted(set(args.index))
    if picks[0] < 0 or len(picks) > 100:
        raise ValueError("Select 1 to 100 nonnegative decoded frame indices per batch.")
    out = args.out.resolve()
    if out.exists():
        raise FileExistsError(f"Use a fresh directory. Already exists at {out}")
    for tool in ("ffprobe", "ffmpeg"):
        if not shutil.which(tool):
            raise RuntimeError(f"{tool} is missing from PATH.")
    probe = subprocess.check_output([
        "ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
        "stream=width,height,avg_frame_rate,time_base,color_space,color_transfer,color_primaries",
        "-of", "json", str(src)
    ])
    streams = json.loads(probe)["streams"]
    if not streams:
        raise ValueError("No video stream.")
    if streams[0].get("color_transfer") in ("smpte2084", "arib-std-b67"):
        raise ValueError("HDR source. Make an approved SDR sRGB reference first.")
    out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        tmp = Path(tmp)
        selected = "+".join(f"eq(n\\,{n})" for n in picks)
        cmd = ["ffmpeg", "-hide_banner", "-nostdin", "-nostats", "-n", "-i", str(src),
               "-map", "0:v:0", "-vf", f"select='{selected}',showinfo",
               "-fps_mode", "passthrough", "-frames:v", str(len(picks)),
               "-pix_fmt", "rgb24", "-start_number", "0", str(tmp / "%04d.png")]
        proc = subprocess.run(cmd, stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
        if proc.returncode:
            raise RuntimeError(proc.stderr[-800:])
        pts = re.findall(r"\bn:\s*\d+\s+pts:\s*-?\d+\s+pts_time:\s*([-\deE+.]+)", proc.stderr)
        files = sorted(tmp.glob("*.png"))
        if len(files) != len(picks) or len(pts) != len(picks):
            raise ValueError(f"Requested {picks}, got {len(files)} images and {len(pts)} timestamps. "
                             "Check clip length and FFmpeg showinfo output.")
        with src.open("rb") as f:
            digest = hashlib.file_digest(f, "sha256").hexdigest()
        data = {"source": src.name, "sha256": digest, "stream": streams[0], "frames": []}
        for n, timestamp, file in zip(picks, pts, files, strict=True):
            name = f"frame-{n:06d}.png"
            file.rename(tmp / name)
            data["frames"].append({"frame_zero_based": n, "pts_seconds": float(timestamp), "file": name})
        (tmp / "frames.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        out.mkdir()
        for file in tmp.iterdir():
            file.rename(out / file.name)
    print(out / "frames.json")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(required=True)
    q = sub.add_parser("brief", help="Read an exact atlas key as JSON")
    q.add_argument("key")
    q.add_argument("--start", type=Path, help="Initialize shot.json under a fresh output/<shot>/<take>")
    q.set_defaults(run=brief)
    q = sub.add_parser("frames", help="Export specific frames without resampling time")
    q.add_argument("video", type=Path)
    q.add_argument("out", type=Path)
    q.add_argument("index", type=int, nargs="+", help="Zero-based decoded indices")
    q.set_defaults(run=frames)
    args = p.parse_args()
    try:
        args.run(args)
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as e:
        sys.exit(f"shot: {e}")


if __name__ == "__main__":
    main()
