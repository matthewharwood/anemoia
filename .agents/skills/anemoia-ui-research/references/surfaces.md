# Anemoia interface checks

Start with the repository's `AGENTS.md` and `README.md`. Use the section for the requested game or tool. Treat `atlas/features.csv` as proposals until confirmed in play. Paths start at the repository root unless a section names another working directory.

Identify the executable or browser route, platform, build, save fixture and entry path before transferring a finding. Where a trace is available, give the originating interaction one stable ID. Relate physical edges, logical input, UI passes, target identity, command, domain commit and first visible result to that ID. Keep repeated passes and derived captures separate from distinct player actions. Mark any unobserved links.

## First Light

Work in `prototypes/first-light/`, a separate Cargo workspace. Read its `README.md`, `DESIGN.md`, `PLAYTEST-03-AUDIT.md`, `PLAYTEST-03-REFERENCES.md` and the latest playtest ledger. Earlier captures and counts describe their own builds.

### Find the playable states

- Cross-check `Panel` and `Action` in `src/desktop.rs` against `src/ui/mod.rs`, `src/ui/pointer.rs`, `src/controls.rs` and the live targets collected by `src/exercise.rs`. Compare reachable states with `src/scenario.rs`, `src/proof.rs` and `src/proof/film.rs`. A named still can miss a transition, a warning or an entire branch.
- Trace New Game and Continue through town, pond, people, formation, equipment, crafting, construction, family, practice, travel, battle, return, journal, map, history and controls. Include alternate recruits, locked and empty states, long lists, drag and cancel, pause, Auto, defeat, repeat, receipts and reopening. Check the world HUD and temporary messages over moving backgrounds.

### Interaction requirements

- A, Enter and click confirm the intended action. B and Escape cancel a pending selection or return one view. Tab cycles actionable controls within the current view. Confine modal focus. LT and RT switch peer tabs.
- Restore the caller's page, filter, person or item and initiating control on Back. Never replay a completed transaction. Hold A across defeat, release on the report and verify that opening the log requires a fresh press. Check that quantity badges and confirmation cues stay separate.
- In battle, X captures, LT uses the lantern or wax, RT parries, LB uses Flash, RB assists or continues and Menu pauses. Switch devices mid-flow and compare each prompt with its actual binding.

### Collect evidence

Build with `cargo build --release --locked`. For each revision copy `target/release/first-light.exe`, `assets/` and `content/` together into a fresh ignored `scratch/` subdirectory. Run these examples from that copy. Its adjacent content keeps saves and evidence local. Preserve each size's proofs before rerunning them.

```powershell
.\first-light.exe --preview party --size 1440x900
.\first-light.exe --offscreen --proof all --size 1280x720
.\first-light.exe --offscreen --proof film-sela --size 2560x1020
.\first-light.exe --offscreen --exercise-reports --size 3440x1440
```

Inspect the rendered states at compact, wide and ultrawide sizes. `--preview` is a controllable rehearsal. Exercise real progression in the disposable copy with `--profile review --seed 7`. Run `--exercise`, `--exercise-venn`, `--exercise-pad`, `--exercise-equipment`, `--exercise-reports` and `--exercise-roads 0` separately for their input paths. Inspect `evidence/input-*/` traces alongside `evidence/offscreen/` images. Synthetic events cannot establish physical controller comfort. Use `--exercise-copy` only on a copied, compatible home visit. See `PLAYTEST-05.md` for replay and GPU checks.

## Native campaign and Studio

Read `docs/architecture.md` and `docs/verification.md`. For root native commands append the listed flags to `cargo run --release --locked --`. Archive existing fixed-name captures before rerunning.

- **Campaign.** Inspect `src/runtime.rs`, `src/map.rs`, `src/map/atlas.rs` and `src/story.rs`. Use `--card Grove --window` for temporary play or `--window --save <fresh-path>` for persistence. Compare discovered and traversed exits, gated prompts, atlas browsing, pointer release and checkpoint recovery. The atlas only inspects rooms. `--walk-route` injects input and `--exercise` poses the camera. Root `--proof` and `--check` hide UI. Capture visible gameplay separately.
- **Studio.** Follow `docs/authoring.md` and `src/editor/`. Copy `tests/first-route.ron` to a fresh file under `captures/`. Run `cargo run --release --locked --features editor -- --editor --world <copy>`. Check stack, floor, layout, scene, inspector, validation, undo, F5 preview and unsaved close. Replace `--editor` with `--editor-check` for scripted checks that save a temporary document and capture `captures/studio-*.png`. Imports write to the asset tree, so test them in a fully disposable project.

## First Catch

Follow `docs/first-catch.md`. Trace `src/collection.rs`, `src/first_catch/hud.rs`, `src/first_catch/play.rs`, `web/src/main.ts` and `web/src/render/pocket.ts`. Test approach, loan, selection, single-click catch, handoff and reward, including repeated clicks, look drag, reset, subtitles and browser touch and settings.

- Native free play uses `--first-catch --window`. Compare with `--first-catch-walk` and guided `--first-catch-check` frames under `captures/first-catch/`.
- In `web/` use `npm ci`, `npm test`, `npm run build` and `npm run dev -- --port 5173 --strictPort`. With that server running, use `npm run playtest` and `npm run test:lesson` in a second terminal. Inspect live Chrome frames in landscape and portrait alongside `web/playtest/` evidence.

## Grove Expedition

Use `docs/expedition.md`, `src/expedition.rs`, `src/first_catch/expedition.rs`, `src/first_catch/expedition/hud.rs`, `web/src/expedition.ts` and `web/src/expedition-hud.ts`. Trace actual keyboard and HUD events in each client. First Light's expedition belongs to the separate prototype above. Verify controller support and bindings independently in each build.

Compare lead, route, stop rule, camera and speed. Read the journal during combat, hold and resume, spend or gift the cup, recall or lose, claim once and reopen the receipt.

- Native `--expedition-check` skips saves and pointer input. Inspect `captures/expedition/`. Live `--expedition --window` rejects `--save` and writes its own journal. Use an isolated user environment or a fresh process-local `LOCALAPPDATA` directory on Windows.
- In a fresh browser context open `/?expedition`. From `web/` against the running server use `node tools/expedition/play.mjs play`, then replace `play` with `retry`, `paths`, `impacts` or `bench` as relevant. Verify return to First Catch. Native and browser journals are independent.

## Repository acceptance

Use RustRover project search and LSP on the relevant manifest. Report unavailable checks and the substitutes used. In the affected Rust workspace run `cargo fmt --all -- --check` and relevant `cargo test --release --locked` tests, adding `--features editor` for Studio. Validate world or asset edits with `cargo run --release --locked -- --validate-world` and play the affected shot. Preserve card UUIDs, keys, conditions, explicit travel and save compatibility. Check dependent browser bakes before accepting shared changes. Inspect inputs before regeneration. Preserve the single post-tonemapping Grove grade.

For gameplay findings follow `docs/research.md`. Refresh affected study exports and run `python tools/research/notes.py sync` at each checkpoint from the repository root. Review counts, `search` the mechanic and `show` existing evidence before adding a note. Extend one stable note per question, including counterexamples, observation, interpretation and next check. Sync and re-query after edits. Keep private inputs and SQLite under ignored `output/`.
