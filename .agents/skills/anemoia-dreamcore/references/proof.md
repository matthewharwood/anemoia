# Frame matching and verification

PowerShell examples run from the Anemoia root. `uv run --python 3.13 --script` uses isolated inline dependencies. The first run may download Python packages. The scripts accept a fresh destination and leave earlier work in place. Keep scratch frames local. Review logs and images, not just exit codes.

## Capture the correct shot

~~~powershell
$g = '.agents/skills/anemoia-dreamcore/scripts'
cargo build --release --locked
cargo run --release --locked -- --validate-world
uv run --python 3.13 --script "$g/proof.py" capture output/grade/grove-a --pair
~~~

The default binary is `target/release/anemoia` or `anemoia.exe`. Supply `--binary` for a trusted alternative. Each run uses a fresh working directory and the checkout's assets. `graded/captures` is the usual card look. `neutral/captures` is the same schedule with only the residual pass bypassed. The runner isolates the child environment and saves logs, per-frame hashes and a `contact.png` in each run. Inspect the entire sheet, including detail in the clearing, prop silhouettes and poses. It flags extreme clipping and low contrast seen during pipeline warm-up. These are scene-specific warnings, not color targets. The pair is a diagnostic comparison. A neutral frame is not an approved regression baseline.

| Mode | What it checks |
|---|---|
| `--mode check` | Five quick Grove stills. Different indices from the full proof. |
| `--mode proof` (default) | Nineteen 24 fps Grove checkpoints. These omit gameplay layers. |
| `--mode lesson` | Fourteen offscreen First Catch checkpoints with its own timeline. Use for character, hand, prop and transparency review. |

Cold shader compilation can leave blank startup frames. Inspect the log, address reported errors, then retry in a new directory after warm-up. Check actual dimensions. The stock 360×640 Windows result is diagnostic. Never enlarge it to meet the 720×1280 test.

### Windows portrait proof

If the stock Grove proof has the wrong physical size or First Catch shows only haze or UI as shaders compile, use this isolated build. It copies the compile inputs, fixes the proof/check window to 720×1280 at scale 1 and sets Bevy’s `RenderPlugin.synchronous_pipeline_compilation` in the copy. This waits for shader pipelines when they are needed. Grove and First Catch keep their original warm-up, shot times, motion and shader. It checks the source signatures and fails closed if they changed. The game tree and stock executable remain untouched. Its dedicated Cargo cache in `target/grade-proof-cache` can take several GiB. Rebuild for a changed revision.

~~~powershell
uv run --python 3.13 --script "$g/portrait.py" output/grade/portrait-a
$exe = 'output/grade/portrait-a/grove-proof.exe'
uv run --python 3.13 --script "$g/proof.py" capture output/grade/proof-a --binary $exe --pair
# For a separate gameplay inspection
uv run --python 3.13 --script "$g/proof.py" capture output/grade/lesson-a --mode lesson --binary $exe
~~~

Use the **same** capture method and GPU conditions for both sides of a regression. Check `build.json` for the executable hash and capture settings. Verify all frames even with synchronous compilation. It cannot guarantee that every asset loaded. Never ship or benchmark the proof-only binary. Keep normal first-person FOV and timing for playtests.

## Compare hue on a neutral frame

~~~powershell
$take = 'output/grade/proof-a'
uv run --python 3.13 --script "$g/lookdev.py" "$take/neutral/captures/ref-144.png" output/grade/variants-a --current "$take/graded/captures/ref-144.png"
~~~

Use an opaque SDR sRGB image before the final display grade. The script executes the corrected reference WGSL on WebGPU via `wgpu`. It keeps the current game frame unchanged and varies only the reference hue in memory. It approximates the historical blur widths in display space. For an already softened image use `--no-blur`. `--amount 0.24` gives a gentler reference mix. The historical Metal look also changed foliage and highlights, so amount alone does not reproduce it.

Open `review.html` locally and use the slider to compare the same contour under any two looks. Keep `comparison.png` beside it. The strip and `review.json` list inputs in order, followed by 0° and −39.5°. Add `--reference <aligned.png>` for optional single-frame unmasked ΔE00 diagnostics on a proportional grid. A visual effect on a study frame does not prove runtime integration. Check several matched moments, the interactive camera and a warm subject before choosing. Do not automatically grade a previously graded board or movie.

## Score without mixing targets

**Grove regression.** Save the pre-change proof independently. Use 19 corresponding 720×1280 `ref-NNN.png` files per side and the same graded camera. The project compares averages of 40×40 sRGB blocks using CIEDE2000. The maximum per-frame median must be ≤1.0 and the maximum per-frame p95 ≤3.0 for an unchanged look. If a deliberate look change exceeds these, report the difference and obtain a reviewed replacement baseline separately.

~~~powershell
uv run --python 3.13 --with-requirements tools/requirements.txt python tools/check-grove.py --baseline output/grade/proof-a/graded/captures --current output/grade/proof-b/graded/captures
~~~

**Original-film match.** Use the actual licensed, aligned Grove source at 24 fps, starting at the same frame zero. See `tools/reference.sh` for the BT.709 matrix and RGB extraction. That script overwrites `reference/`. To avoid that, extract to a fresh ignored folder without overwrites. Do not compare a different clip as a substitute.

~~~powershell
New-Item -ItemType Directory -Path output/grade/source-a
ffmpeg -nostdin -n -v error -i "path/to/spaces.mp4" -frames:v 360 -vf "scale=in_color_matrix=bt709:out_range=full,format=rgb24" -start_number 0 "output/grade/source-a/%03d.png"
uv run --python 3.13 --script "$g/proof.py" source output/grade/source-a output/grade/proof-a/graded/captures --require-target
~~~

The source command reuses `tools/checkpoints.py`, excludes the final dissolve and masks the visible hand. It measures 8,532 valid blocks across 17 frames with a pooled median target **below 5**. Add `--holdout` for the alternating test frames only when fitting. Keep separate results for the full source and holdout. Inspect landmark drift on both axes (goal ≤2%). A missing source means this check is unmeasured. `tools/compare.py` also needs the matching 360-sample timing CSVs and landmarks, and its historical machine notes do not describe the current run.

**Web and performance.** Review [verification](../../../../docs/verification.md) and [First Catch](../../../../docs/first-catch.md). For relevant browser edits run `npm.cmd --prefix web run check`, `npm.cmd --prefix web test` and `npm.cmd --prefix web run build` with the locked dependencies installed. Run the local Vite app and inspect the actual rendered shader at the same pose, crop, time and quality. `web/tools/first-catch/shaders.mjs` expects the local server. Run `npm.cmd --prefix web run dev -- --port 5173 --strictPort` in a separate terminal and `npm.cmd --prefix web run test:lesson` for the full exchange. On Windows, inspect `web/tools/chrome.mjs`. The ANGLE Metal flag belongs on macOS only. A result with `n: 0` programs can exit successfully without a working WebGL render. Require nonzero programs and visible geometry. If needed, use the existing platform guard from commit `233521f` in an isolated test copy, record the difference and leave unrelated checkout edits alone. Compare UI and scene separately.

Use the ordinary release build's `--bench` and `--panel` modes as relevant. Run from fresh scratch folders with `ANEMOIA_ASSETS` pointing to the project assets and `ANEMOIA_NEUTRAL` absent. Open `captures/panel.png` before trusting any panel timing. The stock run takes that screenshot during warm-up. A flat sky, UI without geometry or missing actors means readiness is unproven. Discard that number as acceptance evidence and recheck pipeline readiness. A separate Windows test with synchronous pipeline compilation restored visible geometry at the warm-up checkpoint. This helps diagnose startup. Only accept timings from the ordinary release with evidence of rendered geometry throughout sampling. Record GPU, resolution, power conditions, warm-up, 360 intervals, mean FPS and p95 frame time against the 33.3 ms budget. Retest the actual walking route with interactions. A recorded 60 fps film, a static preview or a mean over 30 FPS cannot establish the p95 budget.
