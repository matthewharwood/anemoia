# Anemoia

Handmade first-person vignettes on a sparse city map and a 255-level tower. The runtime and native Studio share a Bevy 0.20.1 renderer, a world format, and the same travel and story rules. Each card occupies one address. A 9.1 m room and a 30 m forest cost one cell each.

- [Build a fourth card in Studio](docs/authoring.md)
- [World design, Rust types and runtime ownership](docs/architecture.md)
- [Verification, timings and asset recipes](docs/verification.md)
- [The playable world](assets/world.ron) and [Blender scene generator](tools/interiors.py)
- [Eight field guides](atlas/README.md) and the [320-entry design register](atlas/features.csv)
- [Expedition playtest, controls and research questions](docs/expedition.md)
- [Gameplay research notebook, bulk import and trend queries](docs/research.md)

## Play First Light on Windows

Open [Play.cmd](prototypes/first-light/Play.cmd) or run `cargo run --release --locked --manifest-path prototypes/first-light/Cargo.toml` from the repository root. The [First Light chapter](prototypes/first-light/README.md) has its own build and saves. The [Lantern Ward roster](prototypes/first-light/roster/README.md) is a separate design study.

## Try the expedition

Start a separate visit in the Grove with `cargo run --release --locked -- --expedition --window`. In the browser, choose **? → Begin an expedition** in First Catch or open the development address with `?expedition`. **Space** departs or holds the wheel, **C** cycles through shoulder, first-person and overhead views, and **J** opens the field journal. Expedition uses its own save. The standard campaign and First Catch still open as before.

## Start on Windows

Clone this repository to a writable folder. Keep `assets` and `web/public` in place. The game, Studio and field-guide reader work from the checked-in files without the production recordings, Blender or any provider keys.

```powershell
git clone https://github.com/matthewharwood/anemoia.git
cd anemoia
```

For **First Catch**, install Node.js 26 and use PowerShell from the repository root. The last command opens the self-contained game in your default browser. Use Chrome or Edge with hardware acceleration enabled.

```powershell
cd web
npm.cmd ci
npm.cmd test
npm.cmd run portable
cd ..
Start-Process .\output\first-catch\Anemoia.html
```

For the **full native campaign and Studio**, use 64-bit stable Rust with the MSVC toolchain, Visual Studio C++ build tools and a Windows SDK. Run each launch command separately. The world check reads the local game assets without opening a window.

```powershell
cargo run --locked --release -- --validate-world
cargo run --locked --release -- --window
cargo run --locked --release --features editor -- --editor
```

To start directly in the Grove, use `cargo run --locked --release -- --first-catch --window`. Open `atlas\reader\index.html` for the eight field guides. The shell packaging scripts build macOS apps only.

## First Catch in the Grove

For a quick start, build the self-contained browser game with Node.js and npm. The reviewed build used Node 26.

```sh
(cd web && npm ci && npm run portable)
```

Open `output/first-catch/Anemoia.html` in Chrome. On Apple silicon, `bash tools/first-catch/package.sh` builds **Anemoia - First Catch.app** in the same folder. Both open the forest on a fresh visit and leave the campaign save alone. Turn on sound for Venn and Nella. Press **R** for the 94-second walk, **H** to start over or **V** to toggle subtitles.

Drag down to see your hands, bare legs and feet in the clover. Click a patch of ground to walk, or click the copper butterfly to follow her. When Nella offers the glass, click the jar, select it in your pocket and click the butterfly. She'll wait. One click starts the whole catch. Click Venn to hand it back, then take Nella’s empty jar.

```sh
# Native standalone
cargo run --locked --release -- --first-catch --window

# Browser development
cd web
npm ci
npm run dev
```

See [First Catch](docs/first-catch.md) for the dialogue, interaction design, Blender rehearsal and tests. The [Last Stop notes](docs/last-stop.md) describe an earlier 45-second visit that ended when the collectors arrived.

## Start the native game

Use Cargo below to run the current campaign, including First Catch. Run `tools/package-mac.sh` to build **target/Anemoia.app** and **target/Anemoia Studio.app** on macOS. Running Studio from this checkout edits the project in place.

```sh
# Play the current project directly
cargo run --locked --release
cargo run --locked --release -- --window

# Launch the native editor
cargo run --locked --release --features editor -- --editor

# Visit the current Grove with campaign exits and a temporary checkpoint
cargo run --locked --release -- --card Grove

# Check references and rebuild both local apps after editing
cargo run --locked --release -- --validate-world
tools/package-mac.sh
```

To record the 40-second travel walkthrough at `captures/First-passage.mp4`, follow [Recordings](docs/verification.md#recordings).

The first graphics launch may take a moment for shader compilation. The bundles are signed locally for development. Distribution would require separate signing and notarization.

## First passage

1. In **The Lensmaker**, approach the brass viewing glass on the desk. Look at it and press **E** to equip it.
2. Walk through the illuminated teal arch to the right. In **The Grove**, follow the butterfly for the optional collecting lesson. To continue to the tower, walk straight between the large trees and press **E** at the ring of light with the viewing glass equipped.
3. In **The Orrery**, approach the instrument and press **E** to read its lunar dial. Turn around and use the door behind you to descend.
4. You arrive facing the city. Turn around and use the nearby ring again to see the solar dial. Descend once more and follow the path straight to the far ring for the city.

You can leave the city without the glass. If you do, the tower gate stays hidden. Turn around at the initial grove arrival and use the city ring to go back. The basement is reserved for later writing.

| Input | In play |
|---|---|
| Click or drag in the Grove | Walk, collect or give with a click. Drag to look |
| I or 2 in the Grove | Select the borrowed jar |
| Click or start walking indoors | Capture the mouse |
| WASD | Walk. Move the mouse to look indoors |
| Shift or Control indoors | Walk faster or inspect slowly |
| E | Use a passage or hotspot in reach |
| M | Open or close the discovery atlas |
| R in the Grove | Follow the 94-second collecting lesson |
| V in the Grove | Toggle subtitles |
| WASD during a replay | Take over the current camera position between interactions |
| H or Home | Return to the current card’s first entry |
| Escape | Close the atlas, cancel a walk or release the pointer |
| F3 | Show frame rate, position, focus and aperture |
| F5 in Studio | Play the selected card or end the sandbox |

The map reveals visited rooms and discovered passages. A known exit gets a destination once traversed. Click a floor, drag the stack to orbit, Shift-drag to pan, and scroll to zoom. Selecting a room inspects it. Movement between rooms always uses an authored exit.

## Checkpoints

The campaign autosaves at arrivals and story or discovery changes. On Windows the save is `%LOCALAPPDATA%\Anemoia\campaign.ron`. On macOS it is `~/Library/Application Support/Anemoia/campaign.ron`. To move a save, close the game and copy the file into the destination folder before launching. Relaunching restores the last named arrival and keeps the visit count. For a second run, supply a separate path.

```sh
cargo run --locked --release -- --save "$HOME/Library/Application Support/Anemoia/second.ron"
```

Studio, F5, direct card previews, camera captures, and test walks leave the campaign alone. A custom `--world PATH` is isolated unless you also specify `--save PATH`. An incompatible checkpoint is left intact. Recover the matching document or choose a new save path.

## What a clone contains

The two lockfiles, the authored world, the field guides and the runtime assets in `assets/` and `web/public/` travel with the source. The browser includes the small compiled rules module so it can start without Rust. Rebuild it with `(cd web && npm run volumes)` after changing the shared Rust rules. This needs the `wasm32-unknown-unknown` target.

Builds, local saves, capture footage, delivery receipts, private studies and provider sessions stay on the production machine. The [rehearsal instructions](docs/first-catch.md#rebuild-the-blender-rehearsal) recreate the editable First Catch scene from a clone. The [earlier film tools](tools/reels/README.md) use additional local source footage.

## Working in the repository

The hand-authored world is independent of Rust compilation. Edit the RON in Studio or a text editor, validate it, then run the game. The editor is compiled behind the `editor` feature. Rebuild after changing Rust, embedded camera keys, grove placement, or the indirect light atlas. Use the release profile for visual work and timing.

```sh
cargo fmt --all -- --check
cargo test --release --locked
cargo test --release --locked --features editor
cargo clippy --release --locked --all-targets --all-features --no-deps -- -D warnings
tools/package-mac.sh
tools/check-cards.sh
```

This is the three-card playable foundation for a longer game. The launch route demonstrates loadout, hidden access, return-dependent lighting and geometry, spatial sound and saved discovery. No future floor or story order is generated automatically.
