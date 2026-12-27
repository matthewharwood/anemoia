# Verification and asset recipes

These checks run on macOS with Rust, the locked Cargo graph, Xcode command line tools, and a 2× Retina display. The game reads local assets. Blender, Python and FFmpeg are only needed for regeneration or recording. Keep the screen unlocked, the test windows visible and the game focused during the input walk. A locked screen stalls the walk and blackens window captures.

## Release checks

```sh
cargo fmt --all -- --check
cargo clippy --release --locked --all-targets --no-deps -- -D warnings
cargo clippy --release --locked --all-targets --features editor --no-deps -- -D warnings
cargo test --release --locked
cargo test --release --locked --features editor -- --nocapture
tools/package-mac.sh
tools/check-cards.sh
```

On December 25, 2026 the release builds passed these checks on an Apple M4 Max. There were 24 player tests and 27 tests with Studio enabled, including the same 24. Both ad hoc signatures passed strict verification. The packaged world had three cards, four directed passages and zero structurally unreachable cards.

### What the automated checks cover

- The graph fixture creates 100,000 cards across every tower level and 99,999 directed links. The editor-enabled test run spent 61.80 ms generating and compiling it, then 3.20 ms finding a path of 100,000 vertices. This measures a synthetic chain of blank rooms. It excludes asset decoding, UI painting and story search.
- The map tests place a hidden basement under the same X/Z as the city and tower. Neither the basement floor nor a target address reaches the chart before arrival. Two input regressions cover overlapping prompts, vertical reach and camera resets across walk triggers.
- Studio tests feed egui pointer presses, movement and releases. They exercise card creation, relocation, undo, prop movement, blocker drawing, destination picking and saving. The packaged Studio check uses a copied project, imports a GLB and Ogg, captures the unsaved close request, then plays a fourth card. It verifies that the original world document stays unchanged.
- The game first rejects a missing model during validation. The recovery test then intentionally tries that broken route. The active city, camera, inventory and checkpoint survive. Two further runs use the same temporary save and verify the previously equipped glass and visit count.
- `--walk-route` injects keyboard and mouse input into the running game. It covers about 36 m, visits all four passages, reads both dials, opens and closes the atlas and returns to the city. It leaves the player's save alone.
- `--exercise` instead places the camera at specific test points for repeatable asset, interaction and screenshot checks. Three loops cover 19 arrivals. Use `ANEMOIA_CYCLES=5 tools/check-cards.sh game` to change the repetition count. Use `tools/check-cards.sh studio` to run only the disposable authoring exercise.
- The fixture in `tests/first-route.ron` preserves the test route when the project is edited. The package script also validates the actual editable world and the game's own copy from outside the project directory.

### Residency measurements

In the three-loop run, each settled sample had one card root and one gameplay camera. The following counts come from Bevy's entity, mesh and image stores and its audio players, sampled 50 frames after control returned. They were identical on every visit. The numbers support stable scene ownership over this route and do not measure GPU allocation in bytes.

| Card | Arrivals | Entities | Meshes | Images | Audio players | Activation range |
|---|---:|---:|---:|---:|---:|---:|
| The Lensmaker | 4 | 654 | 90 | 26 | 1 | 0.1–4.9 ms |
| The Grove | 9 | 10,520 | 639 | 19 | 8 | 4.1–8.0 ms |
| The Orrery | 6 | 622 | 72 | 20 | 1 | 4.6–5.4 ms |

Activation measures the main-thread scene swap after preparation, including the release of the previous card. For the grove, the median request-to-activation time including the outgoing fade was 173.4 ms. The incoming fade and settling frames follow activation. Full observations for this run are in `captures/timing-refactor/cycles.log`. The most recent run writes `captures/cycles.log`.

## Visual and timing checks

```sh
uv venv --python 3.13
uv pip install -r tools/requirements.txt
export APP="$PWD/target/Anemoia.app/Contents/MacOS/Anemoia"
tools/record.sh proof bench panel
"$APP" --equipped --panel >captures/equipped-panel.log 2>&1
.venv/bin/python tools/check-grove.py --baseline captures/card-baseline
tools/reference.sh "$HOME/Downloads/spaces.mp4"
.venv/bin/python tools/compare.py
open captures/compare.html
```

The regression script needs a folder of pre-change `ref-*.png` frames captured by `--proof`. The local baseline and reference movie frames are in ignored directories. Keep them outside the replacement capture paths when running a fresh comparison. The comparison page uses the local reference frames and renders.

- `--proof` captures 19 portrait images at 720 × 1280. `--check` emits five quick checks. These captures suppress the gameplay layers and UI.
- `--bench` and `--panel` measure a scripted grove walk after 72 warm-up frames. They record 360 frame intervals with the event loop and synchronization included. The full-screen drawable on this machine is 3456 × 2160. The offscreen camera renders a 3456 × 2234 target and takes a screenshot during warm-up. This tests the panel's full pixel count independently of window presentation.
- `--equipped` on either timing mode includes both authored grove gates. Benchmark control bypasses interactive discovery, prefetch and the HUD. These figures describe the grove camera path rather than every possible room or live input scenario.
- Frame intervals are stored in `captures/frame-times.csv`, `panel-times.csv` and their `equipped-` variants. Re-running a mode replaces its local artifacts.

### Observed rendering results

The 19 replay stills were compared in 40 × 40 pixel blocks. Against the stored `captures/card-baseline`, the highest frame-median ΔE00 was 0.061 and the highest frame's 95th percentile was 0.301. Against the build before the refactor of December 25, 2026, they were 0.021 and 0.110. The existing grove therefore passes the regression check of 1.0 and 3.0 respectively. The separate match to the actual source movie is still approximate. The median across 8,532 matched blocks was 9.28 ΔE00 against a goal below 5. The hand region and final dissolve are excluded from the movie comparison. The regression check includes all 19 frames.

The refactor removed work that the picture does not show. The air pass reads its sunbeams from a baked texture and takes a density sample every half metre, up to 26. Ambient occlusion uses two slices instead of three. The grass matches the depth its prepass wrote, so the GPU skips hidden blades. These are median GPU times over five alternating runs of each build at 3456 × 2234, scaled to a common GPU clock.

| GPU work per frame | Before | After |
|---|---:|---:|
| Air | 5.70 ms | 2.16 ms |
| Opaque geometry | 4.92 ms | 3.76 ms |
| Ambient occlusion | 2.76 ms | 2.03 ms |
| All passes | 19.10 ms | 13.20 ms |

The scripted walk then ran four times per build in alternating order. Each cell covers 1,440 frames. All data is in `captures/timing-refactor/`.

| Offscreen walk, 3456 × 2234 | Before | After |
|---|---:|---:|
| Mean, without gates | 30.33 FPS | 38.40 FPS |
| 95th percentile, without gates | 44.04 ms | 38.16 ms |
| Mean, with gates | 27.84 FPS | 34.41 FPS |
| 95th percentile, with gates | 44.83 ms | 40.89 ms |

The Mac had an almost empty battery and a 60 W charger during these runs, which held the GPU clock down for both builds. Earlier that day the older build averaged 43 FPS in the same mode. Repeat the test on full power before judging the 33.3 ms frame budget, which an average over 30 FPS does not guarantee. The last full-screen run, also from before the refactor, averaged 42.64 FPS with a 95th percentile of 28.71 ms. It is saved in `captures/timing-final/`.

### Full-screen input walk

The signed game from before the refactor also ran the input-driven route at 3456 × 2160 on the primary display. The timing instrument associates wall-clock intervals with the active card during player control. This includes the prompt, conditional layers, prefetch, collision and movement. It excludes loading fades and the open atlas.

| Room | Frames | Mean FPS | 95th percentile |
|---|---:|---:|---:|
| The Lensmaker | 525 | 118.20 | 8.99 ms |
| The Grove | 383 | 48.03 | 25.30 ms |
| The Orrery | 547 | 108.86 | 17.16 ms |

The local receipt is `captures/walk-hardware.log` with `captures/walk-hardware.csv`. Run `target/Anemoia.app/Contents/MacOS/Anemoia --walk-route` for a new pass. It writes `captures/walk-times.csv`. Add `--window` for a smaller development window.

## Recordings

```sh
.venv/bin/python tools/route-film.py
tools/record.sh movie tour
.venv/bin/python tools/film.py
```

The route film uses a 24 Hz simulation, records actual rendered frames and logs camera positions. Its stereo mix uses the local ElevenLabs ambience and steps, with footfalls placed at 66 cm of cumulative walking distance. It includes no music. The output is `captures/First-passage.mp4`. The capture is for reviewing the route. Use the timing commands for real-time performance.

The two grove-only recordings use the original 360-frame replay and a separate scripted 360° walk. They write `captures/Anemoia.mp4` and `captures/Walkthrough.mp4`. The playable scene has spatial emitters and live interactions.

## Regenerate assets

The repository includes the exported assets. Regeneration overwrites generated Blender projects, model exports, sound effects or fields. Preserve any hand-edited Blender files before running the corresponding generator.

```sh
BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
"$BLENDER" -b --factory-startup --python-exit-code 1 -P tools/interiors.py
"$BLENDER" -b --factory-startup --python-exit-code 1 -P tools/trees.py
"$BLENDER" -b --factory-startup --python-exit-code 1 -P tools/bounce.py
cargo run --release --locked -- --bake-grove
.venv/bin/python tools/audio.py
.venv/bin/python tools/interior_audio.py
```

- `tools/interiors.py` creates `art/interiors.blend` and separate models for the workshop, viewing glass, gate, observatory and both instruments. The geometry is grouped by material. `assets/world.ron` controls their placement, lights and conditions.
- `art/trees.blend` contains the tree, canopy, roots and suspended moss kit. `assets/cards/grove.json` is shared by placement, collision and bake tools. The indirect-light bake uses 25,600 directional probes, simplified ground and approximate trunk heights. The native bake writes terrain and a volumetric scattering field. Bevy supplies motion, contact, dew and plant geometry.
- `assets/camera.csv` stores spline keys, focus and aperture. The initial field of view is 1.12 radians vertically with a 28 mm virtual sensor height. The lens was fitted visually. The source supplies no calibrated lens metadata. The final 1.5 seconds keep the forest in place during the original scene transition. The hand is excluded.
- For a new grade fit, capture `ANEMOIA_NEUTRAL=1 tools/record.sh proof` from the project build, copy the neutral frames into `captures/neutral/`, and run `.venv/bin/python tools/grade.py`. The fit uses alternating frames and writes `assets/shaders/grade.wgsl`. Repackage and capture the graded results again.
- The original surface atlas and ImageGen notes are in `art/surfaces.png` and `art/surfaces.txt`. Bark and moss use separate 882 px textures. The local ElevenLabs source takes and prompts are in `art/`. The room tones and indoor steps were derived from those recordings. No account, network or new generation credits are required to run the game.
