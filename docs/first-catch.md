# First Catch

[Build and play](../README.md#first-catch-in-the-grove) · [Storyboards](../art/jar/storyboard.md) · [Rebuild the rehearsal](#rebuild-the-blender-rehearsal)

One of the collectors’ butterflies got loose. The copper rings on her wings identify her all the way from the moss to Venn’s hand. Nella lends you a jar tied with a rose ribbon. Bring it back filled and she gives you a different jar with a mint ribbon, empty and yours to keep.

## Play

Run `(cd web && npm ci && npm run portable)` from the repository root. Open `output/first-catch/Anemoia.html` in Chrome with hardware acceleration. The first click enables browser sound. On an Apple silicon Mac, `bash tools/first-catch/package.sh` creates a locally signed **Anemoia - First Catch.app** alongside the HTML.

1. Drag down until both feet are in view. Click the ground to walk or click the butterfly to follow her to the clearing. Approach the snail to open the shell.
2. Click the jar Nella holds out. Your right hand takes it. The rose ribbon distinguishes this loan from the other jar by her side.
3. Click the jar in the pocket at the upper left. The selected jar stays below your line of sight. Click the butterfly once. You can do that on the way to the fern or wait until she lands. Your character walks into reach and lifts the glass around her.
4. Turn back and click Venn. She takes the jar and the live butterfly. Nella raises the second jar. Click it to keep it.

There is no deadline or drag gesture for the catch. Dragging looks around. A click beyond arm’s reach queues the walk and interaction together. **I** or **2** selects the jar. **Enter** activates the current target. **V** toggles subtitles, **H** resets the visit and **R** starts the guided take. Move with **WASD** to explore on your own. In the browser, **?** opens controls and quality settings. Touch supports taps and a drag to look on the right.

The browser and standalone app start fresh on each launch. In the native campaign, the Grove reads and writes the existing progress model. The viewing glass returns to the equipped slot after the exchange if it was equipped before the loan. The reward stays in your inventory. There is no second quest here.

## One camera, 94 seconds

The walk runs at one continuous pace. The timestamps below describe the guided route. In free play, proximity, clicks and the end of the current animation determine progress.

| Time | Look for | What advances |
| --- | --- | --- |
| 00:00–00:06 | The wing passes over both feet. At 00:03.9 both hands, knees and feet share the frame. | The player looks down over an embroidered ivory hem. The bare feet plant against the terrain. |
| 00:06–00:32 | The butterfly leads around the trunk. Notice the dew fern now. | The guide travels ahead of the player. The fern is the landmark for the return. |
| 00:32.59–00:43.92 | A seal opens in the shell. Venn and Nella walk out. | The player enters the encounter volume once. The stationary snail’s foot, head and tentacles remain. |
| 00:44.04–00:54.43 | “One of our butterflies got out.” Nella offers the rose jar. | Click at 00:52.17. The grip settles before the loan appears in the pocket. |
| 00:54.43–01:08.53 | The pocket becomes active. Follow the same insect back to the fern. | Select at 00:57.18. The jar stays out of view until the butterfly click. |
| 01:08.53–01:10.57 | The rim passes the wing at about 01:09.63. | One click drives the complete scoop. The butterfly settles inside the transparent jar. |
| 01:10.57–01:23.78 | Walk the filled jar back to Venn. | Click Venn at 01:21.69. The player lets go as her grip closes. |
| 01:23.78–01:34 | The live catch stays in Venn’s jar. Nella offers the mint one. | Click at 01:28.35. The empty jar is yours at 01:30.45. The film holds long enough to see both. |

[Dialogue and timings](../assets/encounters/first-catch/speech.json) · [Original board](../art/jar/storyboard.md) · [Shot prompts](../art/jar/sequence.json) · [Rehearsal](#rebuild-the-blender-rehearsal)

## How the interaction works

The pure Rust [collection rules](../src/collection.rs) supply both the Bevy game and the [browser WASM module](../web/tools/volumes.rs). The player has one lesson slot. Each click must match the current state. Repeated clicks cannot add another butterfly or another reward. Only the four reach animations advance on elapsed time.

| What the player sees | State | Pocket | Required input |
| --- | --- | --- | --- |
| Guide and carriage | Waiting | Clear | Approach the snail |
| Jar extended | Offered | Clear | Click glass |
| Fingers closing | Receiving | Clear | None for 2.26 s |
| Loan in pocket | Borrowed | Rose | Select pocket |
| Guide flying or perched | Equipped | Selected | Click butterfly |
| Jar rising | Catching | Selected | None for 2.03 s |
| Butterfly inside | Filled | Occupied | Click Venn |
| Collector taking weight | Returning | Occupied | None for 2.09 s |
| Mint ribbon extended | Reward | Clear | Click second jar |
| Empty jar changing hands | Taking | Clear | None for 2.10 s |
| Empty jar kept | Complete | Mint | Free exploration |

The native inventory uses `jar.loan`, `jar.copper-butterfly` and `jar.empty`. The `grove.await-gift` checkpoint preserves an unclaimed reward. The `grove.first-catch` flag prevents a duplicate reward. The browser visit holds its state in memory.

- [Navigation](../web/src/game/approach.ts), [target picking](../web/src/game/picking.ts) and [lesson direction](../web/src/game/lesson.ts) handle the approach, hover, queued click, speech and inventory prompts.
- [Traveller](../web/src/encounter/traveller.ts) and [native gait](../src/first_catch/gait.rs) keep the body attached to the camera and the feet attached to the ground. The player is an adult high elf. A sleeveless ivory tunic covers the hips and upper thighs. Both arms and hands are bare. The shins and feet appear when she looks down.
- [The exchange](../web/src/encounter/collection.ts) moves the two props through grip anchors. Wrist rotations pass through an intermediate pose to avoid flipping the palm near a half turn. The guide stays the same size through the rim.
- [Bevy](../src/first_catch.rs) loads the set and poses. [Free play](../src/first_catch/play.rs) samples the matching portions of the performance as actions occur. The camera and locomotion respond to player input. The guided recording follows a fixed path.
- The [Grove grade](../assets/shaders/grade.wgsl) and [air shader](../assets/shaders/air.wgsl) are the colour reference. The [browser implementation](../web/src/render/native.ts) reads their shared arithmetic directly. The supplied Dreamcore guide informed the match. A second display grade would lift the shadows twice. The films carry BT.709 primaries and matrix with the sRGB transfer curve.

## From references to the game

The [art folder](../art/jar) contains the illustrated boards and shot sequence. The table also lists local production material used during development. The earlier [Last Stop](last-stop.md) supplied the Grove, the stationary carriage, Venn and Nella. Reusing this geometry preserves the terrain, tree positions and walkable scale.

| Stage | What to open | What it establishes |
| --- | --- | --- |
| Design | [Storyboard](../art/jar/storyboard.md) and [still images](../art/jar/boards) | An adult high elf with bare arms and feet, an ivory tunic, the jars, the escapee, the exchange. Use *finish* as the reward reference. *reward* was an earlier discarded trial. |
| Movement | Local MiniMax H3 studies in `art/jar/tests/` | Eight short image-led references through ElevenLabs. Inspect *step*, *offer*, *capture* and *finish* for timing, and *elf*, *hand*, *vessel* and *stride* for model views. |
| Speech | Local voice takes and [chosen lines](../assets/encounters/first-catch/speech.json) | Two readings of each line, plus two takes of the revised return instruction. The selected performances drive jaw motion and the captions. |
| Models | Local exports in `art/jar/source/` | Tripo v3.5 generated four PBR sources. The elf uses two angles. The other inputs cover the hand, the foot and the glass. |
| Clean geometry | [Blender modelling script](../tools/first-catch/atelier.py) | The body, digit controls, hollow glass and four moving wings. The small butterfly uses a purpose-built rig so its wings can fold through the neck. |
| Animation | [Rehearsal builder](../tools/first-catch/rehearse.py) | A 30 fps, 2,820-frame rehearsal with camera, markers, five armatures, packed textures and 17 sound strips. Scrub frames 118, 1586, 2089, 2119, 2479 and 2730. |
| Delivery | [Game assets](../assets/encounters/first-catch) and [browser assets](../web/public/stop) | Native glTF, a 30 Hz animation bake with an endpoint at 94 seconds, and compressed WebGL assets. The films sample the live scene at 60 Hz. |

The project already has a measured environment and character skeletons. Blender ran headlessly through its Python API. Hand, foot, wing and prop controls were built for this interaction. No extra world reconstruction, generic auto-rig or replacement HDRI was used. The rehearsal simplifies vegetation and lighting. Use the two game renderers to judge the final colour. The H3 studies have more detail in the skin, glass highlights and undergrowth than the live game. Page 13 of the storyboard compares the handoff across all three stages.

The game and the Blender rehearsal can be rebuilt without repeating any paid generations.

## Rebuild

Run from the repository root. The working environment used Apple silicon, Blender 5.1.2, Chrome with WebGL 2 and floating-point render targets, a Rust toolchain with `wasm32-unknown-unknown`, Node 26, FFmpeg, jq and Python 3.13. The Python audio and film tools use NumPy and SoundFile. The book needs ReportLab, pypdf and the installed PP fonts named in [book.py](../tools/first-catch/book.py).

### Run the existing build

```sh
cargo run --locked --release -- --first-catch --window
# Temporary Grove visit with campaign exits
cargo run --locked --release -- --card Grove
# The web development server runs in its own terminal
(cd web && npm ci && npm run dev -- --port 5173 --strictPort)
```

### Rebuild the Blender rehearsal

Use the checked-in runtime assets to recreate `art/jar/rig/The Lesson.blend`. The builder writes a new scene at that path. Save any hand edits separately first. This route works without the provider exports, a running server or a render account.

```sh
B=/Applications/Blender.app/Contents/MacOS/Blender
(cd web && npm ci && npm run rehearse)
"$B" --factory-startup -b -t 6 --python-exit-code 1 -P tools/first-catch/rehearse.py
ANEMOIA_PROOFS='113 1234 1392 1586 2078 2132 2730' \
  "$B" --factory-startup -b 'art/jar/rig/The Lesson.blend' -t 6 \
  --python-exit-code 1 -P tools/first-catch/proof.py
```

### Rebuild edited assets

This authoring pass also needs the private Tripo inputs in `art/jar/source/`, the original voice takes in `art/jar/tests/` and the foley in `output/reels/112/porchlight/foley/`. Keep the server running during the browser-driven exports. Skip these steps if using the delivered bake. Save any hand-edited Blender work under a separate name before regenerating the files.

```sh
B=/Applications/Blender.app/Contents/MacOS/Blender
bash web/tools/first-catch/stage.sh hand elf vessel foot
"$B" --factory-startup -b -t 6 --python-exit-code 1 \
  -P tools/first-catch/atelier.py -- hand walker vessel copper save
node web/tools/first-catch/pack.mjs Hand Walker Vessel Copper
.venv/bin/python tools/first-catch/voices.py
(cd web && npm run volumes && npm run motion && STAGE_ONLY=1 node tools/export-stage.mjs && \
  node tools/first-catch/bake.mjs && npm run rehearse)
"$B" --factory-startup -b -t 6 --python-exit-code 1 -P tools/first-catch/rehearse.py
ANEMOIA_PROOFS='113 1234 1392 1586 2078 2132 2730' \
  "$B" --factory-startup -b 'art/jar/rig/The Lesson.blend' -t 6 \
  --python-exit-code 1 -P tools/first-catch/proof.py
```

For timing or pose changes with identical topology, `(cd web && POSES_ONLY=1 node tools/first-catch/bake.mjs)` updates the pose data. Rebuild the rehearsal and both packages after changing the source. The sound preparation reads seven selected takes and foley from the earlier Porchlight work.

### Package and test

```sh
cargo fmt --all -- --check
cargo test --release --locked
cargo test --release --locked --features editor
cargo clippy --release --locked --all-targets --all-features --no-deps -- -D warnings
cargo clippy --release --locked --all-targets --no-deps -- -D warnings
bash tools/first-catch/package.sh
APP='output/first-catch/Anemoia - First Catch.app'
codesign --verify --strict "$APP"
"$APP/Contents/MacOS/Anemoia - First Catch" --first-catch-check
"$APP/Contents/MacOS/Anemoia - First Catch" --first-catch-walk
(cd web && npm run volumes && npm test && npm run portable && npm run playtest)
bash tools/first-catch/portable.sh
(
  export GROVE_URL="file://$PWD/output/first-catch/Anemoia.html"
  cd web
  npm run test:lesson
  TARGET_FPS=60 node tools/benchmark.mjs catch-wide 1920 1200 '' 94
  TARGET_FPS=60 node tools/benchmark.mjs catch-tall 1080 1920 '' 94
)
```

### Record another take

Use an empty directory for a new recording. Leave Chrome hardware acceleration enabled and allow several gigabytes of free space. The capture runs a fixed number of simulation steps per output frame. Export speed is independent of live frame rate.

```sh
mkdir -p tmp/first-catch
D=$(mktemp -d "$PWD/tmp/first-catch/film.XXXXXXXX")
(cd web && PRESET=medium CRF=15 node tools/record.mjs \
  "$D/Anemoia - First Catch - MacBook.mp4" 1920 1200 60 94)
(cd web && PRESET=medium CRF=15 node tools/record.mjs \
  "$D/Anemoia - First Catch - Portrait.mp4" 1080 1920 60 94)
bash tools/first-catch/native.sh "$D/Anemoia - First Catch - MacBook.mp4" \
  "$D/Anemoia - First Catch - Bevy.mp4"
```

The native movie reads Bevy’s own 1920 × 1200 render target. Its sound comes from the wide game’s matching 48 kHz stereo mix. Portrait is a separate 1080 × 1920 render with its own framing. The capture tools record a single camera with the in-engine cursor, pocket and dialogue. No generated clip is inserted.

For an approved replacement, keep the three masters and two browser `.frames.json` files together in `output/reels/112/first-catch/`. Run the steps below after moving the approved files into that folder. The review script checks the previous review hashes before overwriting them. The Figma backup imports into a design page and recognises an existing edition. The PDF and Figma storyboard both have 71 links.

The production book also needs local motion studies and a delivery receipt at `output/reels/112/first-catch/checks/drive.json`. Its `files` array pairs each `path` with a review `url`. The four required filenames are `First Catch - MacBook.mp4`, `First Catch - Portrait.mp4`, `First Catch - Bevy.mp4` and `First Catch - Play.zip`. Keep the receipt and generated review links local.

```sh
.venv/bin/python tools/first-catch/inspect_film.py output/reels/112/first-catch/Anemoia*.mp4
bash tools/first-catch/review.sh MacBook Portrait Bevy
python3 tools/first-catch/book.py
node tools/first-catch/figma/check.mjs
.venv/bin/python tools/first-catch/verify.py
```

## Measured results

The private release checks and delivery receipts live in `output/reels/112/first-catch/checks/`. The following measurements are from the original production run.

All three runs used the same Apple M4 Max. Chrome targeted 60 fps with the offline HTML. The native test used an automated pointer route, uncapped rendering and a one-second warmup. The native route takes a shortcut to the clearing, so the frame rates describe different workloads. These numbers measure live playback. Encoding the film runs separately.

| Run | Render size | Samples | Frames per second | 95th percentile frame time |
| --- | --- | ---: | ---: | ---: |
| Chrome, wide | 1920 × 1200 | 5632 | 60.00 | 16.80 ms |
| Chrome, portrait | 1080 × 1920 | 5633 | 60.00 | 16.70 ms |
| Bevy, free play | 1920 × 1200 | 2967 | 100.88 | 14.52 ms |

- The **mouse route** starts in the Grove. The touch test takes control at Nella’s offer and waits 91 simulated seconds with the loan selected before tapping the butterfly. Both finish with one empty jar. Touch was tested in Chrome’s phone emulation. The Mac app finished the separate six-click route with `jar.empty`.
- The **camera** follows 120 simulation steps each second. Both framings passed the 5,640-sample continuity test at 60 Hz. At the opening, both planted feet stayed visible in 50 consecutive frames of the look down. The test traced a ray from the camera to the toes on each foot. The check flags jumps over 83 mm between samples for the camera, hands, insect and visible jars. It found none. The pocket hides the selected jar until the scoop begins.
- At 69.63 seconds the **butterfly** crosses the rim. From 69 seconds to the end, the 120 Hz clearance test checked 13,286,840 points inside the jar profile in each framing. The nearest wingtip had 1.88 mm to spare. No penetration was detected in those samples. The same guide is present at all 2,821 native animation keys.
- The browser test measures **gaze** and head turns from 01:19 to the end. The largest change in the simulated gaze offset between frames was 0.03% of the modelled eye socket radius across both collectors. In the native animation, the largest local head turns were 0.39 rad/s for Venn and 0.34 rad/s for Nella.
- **Blender** matched 92 sampled poses. Each master and each Drive review decoded to 5,640 frames at 60 fps. All six files run for 94 seconds with continuous presentation times and no identical adjacent frames. Every review retains its master’s decoded stereo audio.

The hand and foot materials use the same [surface functions](../assets/encounters/first-catch/visitor.wesl) in both builds. Nail beds, creases and the subtle change in colour over knuckles follow landmarks on the original meshes. Changes to the hand or foot topology may require new measurements. Check the opening, the catch and the last handoff in both formats after editing the rig.
