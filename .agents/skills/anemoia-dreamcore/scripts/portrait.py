"""Build Windows-only visual checks with synchronous compilation and fixed Grove proof size in a scratch copy."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[4]
WINDOW = "_ => WindowResolution::new(360, 640),"
STILL = """Mode::Proof | Mode::Check => WindowResolution::new(720, 1280)
                .with_scale_factor_override(1.0),"""
PLUGINS = "DefaultPlugins\n                .set(AssetPlugin {"
SYNC = """DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(AssetPlugin {"""


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path, help="New directory for the proof-only executable and build receipt")
    p.add_argument("--cache", type=Path, default=ROOT / "target/grade-proof-cache",
                   help="Dedicated build cache, separate from a normal Cargo target")
    a = p.parse_args()
    out, cache = a.out.resolve(), a.cache.resolve()
    if sys.platform != "win32":
        p.error("This workaround is for Windows. Try the ordinary build first.")
    if out.exists() or cache == (ROOT / "target").resolve() or not cache.name.endswith("grade-proof-cache"):
        p.error("Use a new output and a separate cache ending in grade-proof-cache.")
    candidate = (ROOT / "src/validation.rs").read_text(encoding="utf-8")
    main_src = (ROOT / "src/main.rs").read_text(encoding="utf-8")
    if candidate.count(WINDOW) != 1 or "Mode::Proof | Mode::Check => WindowResolution" in candidate:
        p.error("The window path changed. Check the current --proof implementation first.")
    if main_src.count(PLUGINS) != 1 or "RenderPlugin" in main_src:
        p.error("Review current Bevy plugins before using the isolated renderer.")
    changed = candidate.replace(WINDOW, STILL + "\n            " + WINDOW)
    synchronous = main_src.replace(PLUGINS, SYNC)
    with tempfile.TemporaryDirectory(prefix="anemoia-portrait-") as tmp:
        tmp = Path(tmp)
        # Only compile-time inputs are copied. Runtime data comes from ANEMOIA_ASSETS.
        for path in ("Cargo.toml", "Cargo.lock", "assets/camera.csv", "assets/cards/grove.json",
                     "assets/textures/bounce.bin", "assets/encounters/grove.json", "tests/first-route.ron"):
            (tmp / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, tmp / path)
        shutil.copytree(ROOT / "src", tmp / "src")
        (tmp / "src/validation.rs").write_text(changed, encoding="utf-8")
        (tmp / "src/main.rs").write_text(synchronous, encoding="utf-8")
        subprocess.run(["cargo", "build", "--locked", "--release", "--bin", "anemoia",
                        "--manifest-path", str(tmp / "Cargo.toml"),
                        "--target-dir", str(cache)], cwd=ROOT, check=True)
        out.mkdir(parents=True)
        binary = out / "grove-proof.exe"
        shutil.copyfile(cache / "release/anemoia.exe", binary)
        with binary.open("rb") as f:
            sha = hashlib.file_digest(f, "sha256").hexdigest()
        receipt = {"purpose": "Grove and First Catch checks only, never for timing or distribution",
                   "proof_resolution": [720, 1280], "synchronous_pipeline_compilation": True,
                   "original_main_sha256": hashlib.sha256(main_src.encode()).hexdigest(),
                   "proof_main_sha256": hashlib.sha256(synchronous.encode()).hexdigest(),
                   "binary_sha256": sha,
                   "original_validation_sha256": hashlib.sha256(candidate.encode()).hexdigest(),
                   "proof_validation_sha256": hashlib.sha256(changed.encode()).hexdigest()}
        (out / "build.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        print(binary)


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.CalledProcessError) as exc:
        sys.exit(f"portrait: {exc}")
