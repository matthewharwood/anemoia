# Expedition in the Grove

A playable research build for **ANEMOIA**. The question is how much someone can leave to the party, look away, then reconstruct when they return. The Rain Arcade proposal in the [atlas](../atlas/brief.md) supplies the cup and the decision to give away a sound. The observation study informed the timing, repeat controls and return flow. All characters, encounters and art here belong to ANEMOIA.

## Try a visit

The [research notes](expedition-research.md) and [Figma field study](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=21-43) separate observations in Dragaea from features implemented in ANEMOIA.

Native uses the existing Bevy 0.20.1 campaign renderer. From the repository root run `cargo run --release --locked -- --expedition --window`. The browser uses the existing First Catch renderer. Choose **? → Begin an expedition**, or visit `/?expedition` on the development server. In the browser journal, **First Catch** returns to the original visit. The standard game does not require a private film, source model, provider account or new export.

Try the first trip at normal speed. Watch one ripple finish. Open the journal during the second, then deliberately hold the wheel. Resume, leave the cup untouched until the party returns, and give the rain **before** collecting the brass. Go back one destination to check the clearing. Try again with a different leader and lift the cup during a fight.

| Input | Effect |
| --- | --- |
| Space | Depart, hold, resume or claim, according to the current state. |
| L | At camp, rotate the lead. The order changes who attacks first and who draws most blows. |
| R | Set one guardian, three guardians, or the nine-find bag as the stopping rule. |
| A / D | At camp, cycle through unlocked places. Clearing a guardian unlocks the next. |
| U | Polish the lens. Each rank adds two damage to each ally's strike. The eight purchases cost 12 to 47 brass in steps of five. |
| E | Lift during an active or held fight. Each finished ripple grants 12 guard for this fight, up to 84. This spends the cup. |
| G | At the return, give an unused three-ripple cup to the place. The gift is remembered once per destination. A pair of cups appears beside the path. |
| B | Before the guardian, cycle Auto, Spring and Lantern. The default route proceeds even when nobody makes a choice. |
| X | Escape at any point while running or held. Keep all completed finds, pending brass and bestiary progress. Unfinished fights pay nothing. |
| J | Open or close the field notes, bestiary and previous receipt. Reading leaves the simulation running and the last three events visible. |
| C | Cycle over-the-shoulder, first-person and top-down. These are fixed battle cameras. |
| T | Cycle ×1, ×2 and ×4 simulation speed. |
| Esc | Close the journal. In native play, Esc with the journal shut saves and exits. |

The on-screen actions are also clickable. Each run has a scout, a sentry and a guardian. Party health persists until a new run starts. Guard resets at each crossing. Scouts award 2 brass, sentries 4 and guardians 9, multiplied by the route number. Each win contributes one find. Three successful runs currently fill a bag exactly. In this version capacity and three runs differ only in the stop message. A defeat, manual recall, full bag and reached target lead to separate outcomes. Brass transfers once on claim. The previous receipt stays readable until a new claim replaces it.

The three pulses last 5, 4 and 3.5 seconds at ×1. An explicit hold discards the partial pulse and keeps complete ones. Relaunch resumes in a held state from the last saved snapshot. There is no offline simulation. The browser tab stops advancing when hidden. Native and browser journals are separate and local to the device. Native uses `%LOCALAPPDATA%/Anemoia/expedition-v1.ron` on Windows or `~/Library/Application Support/Anemoia/expedition-v1.ron` on macOS. The browser key is `anemoia.expedition.v1` within the current origin. Moving a portable file or switching browser profiles may give it a new store. A malformed record produces a warning and disables saving for that session.

## What each choice changes

| Ally | Health | Regular action | Leading |
| --- | ---: | --- | --- |
| Venn | 126 | 9 damage and 4 guard | 7 guard |
| Nella | 92 | 8 damage and 7 healing to the living ally missing the most health | 12 healing |
| Copper | 74 | 16 damage and another 6 on alternating dives | 41 ticks between turns while alive, down from 49 |

**Route choice.** The fork takes effect on arrival at the guardian. Spring restores up to 18 missing HP to the most wounded living ally. Lantern grants 20 guard. The next run starts on Auto. The recent event history reports what actually changed.

**Bestiary.** Each cleared scout, sentry and guardian counts once for that family. At 1 win the bestiary reveals scout targeting. At 3 it reveals the guardian's tactic. At 6, every strike gains two damage against this family. A gift and a completed run are tracked separately.

**Reading a hit.** The three recent events show actual changes. For example, “Guard −7 · Venn −5 HP” means the party used seven guard and Venn lost five health on the same blow. “Guard −20 · Venn safe” means no HP was lost. A line starting with “Surge” identifies guard removed by the tortoise before damage. These descriptions come from the expedition simulation. No Dragaea damage rule is assumed.

Scouts usually aim at the lead. Sentries cycle through positions. Guardians add a distinct rule. Each row below shows the lowest lens rank that produced a first-run victory on Auto while saving all three ripples for a gift, with no manual escape or prior family wins. The simulation is deterministic. Player success rates remain unmeasured.

| Place | Guardian | Rule | Venn | Nella | Copper |
| --- | --- | --- | ---: | ---: | ---: |
| First light | Bristleback | Every second attack gains 8 damage | 0 | 0 | 0 |
| The rain arcade | Cistern tortoise | Every second surge clears guard | 0 | 0 | 0 |
| A drowned school | Blue absentee | Roll call cycles through party slots | 0 | 0 | 0 |
| The bell orchard | Mileworm | Damage increases by 2 each round | 0 | 0 | 0 |
| The night train | Salt walker | Targets the last slot first | 1 | 0 | 1 |
| The paper sea | Broad atlas | Repairs 13 health every other turn | 1 | 2 | 5 |
| Houses of snow | Eaves stag | Halves the first volley except Copper's attack, gains 4 damage | 2 | 3 | 5 |
| The last window | Morning cat | Below half health adds 15 damage | 3 | 5 | 8 |

The difference between Copper and Venn on later routes is large. Check whether people can predict the risk before spending brass. Compare one change at a time. A useful first comparison is the same destination, rank and lead with the cup saved versus lifted at the guardian.

## Research protocol

1. Give the player a goal such as bringing something back from the rain arcade. Allow an unprompted first attempt. Record the chosen lead, stop rule, lens rank, camera and playback speed.
2. During a second visit, have them read the field notes, then look away briefly. Ask what changed, what the party kept and what remains theirs to decide. Record their exact answers before explaining the controls.
3. Observe an early return and a completed trip separately. Ask how many guardians fell and how much brass is already spendable. Check the answers against the return screen and the receipt.
4. Offer a revisit after both branches. Record whether the player notices the cups unaided. Ask what the cups mean. Repeat in the other cameras, varying the first camera across participants.
5. Log mistaken actions and time to recover. Separate a missed cue, an unexpected rule and a deliberate choice. Do not infer intent from cursor position. The game sends no research telemetry.

The study motivating these tests shows a temporary lineup change lasting 1.8 seconds, a one-second win banner followed by two seconds of loot, a result behind an open information panel and a defeat followed by a completion summary. These observations motivated a persistent outcome with a separate manual claim. The wheel, lead modifiers and gifts are original hypotheses. Automated playthroughs establish behavior. Comprehension and appeal still need participant feedback.

## Implementation and verification

- [Shared Rust rules](../src/expedition.rs) run at 60 simulation ticks per second. [Native integration](../src/first_catch/expedition.rs) uses the Grove, its grade, the First Catch rig targets and isolated expedition journal. No card IDs or campaign transitions change.
- [Browser integration](../web/src/expedition.ts) runs the same rules via the [WASM entry points](../web/tools/expedition/kernel.rs). The browser reads 48 original 32-bit fields, six receipt fields, the path, an event count and three four-word entries. It accepts earlier 48- and 54-word saves. Changes to the layout require updating [the adapter](../web/src/game/expedition.ts), tests and save migration together. Rebuild with `web/tools/expedition/build.ps1` on a machine with the installed nightly compiler, rust-src and vendored dependencies. The checked-in WASM runs without these tools.
- [Guardian source](../tools/arcade/bosses.py), [cup source](../tools/arcade/cups.py) and [stage data](../assets/arcade/stages.json) feed both renderers. Run `node tools/arcade/check.mjs` to verify the eight guardian exports. Use [the original verification protocol](verification.md) for Grove comparisons.
- Run `cargo fmt --all -- --check`, `cargo test --release --locked`, `cargo run --release --locked -- --validate-world` and `cargo run --release --locked -- --expedition-check`. The last command uses a hidden 1920 × 1200 window, captures all guardians and times three consecutive blocks of the opening trip. Each view has 72 warm-up and 360 measured intervals. It drives actions directly, bypassing the native pointer. Simulation advances one tick per rendered frame for repeatability. Timing uses wall-clock intervals.
- In `web/` run `npm test` and `npm run build`. To create a self-contained copy opening straight into the research mode, run `node tools/portable.mjs ../output/expedition/Research.html --expedition`. With `GROVE_URL` pointing at that copy's file URL, run `node tools/expedition/play.mjs play`, `node tools/expedition/play.mjs retry` and `node tools/expedition/play.mjs bench`. Set `TARGET_FPS=60` to enforce the browser timing thresholds. Also test the standard First Catch route on the development URL.
- For the optional branch, run `node tools/expedition/play.mjs paths` in `web/`. To examine the same guardian at each camera angle, run `node tools/expedition/guardians.mjs`. For native, set `ANEMOIA_GUARDIAN_MATRIX=1` on the expedition check only. These checks start from the actual simulated party state after the first two fights, with Venn leading, lens rank equal to the zero-based stage index, no previous family wins and Auto selected.
- From the repository root, `node web/tools/expedition/matrix.mjs output/balance.csv` exercises 5,832 combinations of destination, lead, rank, stop rule, route and cup policy. The gift runs also compare one-tick and four-tick batches. This checks deterministic outcomes independently of rendering.
- Run `node web/tools/expedition/presence.mjs output/presence.json` to compare direct and held escapes at every live tick in a three-run sample and measure how long a trail result stays in the event list. Against the local browser build, `node web/tools/expedition/play.mjs impacts` checks full and partial guard, reload and the tortoise's surge.
- The optional [frame reviewer](../tools/review-recordings.mjs) reads closed research segments and staged production media from ignored local paths. Each receipt records coverage, timing and content hashes. It is independent of the shipped builds.

## Boundaries of this build

All eight destinations currently reuse the Grove clearing with weather changes. Scouts and sentries use smaller versions of their guardian. The campaign still contains the Lensmaker, Grove and Orrery. Combat poses adapt the existing visitor rigs. Dedicated motion passes, independent environments and lesser creatures, travel, roster recruitment, item management, a quest economy, the tinker handoff scene and authored return visits remain open. The field guides contain proposals. This experiment does not mark them implemented or replace the main campaign.
