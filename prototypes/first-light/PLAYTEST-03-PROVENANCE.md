# First Light · Playtest 03 build record

[Issue audit](PLAYTEST-03-AUDIT.md) · [Detailed ledger](PLAYTEST-03.md) · [Verification totals](evidence/third-20261229/release/verification.json) · [IDE checks](PLAYTEST-03-TOOLS.md)

## Exact build

Paths below are relative to `prototypes/first-light`. All digests labelled SHA-256 cover file bytes. Times in command records are UTC. The local package folder uses the desktop clock.

| Object | SHA-256 |
|---|---|
| [Source manifest](evidence/third-20261229/release/source.sha256) with 157 inputs | `f6a22560503dc781fa8cc23276f278f485c4d1b0ed53d098821af12a2e2841f4` |
| [Private source archive](evidence/third-20261229/release/source.zip) | `afa7920daf07573c6a352832682c1420b8eac94006a6a2693bea055398d89d58` |
| [Windows release game](target/portable-20261229-131553-948/First%20Light/FirstLight.exe) and each extracted FirstLight.exe | `b9e8b07c027b6b5ee02ad8937ab8b0bc89d4a9aae12ce0e5c75c230593fb62c9` |
| [Portable ZIP](target/portable-20261229-131553-948/ANEMOIA-First-Light-Windows-x64.zip) | `04d3fa42897a2384fe9c7382129c6b20b1707b344266f873c8a1e82f05dd36e5` |

The starting Git HEAD was `633b554bb28119654ba3ae56d3a41ee39a7b1c5e`. The prototype is untracked in this checkout. The parent crate also uses local changes in src/lib.rs and src/expedition.rs. **The source manifest digest identifies this revision.** Checking out HEAD alone would miss it. No commit or publication was made.

[build.json](evidence/third-20261229/release/build.json) gives the toolchain and Git state. The manifest takes the prototype sources, content, assets, tests, build and launch files, locked dependencies manifest, packaging inputs, the parent manifest and the seven parent Rust sources from Cargo’s dependency record. The archive keeps their repository-relative paths. It contains no private profiles. Its source manifest sorts paths ordinally, with a lowercase SHA-256, space, asterisk, slash-delimited name, and LF per file, in UTF-8 without BOM. [source-check.ps1](evidence/third-20261229/source-check.ps1) checked the workspace and archive against it [before](evidence/third-20261229/release/checks/before.txt) and [after](evidence/third-20261229/release/checks/after.txt) the final suite.

[Pack.ps1](Pack.ps1) used the locked release with Cargo offline. The [pack log](evidence/third-20261229/logs/package-test03.txt), [archive inventory](evidence/third-20261229/logs/zip-inventory.csv) and [extraction check](evidence/third-20261229/logs/extracted.txt) cover 75 files. An initial archive guard matched the parent folder named scratch in the extraction path. Testing the ZIP entry names directly and comparing every extracted file to its packaged counterpart passed. The ZIP has no saves. The unpacked game has a separate resume copy, added after packaging.

## Test executables

The game executable, the Rust test harnesses and the screenshots are different objects. [tests.jsonl](evidence/third-20261229/release/checks/tests.jsonl) records the working directory, Cargo binary, arguments, UTC bounds, exit code, log SHA-256, game SHA-256 before and after each check and individual absolute paths and SHA-256 values of the harness binaries. [check.ps1](evidence/third-20261229/release/check.ps1) checked the same source revision on both sides of the run. Rust 1.99.0-nightly (daf2e5e1), x86_64-pc-windows-msvc, Bevy 0.20.1. A rebuild in a different path or toolchain can produce a different EXE digest.

| Target | Passed | Evidence |
|---|---:|---|
| Library | 3 | [Simulation tests](evidence/third-20261229/release/checks/all.txt#L3) |
| Main binary | 58 | [Native tests](evidence/third-20261229/release/checks/all.txt#L14) |
| Eight integration targets | 54 | [Campaign 9, deep wood 7, lantern wood 5, long play 4, playtest 02 8, playtest 03 10, pond 7, settlement 4](evidence/third-20261229/release/checks/all.txt) |
| GPU continuity, excluded by default and invoked separately | 1 | [Log](evidence/third-20261229/release/checks/gpu.txt) · [clock](evidence/third-20261229/release/transitions/continuity.csv) · [9 s video](evidence/third-20261229/release/transitions/continuity.mp4) |

The main invocation passed 115 and skipped the explicit GPU target. The separate pass brings the total to **116**, zero failures. The GPU test used 540 consecutive samples. The largest adjacent mean absolute RGB change was 12.967/255 at frame 120. Formatting and Clippy with warnings denied both exited zero. [Issue checks](evidence/third-20261229/release/issue-checks.json) record 69 references by test name and final-log line. They include shared tests. They are not another 69 passes.

## Native walkthroughs

Each label in [walk.ps1](evidence/third-20261229/release/walk.ps1) extracts the same ZIP afresh, checks the executable, runs it offscreen and writes commands.jsonl plus a hash.txt in SHA-256 sum format. [collect.ps1](evidence/third-20261229/release/collect.ps1) checks the process result and copies only review material. Each link under **Process** identifies the actual EXE path in that disposable extraction, input arguments, timing, build identity and log hash. Photo counts below come from the harness. Additional death or transition frames can be saved separately. Frame totals measure processed frames during the walkthrough, not a continuously recorded user video.

| Walk | Input and setup | Size | Frames | Photos | Process |
|---|---|---|---:|---:|---|
| [nella](evidence/third-20261229/release/nella/events.txt) | New visit, Nella first | 1280×720 | 59,021 | 112 | [Invocation](evidence/third-20261229/release/nella/commands.jsonl) |
| [venn](evidence/third-20261229/release/venn/events.txt) | New visit, Venn first | 2560×1020 | 55,411 | 112 | [Invocation](evidence/third-20261229/release/venn/commands.jsonl) |
| [pad](evidence/third-20261229/release/pad/events.txt) | New visit, simulated controller | 2560×1020 | 29,020 | 64 | [Invocation](evidence/third-20261229/release/pad/commands.jsonl) |
| [report](evidence/third-20261229/release/report/events.txt) | Held and fresh buttons across defeat | 2560×1020 | 12,413 | 21 | [Invocation](evidence/third-20261229/release/report/commands.jsonl) |
| [gear](evidence/third-20261229/release/gear/events.txt) | Stocked party, simulated controller | 2560×1020 | 10,212 | 32 | [Invocation](evidence/third-20261229/release/gear/commands.jsonl) |
| [gear-small](evidence/third-20261229/release/gear-small/events.txt) | Same controls, compact | 1280×720 | 13,179 | 32 | [Invocation](evidence/third-20261229/release/gear-small/commands.jsonl) |
| [gear-wide](evidence/third-20261229/release/gear-wide/events.txt) | Same controls, ultrawide | 3440×1440 | 8,358 | 32 | [Invocation](evidence/third-20261229/release/gear-wide/commands.jsonl) |
| [dawn](evidence/third-20261229/release/dawn/events.txt) | Disposable six-trip save | 2560×1020 | 3,596 | 22 | [Invocation](evidence/third-20261229/release/dawn/commands.jsonl) |
| [grove](evidence/third-20261229/release/grove/events.txt) | Earlier pending return | 2560×1020 | 4,858 | 24 | [Invocation](evidence/third-20261229/release/grove/commands.jsonl) |
| [light](evidence/third-20261229/release/light/events.txt) | Earlier Light visit | 2560×1020 | 4,983 | 22 | [Invocation](evidence/third-20261229/release/light/commands.jsonl) |
| [wood](evidence/third-20261229/release/wood/events.txt) | Earlier Wood visit | 2560×1020 | 5,270 | 22 | [Invocation](evidence/third-20261229/release/wood/commands.jsonl) |

All eleven ended in PASS, over 206,321 rendered frames with 495 scheduled photos. Keyboard and mouse events or Bevy RawGamepadEvent input entered the native renderer. The stock scenario is a fixture. The two new visits and new controller route exercise progression. This work does not measure the physical grip, latency, device detection or comfort of an actual gamepad.

Other runs used [world validation, a 55-stop / 2,468-input replay and staged pictures](evidence/third-20261229/release/gallery/commands.jsonl). The [replay](evidence/third-20261229/release/gallery/run.ron) matched. [622 scene samples](evidence/third-20261229/release/gallery/) cover 1280 × 720, 2560 × 1020, 3440 × 1440 and a smaller group at 1440 × 900. [17 timed native sequences](evidence/third-20261229/release/motion/commands.jsonl) produced [3,900 decoded frames](evidence/third-20261229/release/motion/decode.csv) at 1920 × 800, 30 fps, with a clock CSV per sequence. Video samples are timed renders. The gallery samples specific states. The controller event logs demonstrate actions. The 36 counted game launches cover the 11 walks, 8 gallery/validation/replay processes and 17 sequences. Private save preflight checks and Cargo tests are outside that count.

The [opening clock](evidence/third-20261229/release/motion/opening.csv) reaches the final camera pose at the first sample after 4.55 s, frame 137 at 4.567 s. The [frame and title code](src/ui/dawn.rs#L223) begins the inset frame after 4.61 s and title after 4.80 s. They disappear by 7.96 s before narration at 8 s. [Opening clip](evidence/third-20261229/release/motion/opening.mp4) · [six timing samples](evidence/third-20261229/release/previews/film-opening.jpg).

## Controller focus

The final [720p checksum explanation](evidence/third-20261229/release/gear-small/hash-info.txt) names the executable, raw-byte SHA-256 and exact manifest. Compare [compact](evidence/third-20261229/release/previews/final-a-small.jpg), [wide](evidence/third-20261229/release/previews/final-a-wide.jpg) and [drag and release](evidence/third-20261229/release/previews/final-a-drag.jpg) crops. Their original PNGs and timelines are in the run folders above. In the [defeat run](evidence/third-20261229/release/report/events.txt) the input held through the fall was released without activating the focused log. At 88.68 s a fresh A opened the log. B at that tab showed the return review at 91.20 s and cancelling restored focus at 92.15 s. After going home and reopening, the same trace appeared at 108.56 s. That separates controller behavior from the unknown button pressed during Matt’s recorded session.

## Harvest audit

[The field logic](src/simulation/track.rs#L178) accepts a single timely command during the two-second noncombat stop. The valid input interval is tick 24 through 59 inclusive at 60 Hz. At tick 60 an unattended stop grants two base materials. A timely stop also gets exactly one roll for an extra item. A 65% chance applies to that roll, not to all materials or all runs.

The key combines the save seed, trip ID, floor, section and a fixed harvest salt. [Stream::forest and below](src/domain.rs#L576) use a deterministic fixed-width stream. The bounded sampler rejects the incomplete remainder before taking modulo 100. Values 0–64 pay and 65–99 miss. The turn affects the material. It is absent from the roll key. Three directions on the same seed, trip and stop therefore share one opportunity. Only the timed flag and settled outcome need to persist.

- [End-to-end sample](tests/playtest03.rs#L186) used seeds 0 through 47 at the first stop. It explicitly compared the three sequences. **32/48** paid, 66.67%. These were 48 distinct opportunities, 144 direction evaluations. The denominator is visible in the [actual output](evidence/third-20261229/release/checks/all.txt).
- [Isolated settlement check](src/simulation/track.rs#L328) used 32,768 distinct deterministically spaced seeds over 17 trip IDs, 300 floor values and sections 0/2. This tests the payout function, not 32,768 complete runs. [21,384 paid](evidence/third-20261229/release/checks/all.txt#L8), 65.259%, over 98,304 directional evaluations. Each bucket appeared. Roll 64 paid in 299 cases and 65 missed in 310. No odds were changed.
- [The timing check](tests/playtest03.rs#L608) also covered ticks 23, 24, 59, 60 and 61, Auto, duplicate input, saving before the input and saving after the input before settlement. [A timed controller attempt](evidence/third-20261229/release/gear/events.txt) used LT at 46.42 s. [Bonus](evidence/third-20261229/release/gear/13-harvest.png) and [three mint](evidence/third-20261229/release/gear/14-timed.png) show the same attempt. The subsequent fight is a separate encounter.

## Save continuity

[The comparison](evidence/third-20261229/release/saves.csv) gives exact paths, starting hashes, after hashes, frozen copies, UTC and results. All ten were unchanged, including the three previous portable paths and seven older archived test inputs. These are ten paths, some containing identical data. All loaded in memory. Four disposable continuations performed real saves and reopens, Grove 2→3 trips, Dawn 6→7, Light 2→3 and Wood 3→4. [The new launch folder](evidence/third-20261229/release/continue.json) has a byte-identical copy of the six-trip Dawn input with two companions and 43 events. No seven-trip test state was copied into the launch folder. New Game allocates another visit. Starting or continuing the new build can change its own local saves.

## Earlier evidence and preview failures

[Earlier executable index](evidence/third-20261229/release/earlier-executables.csv) identifies the 35 prior hash files, each matched to its original executable by an identical log and verified by fresh SHA-256. See [the previous compact run](evidence/third-20261229/accepted/gear-small/hash-info.txt). Its executable began CF12679E. Adding two test cases caused a new build digest. The full release walks above use the packaged B9E8B07C executable and the frozen source revision. The earlier files are kept for comparison.

Two Sharp preview calls failed while inspecting the earlier [Battle log Next button](evidence/third-20261229/accepted/report/09-fresh-a.png). A 468 px SVG caption was too wide for the 445 and 430 px thumbnail requests. These were derived review images. The native walkthrough had passed and the source PNG remained intact. The helper now clamps its label to the requested width. Both [445](evidence/third-20261229/release/previews/next-445.jpg) and [430](evidence/third-20261229/release/previews/next-430.jpg) retries passed. [Wider preview](evidence/third-20261229/release/previews/next-608.jpg) · [dimensions](evidence/third-20261229/release/previews/verified.txt) · [same view in the packaged game](evidence/third-20261229/release/report/09-fresh-a.png). A later shell display of the motion CSV requested too many characters from a short line. Reading both complete rows succeeded.

## Recheck locally

Run these read-only checks in PowerShell 7 from the prototype directory. The first two assume the original working paths and test executables still exist. The third [checks the local evidence](evidence/third-20261229/release/evidence-check.ps1) against `release/evidence.sha256`, including the individual PNGs, clips, event logs, original playtest stills and audit files.

```powershell
$proof = 'evidence/third-20261229'
& "$proof/source-check.ps1"
node "$proof/release/verify.cjs"
& "$proof/release/evidence-check.ps1"
Get-FileHash -Algorithm SHA256 -LiteralPath 'target/portable-20261229-131553-948/First Light/FirstLight.exe'
```

To run again in fresh output directories, choose unused names. The walk requires the preserved ZIP. The saves route also requires the private frozen inputs. The test script sets Cargo offline and uses the installed locked toolchain. The scripts reject existing destination names.

```powershell
& "$proof/release/check.ps1" -Name 'repeat-01'
& "$proof/release/walk.ps1" -Label gear-small -RunSuffix '-repeat-01'
```

[All labels](evidence/third-20261229/release/walks.json) · [Playback index](evidence/third-20261229/index.html) · [Edge test](evidence/third-20261229/release/viewer-b/result.json) · [desktop capture](evidence/third-20261229/release/viewer-b/gear.png) · [phone-width capture](evidence/third-20261229/release/viewer-b/mobile.png). The initial browser test cleared search by filling the input and then sent a navigation arrow while the input retained focus. Exiting search with Escape fixed the test. Edge subsequently exercised 309 evidence controls across 28 issues without a failed request or external fetch. These were 280 distinct media paths, with some evidence shared.
