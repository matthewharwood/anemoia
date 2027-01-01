# /// script
# requires-python = ">=3.11"
# dependencies = ["wgpu==0.33.0", "pillow==13.0.0", "numpy==2.5.5", "scikit-image==0.26.0"]
# ///
"""Compare the corrected Dreamcore WGSL at 0 and -39.5 degrees on an ungraded SDR frame."""
import argparse
import hashlib
import io
import json
import math
from pathlib import Path
import sys

import numpy as np
from PIL import Image, ImageCms, ImageFilter, ImageOps
from skimage.color import deltaE_ciede2000, rgb2lab
from wgpu.utils.compute import compute_with_buffers

ROOT = Path(__file__).resolve().parents[4]
SHADER = ROOT / "tools/reels/112/porchlight/grade/dreamcore_grade_fixed.wgsl"
# Read RGBA8 in display space. No hardware sRGB conversion on storage buffers.
KERNEL = """
@group(0) @binding(0) var<storage, read> raw: array<u32>;
@group(0) @binding(1) var<storage, read> fine: array<u32>;
@group(0) @binding(2) var<storage, read> broad: array<u32>;
@group(0) @binding(3) var<storage, read_write> result: array<u32>;
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) xy: vec3u) {
    let size = vec2u(WIDTHu, HEIGHTu);
    if (any(xy.xy >= size)) { return; }
    let i = xy.x + xy.y * size.x;
    let uv = (vec2f(xy.xy) + 0.5) / vec2f(size);
    let c = unpack4x8unorm(raw[i]);
    let graded = dreamcore_grade(c.rgb, unpack4x8unorm(fine[i]).rgb,
                                 unpack4x8unorm(broad[i]).rgb, uv);
    result[i] = pack4x8unorm(vec4f(mix(c.rgb, graded, AMOUNT), c.a));
}
"""


def read_srgb(path):
    with Image.open(path) as im:
        if im.mode not in ("RGB", "RGBA", "L") or im.width * im.height > 16_777_216:
            raise ValueError("Use a flattened RGB SDR frame up to 16 megapixels.")
        if im.mode == "RGBA" and im.getextrema()[3][0] != 255:
            raise ValueError("Composite transparency over the intended background first.")
        profile = im.info.get("icc_profile")
        rgb = ImageOps.exif_transpose(im).convert("RGB")
        if profile:
            rgb = ImageCms.profileToProfile(rgb, ImageCms.ImageCmsProfile(io.BytesIO(profile)),
                                            ImageCms.createProfile("sRGB"), outputMode="RGB")
        return rgb


def blocks(im):
    # Proportional 18 x 32 blocks for portrait frames, independent of Grove's film masks.
    nx, ny = min(18, im.width), min(32, im.height)
    rgb = np.asarray(im, dtype=np.float32) / 255
    means = np.stack([np.stack([col.mean(axis=(0, 1)) for col in np.array_split(row, nx, axis=1)])
                      for row in np.array_split(rgb, ny, axis=0)])
    return rgb2lab(means)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("neutral", type=Path, help="Opaque sRGB frame before the display grade")
    p.add_argument("out", type=Path, help="New output directory")
    p.add_argument("--reference", type=Path, help="Already aligned, same-size target")
    p.add_argument("--current", type=Path, help="Already graded game output, shown unchanged")
    p.add_argument("--amount", default=1.0, type=float, help="Reference effect mix in [0,1]")
    p.add_argument("--no-blur", action="store_true", help="Feed unblurred color to both inputs")
    a = p.parse_args()
    if not math.isfinite(a.amount) or not 0 <= a.amount <= 1:
        p.error("--amount must be in [0,1]")
    if a.out.exists():
        p.error("Choose a new output directory.")
    first = read_srgb(a.neutral)
    w, h = first.size
    images = {"neutral": first}
    for key in ("current", "reference"):
        file = getattr(a, key)
        if file:
            if file.resolve() == a.neutral.resolve():
                p.error(f"Use a different {key} and neutral file.")
            images[key] = read_srgb(file)
            if images[key].size != first.size:
                p.error(f"Align {key} to {w}x{h} before scoring. No automatic resizing.")
    original = SHADER.read_text(encoding="utf-8")
    line = "const HUE_SHIFT_DEG: f32 = -39.5;"
    if original.count(line) != 1:
        raise ValueError("Reference shader changed. Review its hue control before comparing.")
    kernel = KERNEL.replace("WIDTH", str(w)).replace("HEIGHT", str(h)).replace("AMOUNT", str(a.amount))
    sigmas = [0, 0, 0] if a.no_blur else [0, 1.7*w/1080, 15*w/1080]
    inputs = {i: (first.filter(ImageFilter.GaussianBlur(r)) if r else first).convert("RGBA").tobytes()
              for i, r in enumerate(sigmas)}
    for key, hue in (("hue-0", 0.0), ("hue-minus-39_5", -39.5)):
        source = original.replace(line, f"const HUE_SHIFT_DEG: f32 = {hue};")
        data = compute_with_buffers(inputs, {3: w*h*4}, source + "\n" + kernel,
                                    n=((w+7)//8, (h+7)//8, 1))
        images[key] = Image.frombytes("RGBA", (w, h), bytes(data[3])).convert("RGB")
    report = {"columns": list(images), "size": [w, h], "amount": a.amount, "blur_sigma": sigmas[1:],
              "inputs": {label: {"name": path.name, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
                         for label, path in (("neutral", a.neutral), ("current", a.current),
                                             ("reference", a.reference)) if path},
              "shader_sha256": hashlib.sha256(SHADER.read_bytes()).hexdigest()}
    if a.reference:
        target = blocks(images["reference"])
        scores = {}
        for k, im in images.items():
            if k != "reference":
                d = deltaE_ciede2000(blocks(im), target)
                scores[k] = {"median": float(np.median(d)), "p95": float(np.percentile(d, 95))}
        report["unmasked_swatch_deltaE00"] = scores
    a.out.mkdir(parents=True)
    for key in ("hue-0", "hue-minus-39_5"):
        images[key].save(a.out / f"{key}.png")
    strip = Image.new("RGB", (w * len(images), h))
    for i, im in enumerate(images.values()):
        strip.paste(im, (i*w, 0))
    strip.save(a.out / "comparison.png")
    (a.out / "review.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    template = (Path(__file__).resolve().parents[1] / "assets/review.html").read_text(encoding="utf-8")
    # Only fixed labels and numeric values belong in the page. Keep user filenames in JSON.
    settings = {k: report[k] for k in ("columns", "size", "amount")}
    page = template.replace("__REVIEW_DATA__", json.dumps(settings))
    (a.out / "review.html").write_text(page, encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, ImageCms.PyCMSError) as exc:
        sys.exit(f"lookdev: {exc}")
