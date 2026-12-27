# Anemoia · The Last Stop

> This page describes the earlier 45-second visit. Local exports in `output/last-stop/` preserve that version. The current source, build commands and server now open [First Catch](first-catch.md), the 94-second lesson in the same Grove.

The original delivery folder held `Anemoia.html`, `Anemoia-Grove-Mac.mp4` and `Anemoia-The-Last-Stop.mp4`. The editable scene was built under `art/encounter/motion/`.

Open the HTML in a browser with WebGL 2, floating-point colour targets and WebAssembly. It contains the game, models and sounds in one file. It works without a server or internet connection.

## Find the carriage

1. Walk straight between the trees, past the dew fern. At the bell, turn right. Follow the little brass moth into the clearing.
2. Approach the shell. Holding forward eases you to a stop. Look around freely. A new movement or a change in direction lets you keep walking.
3. Let Venn and Nella reach you. Step towards them again and they make room. Walk up the stairs, look down at the two cups, then look back out at the grove.

| Action | Control |
| --- | --- |
| Move and look | WASD and drag, or arrow keys to look. On touchscreens, move on the left and look on the right. |
| Change pace or brush the fern | Hold Shift to run, C to slow down, E to brush |
| Follow the path | R starts a 45-second guided walk. Move or turn to take over. |
| Restart this visit | H or Home |
| Pause and change graphics | ? or Esc. Choose Auto, High or Light. |
| Toggle sound, full screen or pointer lock | M, F or P |
| Inspect frame rate and position | F3 |
| Inspect the triggers and foot placements | F4 or **? → Inspect volumes** |

Sound unlocks on the first gesture. The web edition runs this one encounter in the Grove. It leaves the native Bevy campaign, its travel rules and the player's save untouched. The browser draws the entire scene in 3D. Only the two linked recordings use video.

## Stage the reveal

The [Grove layout](../assets/encounters/grove.json) uses metres and seconds. Its origin is the centre of the grounded snail at `[12.4, 0.14, -5.75]`. In the shell's coordinates, +Y is up, +X is screen right when facing the door and +Z points out of the door. A −90° yaw sends local +Z towards world −X. The shell spans 7.2 m. The fork extends the walk inside the same forest by moving two trunks and adding eight ferns.

| Gate | Space and size | Result |
| --- | --- | --- |
| `wayfinder` | A box at the fork, half extents 0.95 × 1.45 × 1.85 m | A bell sounds and the moth leads the way. Approaching from another angle still works. |
| `approach` | An upright cylinder centred at `[0, 1.35, 4.95]`, radius 4.22 m, half height 1.55 m | The first crossing starts the reveal and sets the two paths from the visitor's bearing. |
| `aisle` | A 0.976 m radius cylinder relative to the midpoint of the final marks | After the greeting, the next approach makes each passenger take two steps aside. |

Time starts at the arrival crossing, wherever the player came from. At 0.46 s a point of light spreads over the front of the shell. At 2.04 s the round opening is clear and a refracting film draws away. The rest of the shell, foot, head and feelers stay. Two passengers turn from the table, rise from 2.62 s and start walking from 3.78 s. Their timings are staggered. They reach a silent greeting at about 11.32 s on the front approach. The shell remains open. Only resetting the visit rearms it.

[Walk](../web/src/game/walk.ts) advances at 120 Hz. [Passage](../web/src/game/track.ts) plans individual contacts across the landing, each tread and the terrain, then bends two lanes towards the visitor. [Performer](../web/src/encounter/performer.ts) solves the poses against those marks. The same contact times drive footsteps. The camera stays in the player's hands. The optional guide concatenates [the native camera](../assets/camera.csv) and [the new approach](../assets/encounters/approach.csv) and trips the same gates.

## Reuse a volume

![Volume inspector showing the two passengers on the steps and their planned routes on the overhead map](last-stop-volumes.png)

In the inspector, green means the visitor is inside. The blue and pink dots trace Venn's and Nella's planned foot placements. Each dot brightens when the boot lands. The map shows shell-local coordinates. F3 shows world coordinates.

Edit a centre, radius or margin in the layout, run the dev server and walk through the outline with F4. Change one parameter at a time. A margin is extra distance needed to **leave** a trigger. It prevents repeated firing from small movements at the boundary. Place a trigger where the visitor has a clear view and room to stop. Keep the physical collider separate so a trigger can sit in open air.

The [Rust kernel](../src/volumes.rs) clips a movement segment against a sphere, a finite upright cylinder or a yawed box. A fast crossing can emit enter, trigger and exit in one update. The [WebAssembly adapter](../web/tools/volumes.rs) uses that same Rust file. [SpatialGate](../web/src/game/volume.ts) keeps per-visitor state and applies a once-per-visit or repeat policy. A cooldown only qualifies a new entry. Remaining inside never fires a timer.

```ts
// Create one instance per visitor when the card loads. Reuse the loaded sweep function.
const bell = new SpatialGate(sweep, {
  id: 'hollow.bell',
  shape: 'sphere',
  center: [0, 1.2, 3],
  radius: 1.8,
  margin: 0.15,
  policy: 'repeat',
  cooldown: 3,
})

// Each fixed update, pass the previous and current eye in the same local space.
bell.move(from, to, seconds, (edge, id) => {
  if (edge === 'trigger') ring(id)
})
```

For a teleport, pass the destination twice. Call `reset()` for a fresh visit. Bind a new gate to its own action in the walk controller. The shell sequence itself assumes one opening per visit, even though the geometry and event logic support repeat events.

### Edit in Blender

`LastStop.blend` contains a 15-second study at 60 fps with the seating, carriage, animated Boolean opening, feeler and head shape keys, two rigs and the camera. Press Space or jump to the timeline markers. Enable overlays and collections **06 Volumes** and **07 Foot contacts**. Move the shapes in metres, keeping cylinders round and boxes upright. The aisle is measured from the final marks. Save a working copy.

From the project root, substitute the path of the edited copy. The exporter writes a separate proposal in `web/playtest/stage/grove.json`. Review its three volumes against the source layout and copy the changes you want.

```sh
"/Applications/Blender.app/Contents/MacOS/Blender" -b art/encounter/motion/LastStop.blend \
  --python-exit-code 11 -P web/tools/gates.py
```

The `Venn.glb` and `Nella.glb` files each carry three clips, **The Last Stop** (15 s), **Arrival** (12.5 s) and **Make room** (2.5 s). They preserve the central approach for editing. Live paths, hair, facial detail, refracted water, light fields, grass, sound and the final grade are supplied by the game. The Blender ground is the collision surface.

## Build and reproduce

Node 26 and the locked dependencies are sufficient for the web build. The baked content and WebAssembly kernel are included. No generation accounts are needed to play or build it.

```sh
cd web
npm ci
npm run check
npm test
npm run portable
npm run dev
```

The regular build writes `web/dist`. Portable also embeds all 35 assets into `output/last-stop/Anemoia.html`. A build replaces previous generated files. Save edited art and exports under a separate name before regenerating them.

| If you change | Run from web |
| --- | --- |
| Site JSON, camera, shader or TypeScript | `npm run portable` |
| Native Grove geometry, probes, sensor or lens constants | `npm run bake` with Cargo and the locked Bevy sources, then rebuild |
| Rust volume code | Install the Rust `wasm32-unknown-unknown` target, run `npm run volumes`, then rebuild |
| Source characters, shell or material sheets | `SCULPTS="$HOME/Downloads" npm run actors`, then rebuild |
| Editable motion or staging | With the dev server running, use `npm run motion` for both GLBs or `npm run stage` for those and the Blender 5.1 scene. Set `BLENDER` for a different executable. |

The [source study and material sheets](../art/encounter/) were made from the project's art direction and footage with ImageGen. To rebuild the actors, point `SCULPTS` at the local folder containing the private Tripo originals `Anemoia-Venn-source.glb`, `Anemoia-Nella-source.glb` and `Anemoia-LastStop-source.glb`. The production assets in [stop](../web/public/stop/) are reduced, weighted and textured for the browser. The spatial mix uses the project's existing Grove, room and ElevenLabs effects. No dialogue, music or extra video generation is required.

For repeatable testing leave the dev server running. For production, serve `web/dist` and set `GROVE_URL` to its loopback URL including the final slash. The recorder launches its own private server for the current production build. It needs Chrome and FFmpeg. It reads actual WebGL frames and reconstructs the same contact-driven soundscape at 48 kHz.

```sh
# In web, with Google Chrome installed
npm run playtest
npx playwright install webkit firefox
node tools/compat.mjs chrome webkit firefox
TARGET_FPS=60 node tools/benchmark.mjs final-1920 1920 1080 '' 46
node tools/gpu.mjs final-gpu-1920 1920 1080 '' 52
../.venv/bin/python tools/compare.py final-grade
CRF=16 PRESET=medium node tools/record.mjs playtest/portrait.mp4 1080 1920 60
CRF=16 PRESET=medium node tools/record.mjs playtest/desktop.mp4 1920 1200 60
```

## Production checks on December 26, 2026

The target for this encounter was 60 fps. Each pass ran the 45-second guide through the greeting, with one second of tail, on this Mac's M4 Max. Chrome 159 ran headless with GPU acceleration through ANGLE Metal at device scale 1. The measurements start after loading and shader warm-up. Each run recorded 2,754 frame intervals, checked wall time independently, retained its entire drawing buffer, and ended with exactly one arrival.

| Drawing buffer | Mean fps | 95th percentile interval | 99th percentile interval | GPU time across nine samples |
| --- | ---: | ---: | ---: | ---: |
| 1920 × 1080 | 60.0 | 16.7 ms | 16.8 ms | 1.43–3.63 ms |
| 2560 × 1600 | 60.0 | 16.7 ms | 16.8 ms | 2.44–5.59 ms |
| 3456 × 2234 | 60.0 | 16.7 ms | 16.8 ms | 4.75–9.99 ms |

The GPU column uses a separate WebGL timer query over 52 frames at each viewpoint. It measures GPU work, excluding display refresh. The frame intervals measure browser callbacks. Neither measures screen latency. Automatic detail starts with an 8.5 megapixel budget on desktop and 1.6 on coarse pointers. It responds to sustained slow frames and preserves simulation timing. No physical phone or lower-end GPU was benchmarked.

[The native shader adapter](../web/src/render/native.ts) takes the display correction and relighting math from the original WGSL. The build uses the Bevy tone map and exported light fields. The browser approximates occlusion, depth of field, vegetation and bloom. Comparing the first 15 seconds against 19 native captures at 720 × 1280 gave **1.253 median ΔE00** and **4.482 at the 95th percentile** across 10,944 patches of 40 × 40 pixels. Mean browser minus native RGB was (−0.12, 0.00, −0.41) on a 0–255 scale. The largest per-frame median and 95th percentile were 1.443 and 4.992. This exceeds the [native-to-native regression tolerances](verification.md) of 1.0 and 3.0. The original native rendering path remains intact. The new clearing has no corresponding native shot.

- The disconnected HTML reached the greeting with sound, no HTTP requests and no WebGL errors in Chrome, Playwright WebKit and Firefox. WebKit here is the Playwright engine, separate from a Safari or iPhone device test.
- Keyboard, mouse and emulated two-thumb input reached the encounter. The tests also cover tour takeover, both side approaches, cabin entry and retreat, and live portrait and landscape changes during the reveal.
- Eight consecutive return trips each ended at 262 geometries, 49 textures and 44 programs. The rig test checked both skinned bodies at 201 poses each. Planted soles were within 1 mm of their target heights to the nearest millimetre on the tested route.
- All 20 TypeScript tests, 28 standard Rust tests and 31 tests with the editor enabled passed. The editor suite includes the standard cases. The native world validator still finds three cards, four directed exits and zero unreachable cards. Both animated GLBs passed glTF validation without errors or warnings.

See the local run summary and file checksums in `output/last-stop/verification.json`. Raw measurements and screenshots stay under `web/playtest` locally. To regenerate the summary, repeat both timing commands with the other two sizes in the table, matching the width in the output names. After the offline, layout, colour and play tests, run `.venv/bin/python web/tools/report.py` from the project root with the final exports in place.
