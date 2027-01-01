# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5", "pillow==13.0.0", "scikit-image==0.26.0"]
# ///
"""Isolate Anemoia captures. Score Grove proof frames against the original source film."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from skimage.color import deltaE_ciede2000, rgb2lab

ROOT = Path(__file__).resolve().parents[4]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "tools"))
from checkpoints import FRAMES, filmed, swatches  # noqa: E402


def checksum(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def review(folder, names, lesson, label, out):
    """Catch cold pipelines and provide a sheet for human checks of poses and detail."""
    cols, w, h = (3, 352, 220) if lesson else (5, 171, 304)
    rows = (len(names)+cols-1)//cols
    sheet = Image.new("RGB", (cols*(w+12)+12, rows*(h+34)+56), "#111916")
    ink = ImageDraw.Draw(sheet)
    title = "First Catch" if lesson else "Grove"
    ink.text((12, 12), f"Anemoia   /   {title}   /   {label}", "#F3F0DE", ImageFont.load_default(21))
    font = ImageFont.load_default(14)
    sizes, suspect = set(), []
    for i, name in enumerate(names):
        with Image.open(folder / name) as im:
            sizes.add(im.size)
            thumb = im.convert("RGB").resize((w, h), Image.Resampling.LANCZOS)
        # The Grove and lesson always include detailed shaded foliage. A cold pipeline
        # can still display the UI, so flat-color detection by itself misses bad frames.
        luma = np.asarray(thumb.convert("L"))
        lo, hi = np.percentile(luma, [5, 95])
        flag = (hi - lo < 16 or (lo > 145 and hi - lo < 88) or hi < 32)
        if flag:
            suspect.append(name)
        x, y = 12 + (i % cols)*(w+12), 48 + (i//cols)*(h+34)
        sheet.paste(thumb, (x, y))
        caption = Path(name).stem + ("   REVIEW" if flag else "")
        ink.text((x, y+h+5), caption, "#FFB08C" if flag else "#B5CEBC", font)
    sheet.save(out / "contact.png")
    if len(sizes) != 1:
        raise ValueError("Capture size changed during the run.")
    if suspect:
        raise ValueError(f"Review low-detail or clipped frames {suspect}. Check {out / 'contact.png'} "
                         "and render.log for missing geometry or cold pipelines.")
    return sizes.pop()


def capture(a):
    exe = a.binary.resolve(strict=True)
    assets = ROOT / "assets"
    base = a.out.resolve()
    if base.is_relative_to(assets) or base.is_relative_to(ROOT / "web/public"):
        raise ValueError("Choose an ignored output folder outside production assets.")
    base.mkdir(parents=True)
    mode = {"lesson": "--first-catch-check", "proof": "--proof", "check": "--check"}[a.mode]
    info = {"binary": checksum(exe), "grade": checksum(assets / "shaders/grade.wgsl"),
            "world": checksum(assets / "world.ron"), "mode": mode, "runs": {}}
    for label in (["graded", "neutral"] if a.pair else ["graded"]):
        work = base / label
        work.mkdir()
        env = dict(os.environ, ANEMOIA_ASSETS=str(assets))
        env.pop("ANEMOIA_NEUTRAL", None)
        if label == "neutral":
            env["ANEMOIA_NEUTRAL"] = "1"
        log = work / "render.log"
        with log.open("xb") as out:
            result = subprocess.run([str(exe), mode], cwd=work, env=env, stdout=out,
                                    stderr=subprocess.STDOUT, timeout=a.timeout)
        messages = log.read_text("utf-8", errors="replace")
        if result.returncode or re.search(r"(?i)panicked at|shader (?:processing )?error|validation error|"
                                           r"failed to (?:compile|load)|\bERROR\b", messages):
            raise ValueError(f"Render returned {result.returncode} or logged errors. Review {log}")
        folder = work / "captures"
        if a.mode == "lesson":
            folder = folder / "first-catch"
            names = [f"{n:02d}.png" for n in range(14)]
        else:
            ids = FRAMES if a.mode == "proof" else (0, 102, 181, 236, 311)
            names = [f"ref-{n:03d}.png" for n in ids]
        if sorted(f.name for f in folder.glob("*.png")) != names:
            raise ValueError(f"Unexpected screenshot set in {folder}. Check {log} and the current capture schedule.")
        size = review(folder, names, a.mode == "lesson", label, work)
        print(f"{label}: {len(names)} frames at {size[0]}x{size[1]} in {folder}")
        if a.mode == "proof" and size != (720, 1280):
            print("Diagnostic size only. Do not resize or use these frames for canonical Grove scoring.")
        info["runs"][label] = {"folder": folder.relative_to(base).as_posix(), "size": size,
                               "count": len(names), "frames": {n: checksum(folder / n) for n in names}}
    if a.pair and info["runs"]["graded"]["size"] != info["runs"]["neutral"]["size"]:
        raise ValueError("Pair sizes differ.")
    (base / "capture.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


def score(a):
    # Use the project's masks and frame order. Keep the two dissolve frames out of source matching.
    indices = [n for n in FRAMES if n < 324]
    if a.holdout:
        indices = indices[1::2]  # the sample split in tools/grade.py
    values = []
    for n in indices:
        ref, cur = a.reference / f"{n:03}.png", a.current / f"ref-{n:03}.png"
        for path in (ref, cur):
            with Image.open(path) as im:
                if im.size != (720, 1280):
                    raise ValueError(f"{path} is {im.size}. Use 720x1280 without stretching.")
        de = deltaE_ciede2000(rgb2lab(swatches(ref)), rgb2lab(swatches(cur)))[filmed(n)]
        print(f"{n:03}  median {np.median(de):.3f}  p95 {np.percentile(de,95):.3f}")
        values.append(de)
    scores = np.concatenate(values)
    median = float(np.median(scores))
    print(json.dumps({"metric": "CIEDE2000", "frames": len(values), "blocks": len(scores),
                      "split": "holdout" if a.holdout else "source", "median": median,
                      "p95": float(np.percentile(scores, 95)), "below_5": median < 5}))
    if a.require_target and median >= 5:
        raise SystemExit(1)


def main():
    binary = ROOT / "target/release" / ("anemoia.exe" if os.name == "nt" else "anemoia")
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(required=True)
    q = sub.add_parser("capture", help="Run a trusted release binary from fresh output folders")
    q.add_argument("out", type=Path)
    q.add_argument("--binary", type=Path, default=binary)
    q.add_argument("--mode", choices=["check", "proof", "lesson"], default="proof")
    q.add_argument("--pair", action="store_true", help="Add an ANEMOIA_NEUTRAL run")
    q.add_argument("--timeout", type=int, default=300)
    q.set_defaults(run=capture)
    q = sub.add_parser("source", help="Compare Grove against matched 24 fps source frames")
    q.add_argument("reference", type=Path)
    q.add_argument("current", type=Path)
    q.add_argument("--holdout", action="store_true")
    q.add_argument("--require-target", action="store_true")
    q.set_defaults(run=score)
    args = p.parse_args()
    try:
        args.run(args)
    except (OSError, ValueError, subprocess.TimeoutExpired) as e:
        sys.exit(f"proof: {e}")


if __name__ == "__main__":
    main()
