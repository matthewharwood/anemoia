# Anemoia

This repository contains the native campaign and Studio, browser First Catch, authoring tools and field guides. Work on the requested surface. Keep the existing game playable from a clone without private media, provider sessions or a new generation.

## Visual production

- For a new scene, asset, storyboard, video reference, Tripo job or Blender transfer use [`$anemoia-3d-workflow`](.agents/skills/anemoia-3d-workflow/SKILL.md). Start at the requested stage. A DCC send goes from Studio in Chrome to the intended live Blender scene. Verify the import there before claiming delivery.
- For art direction, lighting, color or visual regressions use [`$anemoia-dreamcore`](.agents/skills/anemoia-dreamcore/SKILL.md). Use it within the workflow at still and motion approval, then for runtime comparison. Ordinary gameplay, documentation and tooling changes need neither skill unless they affect these surfaces.
- Preserve the fitted Grove look. Apply the display grade once, after tonemapping. The browser extracts math from `assets/shaders/grade.wgsl`. Check `web/src/render/native.ts` when changing it. The historical Dreamcore shader is a reference. Keep camera, pose, material, lighting and grading differences separate.
- Scope uploads, paid jobs and edits to what the user requested. Keep originals, provider receipts, raw takes and comparisons under ignored paths such as `output/`, `reference/` and `captures/`. Never commit secrets or temporary download URLs. Track reviewed runtime assets and their required source changes together.

The skill examples assume `uv` on PATH. In an older Windows terminal, if `Get-Command uv` fails and `$env:LOCALAPPDATA\Workflow3D\bin\uv.exe` exists, use `& "$env:LOCALAPPDATA\Workflow3D\bin\uv.exe"` in its place. No global adjustments are needed.

## Gameplay research

- Before adding a finding, search the [gameplay notebook](docs/research.md) for the mechanic and inspect its evidence. Extend one stable note per question or finding across recordings. Link counterexamples and keep the observed result, design interpretation and next check distinct.
- At each research checkpoint, refresh the study exports and run `python tools/research/notes.py sync` from the repository root. Review the counts and query the affected notes. Keep private inputs and SQLite under ignored `output/`. Use the checked-in guide for the bulk format, consolidation and Windows Python commands.

## First Light issue tracking

For `prototypes/first-light`, use Linear MCP with the Arenic team (`ARE`) and the [First Light playtest](https://linear.app/harwood/project/first-light-playtest-ac40f5f9106f) project (`P-ARE-11`). Before writing, match the full URL to [PLAYTEST-03.md](prototypes/first-light/PLAYTEST-03.md) and resolve it on the connection that confirms Harwood, `ARE` and `P-ARE-11`. Use live Linear for current status. Dated playtest ledgers and local indexes describe prior builds.

### Finding answers in Linear

- Retrieve a known issue directly. For current work, filter by project and open status types (`triage`, `backlog`, `unstarted`, `started`). Start with identifier, title, status, priority, updated time and URL. Page through results and batch detailed reads for relevant IDs. Reuse unchanged metadata between reads.
- Before filing, search by player intent, route, input and symptom across open, completed and archived work. Check the original report, related issues, later decisions and evidence after the last closure. Reuse the matching issue. Explain a verified recurrence or unmet requirement when reopening. Link distinct findings separately.
- Lead with the current answer. Include the issue, candidate build, route, input, method, decisive comment permalink, remaining uncertainty and one next check. Distinguish a still, scripted input, physical hardware and player feedback. Reuse recorded decisions.

### Coordinating changes and verification

- Keep one publishing coordinator per issue across threads. Pass the verified build and evidence links to other reviewers and gallery authors. Keep typography and fallback results scoped to the tested build and samples. Recheck affected claims when the candidate changes.
- Work within the user's authorization. For authorized edits, preserve the original report and history. Refresh a short current answer when the conclusion changes. Reuse existing labels where applicable. Identify who owns the next check and whether it needs investigation, a retest, hardware, a player or a design decision. Group handoffs by active work, decisions for Matt and next playtest.
- Before posting or retrying, read the live issue and page through comments and attachments for existing markers and receipts. Keep Mira’s [per-change comments](.agents/skills/anemoia-ui-research/references/linear.md) and [visual evidence](.agents/skills/anemoia-playtest-evidence/references/linear.md). Verify writes by reading them back. Keep private captures and temporary URLs local.
- Reserve In Progress for active work. Keep pending verification visible. Use `Related to ARE-…` in PR descriptions when the link should leave status unchanged. Mark Done only after checking the current candidate against the original acceptance criteria, required evidence and later feedback.

## First Light navigation

In `prototypes/first-light`, A confirms the focused action and B goes back one view or cancels an in-progress selection. Enter or click and Escape provide the same paths. Tab cycles actionable controls inside the current view. LT and RT change sections on screens with tabs. In battle, reserve X for capture, LT for the lantern or wax, RT for parry, LB for Flash, RB for assist or continuing, and Menu for pause. Display the binding that actually runs.

Push the caller’s page, filter, selected person or item and initiating control when opening a detail. Restore them on Back. Tabs are peers. A completed transaction may end a flow and must never replay on Back. Keep focus inside modal dialogs. A press begun on a disappearing view cannot activate its replacement. Keep quantity badges separate from the confirmation cue.

## Ownership and checks

- RustRover is the default IDE for our projects. Use its LSP and project search features to check code quality. If either is unavailable, report the limitation and identify the checks you used instead.
- Start with [README](README.md), then [architecture](docs/architecture.md), [authoring](docs/authoring.md) or [First Catch](docs/first-catch.md) as relevant. [The atlas](atlas/features.csv) includes proposals. Check the game before treating them as implemented.
- Preserve `assets/world.ron` card UUIDs, entry and exit keys, conditions, explicit traversal and save compatibility. Preview with `--card Grove`, `--first-catch --window`, Studio's sandbox or a separate test save. Normal campaign play autosaves. Studio can edit the checkout in place.
- Use the locked project version of Bevy for acceptance. Native cards load uncompressed self-contained GLB scene 0 and own their camera and lights. The browser has its own compressed assets and shared rules bake. Check dependent bakes after changing geometry, encounter tracks, lighting or shared Rust rules. Review existing inputs before running generators that overwrite files.
- Match verification to the change. For Rust run `cargo fmt --all -- --check` and relevant `cargo test --release --locked` tests, adding `--features editor` for Studio. For world or asset changes run `cargo run --release --locked -- --validate-world` and exercise the affected shot in game. For browser changes use the locked `web/` scripts and inspect a real frame. See [verification](docs/verification.md) for matched color and timing checks.
- Report the tested build, visible result, evidence paths, regressions and missing inputs. Distinguish a still or rehearsal from controllable gameplay, and a repeatable render from a measured match to the source film.
