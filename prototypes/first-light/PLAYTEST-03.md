# First Light · 29 December playtest

[First Light playtest in Linear](https://linear.app/harwood/project/first-light-playtest-ac40f5f9106f) · Arenic · ARE-288–315 in project order.

[30 December verification and Linear readback](PLAYTEST-03-CLOSURE.md) · **ARE-288–315 are Done.** [Open the evidence from the final build](evidence/in-progress-20261230/index.html).

## 29 December implementation record

[Audit table](PLAYTEST-03-AUDIT.md) · [Interactive review](evidence/third-20261229/index.html) · [How to reproduce](PLAYTEST-03-PROVENANCE.md) · [RustRover and LSP](PLAYTEST-03-TOOLS.md)

**Packaged Windows build B9E8B07C** · [115 tests](evidence/third-20261229/release/checks/all.txt) and the [GPU pass](evidence/third-20261229/release/checks/gpu.txt). Eleven native input walkthroughs passed, with an additional set of staged renders and clips. [Command and file verification](evidence/third-20261229/release/verification.json) and [original-save comparison](evidence/third-20261229/release/saves.csv). Each issue below links the implementation, tests and release evidence. The expandable earlier evidence is development history. Its images can show older behavior. This section records the earlier build. The 30 December verification above supersedes its results and statuses.

The source is Matt’s 49:57 capture (2560 × 1020, variable frame rate, 08-21-19 local) and the companion live transcript dated 2026-12-29. The recorded name uses a middle dot between ANEMOIA and First Light. Linear offsets, transcript clocks and still seeks are approximate. The numbered passages below count timestamped entries from the start of the transcript, including preamble. A frame near a remark may show what the player switched to next. The recording cannot identify an unshown physical button. [Issue export](evidence/third-20261229/linear-source.json), [before frames](evidence/third-20261229/before/) and all private run artifacts stay local. [Reference notes](PLAYTEST-03-REFERENCES.md) distinguish source observations, reports and adaptations.

Controller events injected into the native input path measure bindings and focus. Only a human can assess physical feel. The six-trip profile (original hash starts 07439315) and nine other originals were copied before edits. New Game must never sacrifice an old profile.

## [ARE-288](https://linear.app/harwood/issue/ARE-288/01-establish-a-reusable-ui-design-system) · Establish a reusable UI design system

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 17:19–21:40, 25:20–27:00, 31:08–31:29 · transcript 57, 59, 60, 61, 62, 63, 64, 70, 71, 72, 81

The report, house confirmation and character view assign different meanings to similar boxes. Define one visual vocabulary with a stable grid, tab selection, focus cues and numeric rows. Check hover and keyboard or pad focus help, padded A placement, live backgrounds and existing tile affordances.

Before [17:26](evidence/third-20261229/before/1046.jpg) · [20:06](evidence/third-20261229/before/1206.jpg) · [21:40](evidence/third-20261229/before/1300.jpg) · [25:23](evidence/third-20261229/before/1523.jpg) · [26:02](evidence/third-20261229/before/1562.jpg) · [31:13](evidence/third-20261229/before/1873.jpg)

`ui/system.rs` centralizes equal tracks, selected tabs, A sockets and focus help. Gear, inventory and character sheets share stat rows and category controls. The final pointer pass chooses help for direct pointing or focus. The separate badge now sits in a fixed trailing lane. Art, the stack count and the A button have disjoint bounds at each supported width. During a drop the spare moves beside its socket. A comparison command with the same action as a slot can no longer serve as a drag target.

**Observed check** · The failing gear example now has separate art, quantity and A positions. The slanted inspection command uses a deeper inset. Exercised 1,441 grid widths, nine display sizes, three native gear walks and both stock and worn slots. Hover help and focus help share the same control.

**Code** · [ui/system.rs](src/ui/system.rs) · [ui/wardrobe.rs](src/ui/wardrobe.rs) · [ui/pointer.rs](src/ui/pointer.rs) · [ui/widgets.rs](src/ui/widgets.rs)

**Tests** · [`playtest03_gear_and_inventory_pins_use_the_same_reserved_lane`](evidence/third-20261229/release/checks/all.txt#L75) · [`gear_art_and_stack_never_touch_the_focus_cue`](evidence/third-20261229/release/checks/all.txt#L93) · [`active_controls_have_a_separate_right_socket_and_inset_help`](evidence/third-20261229/release/checks/all.txt#L42) · [`fingertip_activates_every_rendered_control_and_never_a_replacement`](evidence/third-20261229/release/checks/all.txt#L56) · [`screen_targets_survive_resizing`](evidence/third-20261229/release/checks/all.txt#L88)

**Frames and clips** · [Brook ring · corrected](evidence/third-20261229/release/gear/04a-selected.png) · [Earlier overlap](evidence/third-20261229/gear/04a-selected.png) · [1280 × 720](evidence/third-20261229/release/gear-small/04a-selected.png) · [3440 × 1440](evidence/third-20261229/release/gear-wide/04a-selected.png) · [Drop preview](evidence/third-20261229/release/gear/06-left.png) · [Worn slot](evidence/third-20261229/release/gear/07-worn.png) · [A beside the count](evidence/third-20261229/release/pad/11a-window-pebble.png) · [Focus help](evidence/third-20261229/release/pad/11c-performance-hover.png) · [Default Close](evidence/third-20261229/release/pad/11d-close.png) · [Member focus](evidence/third-20261229/release/pad/11d-profile-help.png) · [Explain columns](evidence/third-20261229/release/pad/11d-metric-help.png) · [City categories](evidence/third-20261229/release/gallery/3440x1440/board.png) · [Compact body slots](evidence/third-20261229/release/gallery/1280x720/gear-set.png) · [Formation swap](evidence/third-20261229/release/motion/formation.mp4)

**Logs** · [gear](evidence/third-20261229/release/gear/events.txt) · [gear-small](evidence/third-20261229/release/gear-small/events.txt) · [gear-wide](evidence/third-20261229/release/gear-wide/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [initial failure](evidence/third-20261229/logs/pins-audit-before.txt) · [slanted command diagnosis](evidence/third-20261229/logs/gear-cue-a.txt) · [packaged compact build](evidence/third-20261229/release/gear-small/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[gear](evidence/third-20261229/early/gear.png) · [stores](evidence/third-20261229/early/stores.png) · [staff](evidence/third-20261229/early/staff.png) · [ray](evidence/third-20261229/early/ray.png) · [seam](evidence/third-20261229/logs/seam-a.txt)

The first controller path showed a different row with A than the recipe in the inspector. [A failing check](evidence/third-20261229/logs/focus-row-first.txt) reproduced row 0 instead of row 1. A build retry caught an ownership error in the new target logic. Reading the page flag before the switch and restoring the actual destination fixed it. [focus-row](evidence/third-20261229/logs/focus-row-b.txt) · [18a-mint](evidence/third-20261229/press/18a-mint.png) · [18b-polish](evidence/third-20261229/press/18b-polish.png) · [18c-pressed](evidence/third-20261229/press/18c-pressed.png)

</details>

**Scope** · The finger remains at its actual click point. Physical controller comfort still needs a human test.

## [ARE-289](https://linear.app/harwood/issue/ARE-289/02-make-timed-route-choices-usable) · Make timed route choices usable

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 03:26–04:31, 09:17–09:31, 42:28–43:12 · transcript 21, 23, 24, 39, 103, 106

The path prompt can show 0.7 seconds left before a direction is selected. Give each direction an immediate, device-labelled shortcut and a readable type icon. Test all three, deliberate pause, ordinary navigation and unattended choice at speed.

Before [04:16](evidence/third-20261229/before/256.jpg) · [04:17](evidence/third-20261229/before/257.jpg) · [10:01](evidence/third-20261229/before/601.jpg) · [42:26](evidence/third-20261229/before/2546.jpg) · [46:40](evidence/third-20261229/before/2800.jpg)

`controls.rs`, `desktop.rs` and `ui/battlefield.rs` give left, straight and right direct D-pad and numbered or arrow controls. The local fork shows where each leads. The decision lasts 4.5 real seconds even at accelerated speed until committed.

**Observed check** · Checked the 4.5-second choice at each speed, fresh directional inputs and Auto. The route records a committed left, straight or right and the matching resource.

**Code** · [controls.rs](src/controls.rs) · [desktop.rs](src/desktop.rs) · [ui/battlefield.rs](src/ui/battlefield.rs)

**Tests** · [`junction_gives_four_and_a_half_seconds_at_every_rate_and_fresh_direct_input`](evidence/third-20261229/release/checks/all.txt#L61) · [`controls_reach_all_three_directions_and_route_map_remembers`](evidence/third-20261229/release/checks/all.txt#L51)

**Frames and clips** · [Pad choices](evidence/third-20261229/release/report/01-fork.png) · [Keys and pointer](evidence/third-20261229/release/gallery/1280x720/junction.png) · [Direct left](evidence/third-20261229/release/report/02-left.png) · [Direct right](evidence/third-20261229/release/gear/12-right-turn.png) · [Auto at the fork](evidence/third-20261229/release/motion/fork.mp4)

**Logs** · [report](evidence/third-20261229/release/report/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [gear](evidence/third-20261229/release/gear/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[junction](evidence/third-20261229/early/junction.png) · [01-fork](evidence/third-20261229/early/01-fork.png) · [02-left](evidence/third-20261229/early/02-left.png) · [mint](evidence/third-20261229/early/mint.png) · [seam](evidence/third-20261229/logs/seam-a.txt)

</details>

**Scope** · The 4.5-second choice is a tuning decision. The directional shortcut is available without using the cursor.

## [ARE-290](https://linear.app/harwood/issue/ARE-290/03-clarify-catching-and-timed-combat-cues) · Clarify catching and timed combat cues

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 31:50–32:37, 43:28–45:19 · transcript 82, 83, 84, 104, 106

Prompts compete for attention and the catch target only appears late. Show availability, timing, early or late feedback and the effect of a success for capture, parry and seam actions. Verify against simulation timing. Keep the utility research distinct from catch mechanics.

Before [03:20](evidence/third-20261229/before/200.jpg) · [03:34](evidence/third-20261229/before/214.jpg) · [32:23](evidence/third-20261229/before/1943.jpg) · [42:26](evidence/third-20261229/before/2546.jpg) · [42:34](evidence/third-20261229/before/2554.jpg) · [44:08](evidence/third-20261229/before/2648.jpg)

`simulation/forest.rs` and `simulation/battle.rs` expose the catch threshold and focus band. A timely attempt improves odds while retaining failure. A strike in the last 0.6 s before an ally hits adds a quarter of the base hit before capping. Parry has a closing cue. The visible countdown and feedback use the same simulation state.

**Observed check** · Checked catch eligibility, the start and end of the focus band, an 18-point odds increase below 100%, cooldown, parry and the timed strike bonus. Inspected RT and catch prompts in the controller run.

**Code** · [simulation/forest.rs](src/simulation/forest.rs) · [simulation/battle.rs](src/simulation/battle.rs) · [ui/battlefield.rs](src/ui/battlefield.rs)

**Tests** · [`seam_bonus_and_snare_band_do_not_grant_automatic_success`](evidence/third-20261229/release/checks/all.txt#L191) · [`the_parry_warning_and_effect_follow_the_next_living_target`](evidence/third-20261229/release/checks/all.txt#L124) · [`timed_controls_do_not_hide_the_previous_blow`](evidence/third-20261229/release/checks/all.txt#L37)

**Frames and clips** · [Catch on pad](evidence/third-20261229/release/pad/06b-catch-prompt.png) · [Strike on RT](evidence/third-20261229/release/pad/05b-rt-prompt.png) · [Parry window](evidence/third-20261229/release/gallery/2560x1020/parry.png) · [Catch window](evidence/third-20261229/release/gallery/2560x1020/catch.png) · [Turn, gather and fight](evidence/third-20261229/release/motion/turn.mp4)

**Logs** · [pad](evidence/third-20261229/release/pad/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[05-fight](evidence/third-20261229/early/05-fight.png) · [parry](evidence/third-20261229/early/parry.png) · [hit](evidence/third-20261229/early/hit.png) · [seam](evidence/third-20261229/logs/seam-a.txt)

</details>

**Scope** · Odds remain probabilistic. The named reference was identified as Legends of Dragaea. Separate HP and MP fountain mechanics were not established.

## [ARE-291](https://linear.app/harwood/issue/ARE-291/04-communicate-incoming-damage-and-mp) · Communicate incoming damage and MP

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 09:43–10:07, 33:02–33:22 · transcript 40, 84, 85

The party has text MP and ready specials while damage numbers favor the enemy. Draw per-actor MP, charge Stand firm, prevent unaffordable casts and register incoming harm without hiding the fight. Check unblockable, blocked and empty states.

Before [09:46](evidence/third-20261229/before/586.jpg) · [10:01](evidence/third-20261229/before/601.jpg) · [33:02](evidence/third-20261229/before/1982.jpg)

`ui/battlefield.rs` separates HP, MP, guard and charging. Health damage leaves an edge flash. Stand firm spends 2 MP and stops at insufficient MP while normal attacks continue.

**Observed check** · Confirmed separate HP, MP and guard, damage flash and a two-MP cost. When MP runs out an ordinary attack still works, with the special disabled.

**Code** · [simulation/battle.rs](src/simulation/battle.rs) · [ui/battlefield.rs](src/ui/battlefield.rs)

**Tests** · [`stand_firm_spends_magic_and_empty_hands_can_still_attack`](evidence/third-20261229/release/checks/all.txt#L194) · [`timed_controls_do_not_hide_the_previous_blow`](evidence/third-20261229/release/checks/all.txt#L37)

**Frames and clips** · [Incoming damage](evidence/third-20261229/release/gallery/3440x1440/flash.png) · [Attack cues](evidence/third-20261229/release/gallery/2560x1020/hit.png) · [Ability bars](evidence/third-20261229/release/gallery/2560x1020/solo.png) · [Two fighters](evidence/third-20261229/release/nella/35-companion.png) · [Watch the charges](evidence/third-20261229/release/motion/turn.mp4) · [Victory report](evidence/third-20261229/release/motion/report.mp4)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [nella](evidence/third-20261229/release/nella/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[deeper](evidence/third-20261229/early/deeper.png) · [05-fight](evidence/third-20261229/early/05-fight.png) · [seam](evidence/third-20261229/logs/seam-a.txt)

</details>

**Scope** · The feedback uses a hit vignette. No camera shake was required.

## [ARE-292](https://linear.app/harwood/issue/ARE-292/05-make-retreat-discoverable) · Make retreat discoverable

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 45:51–46:00 and 05:45–05:59 · transcript 29, 107

The existing footer says Retreat. The player still searched for it. Surface a persistent control next to the journey with stakes and cancellation. Verify it works on each device and cannot exit by accident.

Before [05:47](evidence/third-20261229/before/347.jpg) · [45:55](evidence/third-20261229/before/2755.jpg)

Retreat moved beside the field status and offers a reversible review. In the field B reviews leaving, Menu pauses, and the keyboard uses R. On the final report B explains returning to town.

**Observed check** · The field control opens a retreat review. The native pad route paused with Menu, reviewed leaving with B, backed out and completed a separate safe retreat.

**Code** · [desktop.rs](src/desktop.rs) · [ui/battlefield.rs](src/ui/battlefield.rs) · [ui/returns.rs](src/ui/returns.rs)

**Tests** · [`playtest03_log_and_exit_are_distinct_from_pause_and_held_release`](evidence/third-20261229/release/checks/all.txt#L76) · [`retreat_after_first_floor_keeps_everything_and_satisfies_the_witness`](evidence/third-20261229/release/checks/all.txt#L122)

**Frames and clips** · [Retreat in view](evidence/third-20261229/release/report/05-fight.png) · [Menu pauses](evidence/third-20261229/release/report/03-paused.png) · [B reviews leaving](evidence/third-20261229/release/report/04-back.png) · [Review the haul](evidence/third-20261229/release/pad/10a-confirm-retreat.png) · [Safe return](evidence/third-20261229/release/pad/11-bank.png)

**Logs** · [report](evidence/third-20261229/release/report/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt)

<details><summary>Earlier development evidence</summary>

[03-paused](evidence/third-20261229/early/03-paused.png) · [04-back](evidence/third-20261229/early/04-back.png) · [report](evidence/third-20261229/early/report.png) · [11-b-at-log](evidence/third-20261229/early/11-b-at-log.png) · [binding](evidence/third-20261229/logs/binding-c.txt) · [03-paused](evidence/third-20261229/report-path/03-paused.png) · [04-back](evidence/third-20261229/report-path/04-back.png) · [05-fight](evidence/third-20261229/report-path/05-fight.png) · [11-b-at-log](evidence/third-20261229/report-path/11-b-at-log.png)

</details>

**Scope** · The explicit confirmation adds one step before a voluntary return.

## [ARE-293](https://linear.app/harwood/issue/ARE-293/06-investigate-input-and-character-visual-anomalies) · Investigate input and character visual anomalies

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · High · 13:04–13:45, 44:02–44:27 · transcript 37, 47, 48, 105

At 13:08.5 the log highlights, then the portal appears. Physical input is unknown. At 44:08 the short figures coincide with two DOWN labels. Isolate pose, log activation, stale presses and B versus Menu in separate reproductions. Record any unresolved cause.

Before [13:8.5](evidence/third-20261229/before/788.5.jpg) · [13:09](evidence/third-20261229/before/789.jpg) · [13:10](evidence/third-20261229/before/790.jpg) · [13:39](evidence/third-20261229/before/819.jpg) · [43:58](evidence/third-20261229/before/2638.jpg) · [44:08](evidence/third-20261229/before/2648.jpg) · [44:09](evidence/third-20261229/before/2649.jpg) · [original snip](evidence/third-20261229/before/squat.png)

The saved Rime fight and old renderer agree with two downed actors. At 1 HP Venn is upright. A zero-HP actor used 23% vertical scale. A timed full-size fall replaces this. The old "B" and Menu both paused. With the log focused, a fresh A opened it while B dismissed the report. An independent controller run now holds A across defeat, releases on the highlighted log, uses a new A, returns, uses B at that same log and cancels. The explicit return then saves and reopens a disposable profile. Return home now dims when another pad action has focus. B explains settlement, the end of Repeat and how to reopen the log. The meadow and city offer Last battle log even before the house is built. In the packaged run, the held release had no effect at 87.43 s, fresh A opened the log at 88.68 s, B showed the exit confirmation at 91.20 s and the same trace was reopened at 108.56 s.

**Observed check** · Reproduced the old compressed downed pose and compared the replacement at 0/0/1 HP. Held A and release left the report open. Fresh A opened Battle log. B opened the return review. Cancel restored focus and reopening the copied visit preserved the log.

**Code** · [presentation/mod.rs](src/presentation/mod.rs) · [ui/ending.rs](src/ui/ending.rs) · [ui/returns.rs](src/ui/returns.rs) · [desktop.rs](src/desktop.rs) · [exercise/controller.rs](src/exercise/controller.rs)

**Tests** · [`playtest03_log_and_exit_are_distinct_from_pause_and_held_release`](evidence/third-20261229/release/checks/all.txt#L76) · [`playtest03_downed_bodies_rotate_without_scaling`](evidence/third-20261229/release/checks/all.txt#L74) · [`drill_into_a_defeat_without_repeating_settlement`](evidence/third-20261229/release/checks/all.txt#L52)

**Frames and clips** · [Ready on Battle log](evidence/third-20261229/release/report/08-log-focused.png) · [A carried in](evidence/third-20261229/release/report/07-log-held.png) · [Fresh A](evidence/third-20261229/release/report/09-fresh-a.png) · [Back from log](evidence/third-20261229/release/report/10-back.png) · [B on the same tab](evidence/third-20261229/release/report/11-b-at-log.png) · [Cancel and restore](evidence/third-20261229/release/report/12-cancel.png) · [Explicit return](evidence/third-20261229/release/report/13-home.png) · [Reopened visit](evidence/third-20261229/release/report/15-history.png) · [Same log](evidence/third-20261229/release/report/16-log-again.png) · [Player screenshot](evidence/third-20261229/before/squat.png) · [Posed 0 / 0 / 1 HP](evidence/third-20261229/release/gallery/2560x1020/fallen-pair.png)

**Logs** · [report](evidence/third-20261229/release/report/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [corrected Sharp preview](evidence/third-20261229/release/previews/next-608.jpg)

<details><summary>Earlier development evidence</summary>

[legacy-repro.rs.txt](evidence/third-20261229/logs/legacy-repro.rs.txt) · [repro](evidence/third-20261229/logs/repro-a.txt) · [binding](evidence/third-20261229/logs/binding-c.txt) · [07-log-held](evidence/third-20261229/early/07-log-held.png) · [08-log-focused](evidence/third-20261229/early/08-log-focused.png) · [09-fresh-a](evidence/third-20261229/early/09-fresh-a.png) · [10-back](evidence/third-20261229/early/10-back.png) · [11-b-at-log](evidence/third-20261229/early/11-b-at-log.png) · [12-cancel](evidence/third-20261229/early/12-cancel.png) · [13-home](evidence/third-20261229/early/13-home.png) · [report.log](evidence/third-20261229/early/report.log)

Repeat after focus fix [07-log-held](evidence/third-20261229/ending/07-log-held.png) · [08-log-focused](evidence/third-20261229/ending/08-log-focused.png) · [09-fresh-a](evidence/third-20261229/ending/09-fresh-a.png) · [10-back](evidence/third-20261229/ending/10-back.png) · [11-b-at-log](evidence/third-20261229/ending/11-b-at-log.png) · [12-cancel](evidence/third-20261229/ending/12-cancel.png) · [13-home](evidence/third-20261229/ending/13-home.png) · [report.log](evidence/third-20261229/ending/report.log) · [fallen-pair](evidence/third-20261229/ending/fallen-pair.png)

Recovery check · 20,521 frames at 2560 × 1020. At 86.34 s release did nothing, then a fresh A opened the 16-entry log. B from Battle log displayed the consequence. B again restored focus. After choosing Return and reopening the test journey, the new hand target led back to that same trace. [07-log-held](evidence/third-20261229/report-path/07-log-held.png) · [08-log-focused](evidence/third-20261229/report-path/08-log-focused.png) · [09-fresh-a](evidence/third-20261229/report-path/09-fresh-a.png) · [10-back](evidence/third-20261229/report-path/10-back.png) · [11-b-at-log](evidence/third-20261229/report-path/11-b-at-log.png) · [12-cancel](evidence/third-20261229/report-path/12-cancel.png) · [13-home](evidence/third-20261229/report-path/13-home.png) · [15-history](evidence/third-20261229/report-path/15-history.png) · [16-log-again](evidence/third-20261229/report-path/16-log-again.png) · [17-home](evidence/third-20261229/report-path/17-home.png) · [events.txt](evidence/third-20261229/report-path/events.txt)

</details>

**Scope** · The recording cannot identify the player’s original button. The 0/0/1 HP reproduction is staged. The held-input walkthrough is a separate live simulation.

## [ARE-294](https://linear.app/harwood/issue/ARE-294/07-review-early-expedition-pacing-and-variety) · Review early expedition pacing and variety

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 09:01–10:25, 14:38–14:52 · transcript 39, 41, 50

Cinderback follows earlier HP loss. Compare incoming HP, encounter order and outcomes across runs with and without a house. Address avoidable repetition and first-run difficulty without hard-wiring a loss or an unobserved gate.

Before [09:08](evidence/third-20261229/before/548.jpg) · [10:01](evidence/third-20261229/before/601.jpg) · [10:09](evidence/third-20261229/before/609.jpg) · [10:12](evidence/third-20261229/before/612.jpg) · [10:17](evidence/third-20261229/before/617.jpg) · [14:40](evidence/third-20261229/before/880.jpg)

`content/climbs.ron` and `simulation/forest.rs` draw two of four scouts without replacement on a stream separate from the map. The snail can come first, second or last. The first authored short route remains intact. The continuous climb adds two new creatures, lighter attack pressure on Cinderback and Rime, and a 20% HP rest for standing fighters when a floor changes.

**Observed check** · 128 solo Auto starts produced 33 orders. 65 ended at three wins and 63 at four. Cinderback appeared in 63 and ended 36. A paired test changing only the house flag preserved the results.

**Code** · [simulation/forest.rs](src/simulation/forest.rs) · [simulation/battle.rs](src/simulation/battle.rs)

**Tests** · [`cinderback_pressure_and_house_control`](evidence/third-20261229/release/checks/all.txt#L178) · [`first_floor_builds_the_house_even_on_auto_defeat`](evidence/third-20261229/release/checks/all.txt#L117)

**Frames and clips** · [First fight](evidence/third-20261229/release/nella/06-first-foe.png) · [Second fight](evidence/third-20261229/release/nella/10-second-foe.png) · [Third fight](evidence/third-20261229/release/nella/13-last-foe.png) · [Next floor](evidence/third-20261229/release/nella/14d-higher.png) · [Another scout](evidence/third-20261229/release/gallery/1280x720/hop.png) · [Canopy arrival](evidence/third-20261229/release/gallery/1280x720/drop.png)

**Logs** · [nella](evidence/third-20261229/release/nella/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl)

<details><summary>Earlier development evidence</summary>

Paired house and no-house solo runs gave the same combat outcomes. Before encounter tuning all 128 unattended openings had one of two orders and all died in the first fight of floor 2. Cinderback was reached 63 times, always at 42 HP. [Pre-tuning simulation](evidence/third-20261229/logs/pressure-before.txt) uses this branch’s revised MP cost.

[Retuned sample](evidence/third-20261229/logs/pressure-a.txt) gave 33 openings, 65 three-win and 63 four-win results. Cinderback was seen 99 times with 63 median HP on entry. All 128 could build. [deeper](evidence/third-20261229/ending/deeper.png) · [report](evidence/third-20261229/ending/report.png)

With Red Knell in the pool, [the same 128 seeds](evidence/third-20261229/logs/impact-b.txt) produced 33 opening orders. All 128 solo Auto trips cleared the first floor. Sixty-five fell after three fights and 63 after four. Cinderback was reached 63 times, with 55–87 HP remaining and a median of 67. It caused 36 defeats. Rime skimmer caused 29, Red Knell 63. No change in the paired house controls.

</details>

**Scope** · The house comparison held the character build fixed. The sample does not predict the difficulty of an actively managed or equipped party.

## [ARE-295](https://linear.app/harwood/issue/ARE-295/08-make-death-and-expedition-outcomes-legible) · Make death and expedition outcomes legible

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 04:31–06:27 · transcript 25, 28, 29, 30, 31

The report replaces the fatal hit almost immediately. Make the fatal beat and death unmistakable, freeze a distinct surviving exit and return to play. A story event on every failure was never required.

Before [04:28](evidence/third-20261229/before/268.jpg) · [04:29](evidence/third-20261229/before/269.jpg) · [04:33](evidence/third-20261229/before/273.jpg) · [04:58](evidence/third-20261229/before/298.jpg) · [06:13](evidence/third-20261229/before/373.jpg)

`desktop.rs` starts a presentation-only clock at settlement, suspends repeat and consumes stale input. The original silhouette, falling cloak and lantern rise in `ui/ending.rs` cover the frozen final frame. A death report is wine red, a survivor retains the live shot. No new mandatory narrative trigger.

**Observed check** · A held input through the death sequence granted nothing. The live defeat used a silhouette and a death report. A voluntary retreat retained the forest behind the surviving party.

**Code** · [desktop.rs](src/desktop.rs) · [ui/ending.rs](src/ui/ending.rs) · [ui/returns.rs](src/ui/returns.rs)

**Tests** · [`no_reward_is_claimed_by_input_that_started_during_the_fall`](evidence/third-20261229/release/checks/all.txt#L65) · [`drill_into_a_defeat_without_repeating_settlement`](evidence/third-20261229/release/checks/all.txt#L52)

**Frames and clips** · [Fatal beat](evidence/third-20261229/release/report/ending-1-3.png) · [Death to results](evidence/third-20261229/release/motion/fatal.mp4) · [Final damage](evidence/third-20261229/release/report/ending-1-0.png) · [Transition](evidence/third-20261229/release/report/ending-1-5.png) · [Surviving exit](evidence/third-20261229/release/pad/ending-1-1.png) · [Retreat summary](evidence/third-20261229/release/pad/11-bank.png)

**Logs** · [report](evidence/third-20261229/release/report/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [pad](evidence/third-20261229/release/pad/events.txt)

<details><summary>Earlier development evidence</summary>

[ending-1-0](evidence/third-20261229/ending/ending-1-0.png) · [ending-1-1](evidence/third-20261229/ending/ending-1-1.png) · [ending-1-2](evidence/third-20261229/ending/ending-1-2.png) · [ending-1-3](evidence/third-20261229/ending/ending-1-3.png) · [ending-1-4](evidence/third-20261229/ending/ending-1-4.png) · [ending-1-5](evidence/third-20261229/ending/ending-1-5.png) · [report.log](evidence/third-20261229/ending/report.log)

Early leave from a victory on the thirteenth trip. Compare the figure, the fading counts and Nella’s rank in [16-report](evidence/third-20261229/press/16-report.png) · [16a-settled](evidence/third-20261229/press/16a-settled.png).

</details>

**Scope** · The survival check includes a partly dissolving enemy. A compulsory flashback and exact Hades imagery were not requested.

## [ARE-296](https://linear.app/harwood/issue/ARE-296/09-reorganize-expedition-results-and-loot) · Reorganize expedition results and loot

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 07:32–08:06, 10:40–13:07, 16:17–16:40 · transcript 34, 42, 43, 44, 45, 46, 55

The bag dominates the report. Integrate kept and lost views, map, log and guide. Explain wins and accounting with matching item art and icons. Check retreat, death, no loss and round-down behavior.

Before [07:32](evidence/third-20261229/before/452.jpg) · [10:54](evidence/third-20261229/before/654.jpg) · [11:50](evidence/third-20261229/before/710.jpg) · [12:50](evidence/third-20261229/before/770.jpg) · [16:18](evidence/third-20261229/before/978.jpg)

One header aligns Kept, Lost, Route map, Battle log, Performance and Field guide. Kept shows positive deliveries only. Lost has its own stack differences and escape rolls. Both use the same art for tiles and details and read from the immutable receipt. Trigger navigation switches between kept and lost. Fights won counts defeated or captured opponents.

**Observed check** · Kept, Lost, map, log, performance and guide share the report header. Exercised both inventory views, bottom-row help and a pending old receipt. Reopening never paid a second time.

**Code** · [ui/returns.rs](src/ui/returns.rs) · [ui/annals.rs](src/ui/annals.rs) · [ui/bag.rs](src/ui/bag.rs)

**Tests** · [`playtest03_receipt_views_and_xp_never_regrant_a_reward`](evidence/third-20261229/release/checks/all.txt#L80) · [`reward_reveal_is_bounded_and_the_button_never_meets_the_quantity`](evidence/third-20261229/release/checks/all.txt#L39)

**Frames and clips** · [Lost tab](evidence/third-20261229/release/report/12a-lost.png) · [Kept tab](evidence/third-20261229/release/report/06-held.png) · [Bottom row](evidence/third-20261229/release/pad/11b-bottom-item.png) · [Field case](evidence/third-20261229/release/pad/11b-catch.png) · [Gains and counters](evidence/third-20261229/release/motion/haul.mp4) · [Defeat accounting](evidence/third-20261229/release/gallery/2560x1020/loss.png) · [A choice on the climb](evidence/third-20261229/release/motion/offer.mp4) · [Older pending return](evidence/third-20261229/release/grove/00-old-report.png) · [After dismissing it](evidence/third-20261229/release/grove/00-old-settled.png)

**Logs** · [report](evidence/third-20261229/release/report/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [grove](evidence/third-20261229/release/grove/events.txt)

<details><summary>Earlier development evidence</summary>

[First run after separating the pages](evidence/third-20261229/logs/tabs-a.txt) exposed two tests looking for escaped specimens on Kept. [Both now exercise Lost](evidence/third-20261229/logs/first-rank-a.txt).

[08-log-focused](evidence/third-20261229/tabs/08-log-focused.png) · [12a-lost](evidence/third-20261229/tabs/12a-lost.png) · [performance](evidence/third-20261229/tabs/performance.png) · [report.log](evidence/third-20261229/tabs/report.log)

</details>

**Scope** · The report reads from a settled receipt. Earlier comparison captures may differ from the final UI.

## [ARE-297](https://linear.app/harwood/issue/ARE-297/10-surface-progression-and-party-details) · Surface progression and party details

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 08:08–08:32, 16:08–17:41 · transcript 36, 54, 56, 57

XP is visually buried and the performance note competes with results. Give each person a clear XP change and profile action. A level-up should celebrate a real threshold. Provide focus help for performance and check Back.

Before [08:19](evidence/third-20261229/before/499.jpg) · [16:08](evidence/third-20261229/before/968.jpg) · [16:51](evidence/third-20261229/before/1011.jpg) · [17:21](evidence/third-20261229/before/1041.jpg)

The introductory continuous climb grants a one-time XP bonus for completing the whole first floor, alongside one XP per win. No reward on an immediate retreat. The report shows a timed real rank change, opens current profiles separately from historical statistics, and offers focused or pinned performance help.

**Observed check** · Checked the first-floor XP and rank sequence, profile drill-down, performance hints and return. Immediate retreat gave no bonus. Inspection did not re-award progress.

**Code** · [ui/returns.rs](src/ui/returns.rs) · [ui/roster.rs](src/ui/roster.rs) · [simulation/battle.rs](src/simulation/battle.rs)

**Tests** · [`playtest03_receipt_views_and_xp_never_regrant_a_reward`](evidence/third-20261229/release/checks/all.txt#L80) · [`controller_trigger_peers_and_nested_back_keep_the_callers_control`](evidence/third-20261229/release/checks/all.txt#L50)

**Frames and clips** · [First level](evidence/third-20261229/release/gallery/2560x1020/level-up.png) · [Profile from report](evidence/third-20261229/release/report/12b-profile.png) · [Close gets focus](evidence/third-20261229/release/pad/11d-close.png) · [Player details](evidence/third-20261229/release/pad/11d-profile-help.png) · [Metric definitions](evidence/third-20261229/release/pad/11d-metric-help.png) · [Party results](evidence/third-20261229/release/venn/53-party-report.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [report](evidence/third-20261229/release/report/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt) · [venn](evidence/third-20261229/release/venn/events.txt)

<details><summary>Earlier development evidence</summary>

[first-rank](evidence/third-20261229/logs/first-rank-b.txt) · [12b-profile](evidence/third-20261229/tabs/12b-profile.png) · [12c-help](evidence/third-20261229/tabs/12c-help.png) · [report.log](evidence/third-20261229/tabs/report.log) · [level-up](evidence/third-20261229/map/2560x1020/level-up.png) · [profile](evidence/third-20261229/map/2560x1020/profile.png)

</details>

**Scope** · The extra XP rewards a completed first floor once. An unsuccessful first attempt need not level up the party.

## [ARE-298](https://linear.app/harwood/issue/ARE-298/11-rework-route-map-around-tower-and-multi-floor-path) · Rework route map around tower and multi-floor path

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 28:55–29:05, 33:59–37:01 · transcript 76, 88, 89, 90, 91, 92

A single technical slice disconnects the route from the tower. Anchor a full-height tower and leader to a legible floor, show connected journeys across floors, disclose a selectable floor ledger with turns, encounters, finds and fatal location or cause. Check deep runs without imposing a cap.

Before [29:00](evidence/third-20261229/before/1740.jpg) · [34:01](evidence/third-20261229/before/2041.jpg) · [34:55](evidence/third-20261229/before/2095.jpg) · [36:10](evidence/third-20261229/before/2170.jpg) · [36:53](evidence/third-20261229/before/2213.jpg)

The tower shows the whole run and links to a local, layered map of actual travel. The player can pin another floor, page through it, go to either end or jump by ten. Stops, finds, individual turns and the concluding fight share recorded route data. A deliberately boosted test expedition provided the 100-floor case.

**Observed check** · Viewed the death locator and ledger, navigated the tower with pointer, keys and simulated pad, and inspected the 51st and 100th floors on a deliberately strengthened test party.

**Code** · [ui/spire.rs](src/ui/spire.rs) · [ui/survey.rs](src/ui/survey.rs) · [simulation/track.rs](src/simulation/track.rs)

**Tests** · [`playtest03_map_supports_long_runs_on_pad_keys_and_pointer`](evidence/third-20261229/release/checks/all.txt#L77) · [`every_floor_can_be_selected_with_only_three_slices_in_memory`](evidence/third-20261229/release/checks/all.txt#L40) · [`wood_reuses_the_full_height_sweep_then_returns_from_floor_512`](evidence/third-20261229/release/checks/all.txt#L170)

**Frames and clips** · [Where the party died](evidence/third-20261229/release/gallery/2560x1020/receipt-map.png) · [Route on pad](evidence/third-20261229/release/pad/11g-receipt-map.png) · [Three-floor slice](evidence/third-20261229/release/gallery/2560x1020/floor-51.png) · [100-floor stress test](evidence/third-20261229/release/gallery/2560x1020/floor-100.png) · [Live route](evidence/third-20261229/release/nella/14b-map.png) · [First floor selected](evidence/third-20261229/release/pad/11h-clearings.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [pad](evidence/third-20261229/release/pad/events.txt) · [nella](evidence/third-20261229/release/nella/events.txt)

<details><summary>Earlier development evidence</summary>

[journal](evidence/third-20261229/logs/journal-b.txt) · [receipt-map](evidence/third-20261229/map/1280x720/receipt-map.png) · [early-map](evidence/third-20261229/map/1280x720/early-map.png) · [floor-51](evidence/third-20261229/map/1280x720/floor-51.png) · [wood-map](evidence/third-20261229/map/2560x1020/wood-map.png) · [floor-100](evidence/third-20261229/map/2560x1020/floor-100.png)

</details>

**Scope** · The 100-floor example is a stress test. Ordinary balance at that depth was not evaluated.

## [ARE-299](https://linear.app/harwood/issue/ARE-299/12-simplify-the-pre-expedition-screen) · Simplify the pre-expedition screen

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 41:02–42:02 · transcript 100, 101

The pre-trip plan predicts several sections at once. Show a clear entrance on floor one, party and stakes. Keep historical inspection separate. No multi-floor planner or speculative portals.

Before [41:10](evidence/third-20261229/before/2470.jpg) · [41:36](evidence/third-20261229/before/2496.jpg)

Start at the first lantern with a party summary, return stakes and one destination. New floors remain undisclosed. The retrospective tower lives on the return report.

**Observed check** · Checked the tower start at the first lantern on an opening and on a developed profile. The live start previews the present choice without preselecting later floors.

**Code** · [ui/ascent.rs](src/ui/ascent.rs) · [ui/spire.rs](src/ui/spire.rs)

**Tests** · [`a_fork_is_a_preview_until_the_player_or_auto_commits`](evidence/third-20261229/release/checks/all.txt#L155) · [`climb_speed_counts_down_in_real_seconds_and_stays_on_the_stair`](evidence/third-20261229/release/checks/all.txt#L48)

**Frames and clips** · [First lantern](evidence/third-20261229/release/gallery/2560x1020/tower-start.png) · [A reason to return](evidence/third-20261229/release/nella/20a-search.png) · [Veteran party](evidence/third-20261229/release/gear/11-expedition.png) · [Starting layer](evidence/third-20261229/release/gallery/3440x1440/tower-expanded.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [nella](evidence/third-20261229/release/nella/events.txt) · [gear](evidence/third-20261229/release/gear/events.txt)

<details><summary>Earlier development evidence</summary>

[tower-first](evidence/third-20261229/map/2560x1020/tower-first.png) · [tower-start](evidence/third-20261229/map/2560x1020/tower-start.png) · [tower-expanded](evidence/third-20261229/map/2560x1020/tower-expanded.png) · [tower](evidence/third-20261229/map/1280x720/tower.png)

</details>

**Scope** · The opening is at floor one. Alternative portal planning remains a future idea.

## [ARE-300](https://linear.app/harwood/issue/ARE-300/13-make-expedition-turns-literal-90-degree-turns) · Make expedition turns literal 90-degree turns

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 42:28–42:36 · transcript 103

The fork choice is easy to miss in the next shot. Show true quarter turns for left and right and maintain heading straight ahead. Compare camera endpoints with route geometry, across successive turns and reload.

Before [42:26](evidence/third-20261229/before/2546.jpg) · [42:27](evidence/third-20261229/before/2547.jpg) · [42:28](evidence/third-20261229/before/2548.jpg) · [42:32](evidence/third-20261229/before/2552.jpg)

`simulation/forest.rs` carries the last edge into the next stair. Missing entry headings on old surveys mean north, matching past journeys. `presentation/land/wood.rs` and `road.rs` stream actual address-based intersections. Camera, six party lanes, foe, sparks and the glint are transformed together. Removing eye-level inside lamps kept the corner clear.

**Observed check** · Measured 90° left and right and 0° forward, all six lanes, stair continuity and reload. The separate GPU test recorded 540 consecutive samples across the return to walking.

**Code** · [simulation/forest.rs](src/simulation/forest.rs) · [presentation/land/wood.rs](src/presentation/land/wood.rs) · [presentation/road.rs](src/presentation/road.rs)

**Tests** · [`quarter_turns_match_addresses_and_survive_a_stair_reload`](evidence/third-20261229/release/checks/all.txt#L30) · [`every_turn_joins_the_previous_camera_and_all_six_lanes`](evidence/third-20261229/release/checks/all.txt#L17)

**Frames and clips** · [Right branch](evidence/third-20261229/release/gallery/1280x720/bend-r.png) · [Continuous right turn](evidence/third-20261229/release/motion/turn.mp4) · [Left branch](evidence/third-20261229/release/gallery/3440x1440/bend-l.png) · [Straight](evidence/third-20261229/release/gallery/2560x1020/bend-s.png) · [Nine seconds across victory](evidence/third-20261229/release/transitions/continuity.mp4) · [After a left turn](evidence/third-20261229/release/gallery/2560x1020/turn-l.png) · [After a right turn](evidence/third-20261229/release/gallery/2560x1020/turn-r.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [transitions](evidence/third-20261229/release/transitions/continuity.csv) · [GPU check](evidence/third-20261229/release/checks/gpu.txt)

<details><summary>Earlier development evidence</summary>

[sweep](evidence/third-20261229/logs/sweep-a.txt) · [gather](evidence/third-20261229/logs/gather-a.txt) · [junction](evidence/third-20261229/wood/1280x720/junction.png) · [bend-l](evidence/third-20261229/wood/1280x720/bend-l.png) · [bend-s](evidence/third-20261229/wood/1280x720/bend-s.png) · [bend-r](evidence/third-20261229/wood/1280x720/bend-r.png) · [turn-l](evidence/third-20261229/wood/1280x720/turn-l.png) · [turn-s](evidence/third-20261229/wood/1280x720/turn-s.png) · [turn-r](evidence/third-20261229/wood/1280x720/turn-r.png)

</details>

**Scope** · The long boundary test used an amplified pilot. The 540-sample GPU sequence targets the post-battle transition.

## [ARE-301](https://linear.app/harwood/issue/ARE-301/14-make-gatherables-physically-recognizable) · Make gatherables physically recognizable

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 03:07–03:27 · transcript 20, 24

Ground finds are hard to identify from a label alone. Match recognizable plant and mineral forms and colors to approach icons. Keep gathering independent from enemy clears.

Before [03:09](evidence/third-20261229/before/189.jpg) · [04:16](evidence/third-20261229/before/256.jpg) · [04:20](evidence/third-20261229/before/260.jpg) · [46:44](evidence/third-20261229/before/2804.jpg)

A seam of blue-silver prisms, a bed of glowing mint or both stand at actual stops. The choice marks and measured harvest agree. The regular fight HUD waits until the walk resumes. In the bag, mint leads to the glassworks. Press four sprigs into one Fern polish, a component for a Rain blade. Only introduced recipes appear. There are six entries with the glassworks but no captures, seven after opening the field case.

**Observed check** · A separate stop gathered two iron, two mint or one of each without adding a kill. Viewed the ore and plant models and followed four mint through to Fern polish at the glassworks.

**Code** · [presentation/land/wood.rs](src/presentation/land/wood.rs) · [ui/bag.rs](src/ui/bag.rs) · [ui/town.rs](src/ui/town.rs)

**Tests** · [`three_real_turns_and_mineral_or_mint_once`](evidence/third-20261229/release/checks/all.txt#L163) · [`playtest03_mint_supplies_the_existing_bench_without_changing_the_starter_choices`](evidence/third-20261229/release/checks/all.txt#L78)

**Frames and clips** · [Mint patch](evidence/third-20261229/release/gallery/2560x1020/mint.png) · [Mineral seam](evidence/third-20261229/release/gallery/2560x1020/mine.png) · [Matching signs](evidence/third-20261229/release/gallery/2560x1020/junction.png) · [Mint in the bag](evidence/third-20261229/release/gear/18a-mint.png) · [Press into polish](evidence/third-20261229/release/gear/18b-polish.png) · [Updated inventory](evidence/third-20261229/release/gear/18c-pressed.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [gear](evidence/third-20261229/release/gear/events.txt)

<details><summary>Earlier development evidence</summary>

[junction](evidence/third-20261229/wood/2560x1020/junction.png) · [seam](evidence/third-20261229/wood/2560x1020/seam.png) · [spring](evidence/third-20261229/wood/2560x1020/spring.png) · [mint](evidence/third-20261229/wood/2560x1020/mint.png)

[13-harvest](evidence/third-20261229/press/13-harvest.png) · [18a-mint](evidence/third-20261229/press/18a-mint.png) · [18b-polish](evidence/third-20261229/press/18b-polish.png) · [18c-pressed](evidence/third-20261229/press/18c-pressed.png) · [six and seven recipe paths](evidence/third-20261229/logs/press-mint-c.txt)

</details>

**Scope** · Ore and mint are the two tested resources. Extra materials and recipes remain tunable.

## [ARE-302](https://linear.app/harwood/issue/ARE-302/15-design-timed-gathering-and-loot-odds) · Design timed gathering and loot odds

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 46:13–46:48 · transcript 108

The opportunity for extra yield is a proposal. Try an input window that improves odds, preserve an unattended gather and test success and miss cases without implying a guaranteed higher drop.

Before [45:55](evidence/third-20261229/before/2755.jpg) · [46:38](evidence/third-20261229/before/2798.jpg) · [46:40](evidence/third-20261229/before/2800.jpg) · [46:44](evidence/third-20261229/before/2804.jpg)

The gold cue accepts one E, LT or pointer input in the gathering window. Auto gets two materials. An on-time input gets a 65% chance of one more. The roll uses seed, trip, floor and section with a fixed salt. Direction only chooses the material. The same seeds 0 through 47 gave the same 32 bonuses for each turn. The [paired sampling audit](PLAYTEST-03-PROVENANCE.md#harvest-audit) covers all 100 roll values. It counts each stop once. The saved outcome survives reload. No odds were changed.

**Observed check** · 32 of 48 first stops paid. The larger check paid 21,384 of 32,768 paired samples. Rolls 0–64 paid and 65–99 missed. First and last legal ticks, adjacent invalid ticks, repeat attempts and reload all passed.

**Code** · [simulation/track.rs](src/simulation/track.rs) · [simulation/battle.rs](src/simulation/battle.rs) · [ui/battlefield.rs](src/ui/battlefield.rs)

**Tests** · [`mining_window_is_single_use_optional_and_replayable`](evidence/third-20261229/release/checks/all.txt#L190) · [`harvest_samples_share_one_roll_per_stop_and_cover_both_cutoffs`](evidence/third-20261229/release/checks/all.txt#L9) · [`harvest_first_and_last_tick_match_the_display_and_reload`](evidence/third-20261229/release/checks/all.txt#L185)

**Frames and clips** · [Harvest cue](evidence/third-20261229/release/gallery/2560x1020/mine.png) · [Bonus on LT](evidence/third-20261229/release/gear/13-harvest.png) · [Three mint](evidence/third-20261229/release/gear/14-timed.png) · [Back to battle](evidence/third-20261229/release/gear/15-after.png) · [Stop and gather](evidence/third-20261229/release/motion/turn.mp4) · [Collected material](evidence/third-20261229/release/gallery/1280x720/mined.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [gear](evidence/third-20261229/release/gear/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[mine](evidence/third-20261229/wood/1280x720/mine.png) · [mined](evidence/third-20261229/wood/1280x720/mined.png) · [seam](evidence/third-20261229/wood/1280x720/seam.png) · [gather](evidence/third-20261229/logs/gather-a.txt)

</details>

**Scope** · 65% is conditional on one timely input. The 98,304 directional evaluations represent 32,768 paired samples. Reusing a seed or reloading gives no independent reroll.

## [ARE-303](https://linear.app/harwood/issue/ARE-303/16-diversify-creature-entrances) · Diversify creature entrances

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 45:23–45:40 · transcript 107

Repeated uniform emergence weakens readable surprise. Show multiple entrance silhouettes or trajectories and an exit in the same world, preserving target and camera continuity.

Before [45:29](evidence/third-20261229/before/2729.jpg) · [45:37](evidence/third-20261229/before/2737.jpg)

A canopy drop with rebound, a gliding approach, a jump and a roll now travel into view at full size. Reverse embers share the existing exit effect. The first render comparison caught stale enemies when a reviewer changed seeds at the same trip and step. Including the profile seed in the stage identity fixes that. The pictures come from trips that actually rolled the pictured species.

**Observed check** · Checked 101 points for four motion profiles on left, right and ambush approaches. The profiles reach their final position by 98% of the approach. Inspected four species and the ember transition.

**Code** · [presentation/road.rs](src/presentation/road.rs) · [presentation/mod.rs](src/presentation/mod.rs)

**Tests** · [`entrances_are_distinct_mirrored_and_settle_before_combat`](evidence/third-20261229/release/checks/all.txt#L35) · [`every_turn_joins_the_previous_camera_and_all_six_lanes`](evidence/third-20261229/release/checks/all.txt#L17)

**Frames and clips** · [From overhead](evidence/third-20261229/release/gallery/3440x1440/drop.png) · [Glide](evidence/third-20261229/release/gallery/3440x1440/glide.png) · [Hop](evidence/third-20261229/release/gallery/3440x1440/hop.png) · [Roll](evidence/third-20261229/release/gallery/3440x1440/roll-in.png) · [Embers](evidence/third-20261229/release/gallery/2560x1020/embers.png) · [Final fight and next clearing](evidence/third-20261229/release/motion/climb.mp4) · [Winged entrance after the turn](evidence/third-20261229/release/motion/turn.mp4)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[drop](evidence/third-20261229/wood/1280x720/drop.png) · [alight](evidence/third-20261229/wood/1280x720/alight.png) · [glide](evidence/third-20261229/wood/1280x720/glide.png) · [hop](evidence/third-20261229/wood/1280x720/hop.png) · [roll-in](evidence/third-20261229/wood/1280x720/roll-in.png) · [embers](evidence/third-20261229/wood/1280x720/embers.png)

</details>

**Scope** · The numerical approach checks isolate trajectories. Images and clips are needed to judge the visible motion.

## [ARE-304](https://linear.app/harwood/issue/ARE-304/17-design-bosses-milestones-and-rewards) · Design bosses, milestones and rewards

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 13:55–15:58, 32:58–33:06 · transcript 32, 33, 35, 49, 51, 52, 53, 85

Keep the liked segmented bar. Align location, floor, progress and destination. Build readable milestones and occasional chests with actual rewards. Dean’s colors, anatomy, moves and rarity are explorations. Verify drops, replay and reachability.

Before [14:00](evidence/third-20261229/before/840.jpg) · [14:52](evidence/third-20261229/before/892.jpg) · [15:46](evidence/third-20261229/before/946.jpg) · [33:05](evidence/third-20261229/before/1985.jpg)

The actual segmented bar marks Red Knell in the middle of floor two and Vesper at the last clearing of floor three. Their red mask and four-tooth horned design use Dean’s ideas. A purple dragon chest grants Echo cut every third hit this trip, then to the wearer of Drake edge. Vesper drops a rare mantle. Wayside chests have an independent 18% draw on other clears. These are prototype values. No forced stop or mandatory run count. A first content parse failed on the optional schedule. After fixing it, five normal party runs were still insufficient. Retuned the Crowned snail and Vesper and checked real XP, equipment, retreat, save and continuing to floor four. The seed-7 party cleared the arc on its fourth attempt, and 14/64 tested first clearings had a cache.

**Observed check** · In the seed-7 party test, the fourth climb passed both bosses and entered floor four. Recorded 27 Echo cuts. A separate sample found 14 wayside chests on 64 first clears. Checked both reward screens.

**Code** · [simulation/forest.rs](src/simulation/forest.rs) · [simulation/battle.rs](src/simulation/battle.rs) · [ui/battlefield.rs](src/ui/battlefield.rs)

**Tests** · [`two_bells_in_nine_rooms_then_keep_climbing`](evidence/third-20261229/release/checks/all.txt#L236) · [`wood_reuses_the_full_height_sweep_then_returns_from_floor_512`](evidence/third-20261229/release/checks/all.txt#L170)

**Frames and clips** · [Red Knell](evidence/third-20261229/release/gallery/2560x1020/mini-boss.png) · [Fight and chest](evidence/third-20261229/release/motion/dragon.mp4) · [Dragon chest](evidence/third-20261229/release/gallery/2560x1020/dragon.png) · [Vesper](evidence/third-20261229/release/gallery/2560x1020/boss.png) · [Rare mantle](evidence/third-20261229/release/gallery/2560x1020/boss-chest.png) · [Wayside find](evidence/third-20261229/release/gallery/2560x1020/cache.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[bells](evidence/third-20261229/logs/bells-a.txt) · [bells](evidence/third-20261229/logs/bells-b.txt) · [bells](evidence/third-20261229/logs/bells-c.txt) · [bells](evidence/third-20261229/logs/bells-d.txt) · [bosses](evidence/third-20261229/logs/bosses-a.txt) · [mini-boss](evidence/third-20261229/bells/1280x720/mini-boss.png) · [dragon](evidence/third-20261229/bells/1280x720/dragon.png) · [boss](evidence/third-20261229/bells/1280x720/boss.png) · [boss-chest](evidence/third-20261229/bells/1280x720/boss-chest.png) · [cache](evidence/third-20261229/bells/1280x720/cache.png) · [mini-boss](evidence/third-20261229/ward/2560x1020/mini-boss.png) · [boss](evidence/third-20261229/ward/2560x1020/boss.png) · [lantern](evidence/third-20261229/logs/lantern-a.txt) · [rescue](evidence/third-20261229/logs/rescue-d.txt)

</details>

**Scope** · Boss dates, rewards, tuning and chest odds are design choices. One successful party path does not measure general balance.

## [ARE-305](https://linear.app/harwood/issue/ARE-305/18-guide-house-construction-spatially) · Guide house construction spatially

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 17:51–18:41 · transcript 58, 59

Review plans can be overlooked. Lead a ready player to a spatial build opportunity, provide a way out and verify the post-build standing point and collision from more than one approach.

Before [17:58](evidence/third-20261229/before/1078.jpg) · [18:23](evidence/third-20261229/before/1103.jpg) · [18:43](evidence/third-20261229/before/1123.jpg) · [21:44](evidence/third-20261229/before/1304.jpg)

The ground ring and miniature gable mark an actual walk target beside the pond. Entry opens the plans without spending. Leaving cancels, re-entry and E work, and confirming resets to a verified exterior location 13.1 units away. A failing control test had pressed E mid-walk. It now waits for arrival and still checks both material debits and duplicate rejection.

**Observed check** · The ground marker opened plans on entry. Cancellation retained resources, re-entry worked, a second build was rejected and the completed house left the player 13.1 m away outdoors.

**Code** · [desktop.rs](src/desktop.rs) · [ui/town.rs](src/ui/town.rs)

**Tests** · [`a_ready_site_triggers_on_entry_cancel_keeps_supplies_build_resets_to_safe_ground`](evidence/third-20261229/release/checks/all.txt#L45) · [`native_input_path_from_empty_meadow`](evidence/third-20261229/release/checks/all.txt#L64)

**Frames and clips** · [Ready site](evidence/third-20261229/release/nella/18-foundation.png) · [Review on entry](evidence/third-20261229/release/nella/19-build.png) · [Exterior after building](evidence/third-20261229/release/nella/20-house.png) · [Controller after build](evidence/third-20261229/release/pad/11ha-empty-house.png)

**Logs** · [nella](evidence/third-20261229/release/nella/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt)

<details><summary>Earlier development evidence</summary>

[lantern](evidence/third-20261229/logs/lantern-a.txt) · [rescue](evidence/third-20261229/logs/rescue-d.txt) · [foundation](evidence/third-20261229/ward/1280x720/foundation.png) · [build](evidence/third-20261229/ward/1280x720/build.png) · [empty-house](evidence/third-20261229/ward/1280x720/empty-house.png)

</details>

**Scope** · The original placement concern was not proven. The new position and approach were tested directly.

## [ARE-306](https://linear.app/harwood/issue/ARE-306/19-resolve-construction-confirm-hierarchy) · Resolve Construction / Confirm hierarchy

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 18:56–21:40 · transcript 59, 60, 61, 62, 63, 64

Cost rows resemble choices and the house details are fragmented. Group image, title, purpose and exact spending into a single read with distinct confirm and cancel. Test insufficient funds, cancellation and exactly one debit.

Before [19:03](evidence/third-20261229/before/1143.jpg) · [20:07](evidence/third-20261229/before/1207.jpg) · [20:45](evidence/third-20261229/before/1245.jpg) · [21:41](evidence/third-20261229/before/1301.jpg)

An illustrated cost panel overlays the live site. Each material has icon, name, bag count, debit and remainder. Build and keep are separate focus targets. The turn-in reference informed the hierarchy. Costs are fixed, with no reward picker. See [the quest-completion reference](PLAYTEST-03-REFERENCES.md) for the inspected reward hierarchy.

**Observed check** · Inspected each cost, owned amount, remainder and both actions against the live scene. Confirm spent wood and stone once. Deferral kept both. Compared the hierarchy with the historical turn-in.

**Code** · [ui/town.rs](src/ui/town.rs) · [ui/system.rs](src/ui/system.rs)

**Tests** · [`plan_deferral_keeps_wood_and_stone_and_the_city_key_respects_modal_focus`](evidence/third-20261229/release/checks/all.txt#L69) · [`only_successful_costs_fly_and_they_settle_once`](evidence/third-20261229/release/checks/all.txt#L66)

**Frames and clips** · [House costs](evidence/third-20261229/release/venn/19-build.png) · [Compact panel](evidence/third-20261229/release/gallery/1280x720/build.png) · [Another plan on pad](evidence/third-20261229/release/pad/11o-plan.png) · [Existing buildings](evidence/third-20261229/release/gallery/3440x1440/projects.png)

**Logs** · [venn](evidence/third-20261229/release/venn/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [pad](evidence/third-20261229/release/pad/events.txt)

<details><summary>Earlier development evidence</summary>

[build](evidence/third-20261229/ward/1280x720/build.png) · [build](evidence/third-20261229/ward/2560x1020/build.png) · [lantern](evidence/third-20261229/logs/lantern-a.txt) · [rescue](evidence/third-20261229/logs/rescue-d.txt)

</details>

**Scope** · The historical quest end informed hierarchy. Construction costs are fixed debits.

## [ARE-307](https://linear.app/harwood/issue/ARE-307/20-clarify-spatial-markers-sign-and-tower) · Clarify spatial markers, sign and tower

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 13:16-13:25 and 21:54-23:01 · transcript 38, 47, 65, 66

The sign is visible after building. Check the pre-house condition. Make the stair, moving sky, large distant tower and quest markers guide real travel without permanent screen labels.

Before [03:01](evidence/third-20261229/before/181.jpg) · [13:20](evidence/third-20261229/before/800.jpg) · [21:44](evidence/third-20261229/before/1304.jpg) · [21:58](evidence/third-20261229/before/1318.jpg) · [22:33](evidence/third-20261229/before/1353.jpg)

The old sign spawned with the house. The physical board now belongs to the starting path and the tower is a 22-stage silhouette with drifting cloud banks. Openings and sightlines are visible before building. The door and waiting guard use rotating world-space question marks at range, then contextual hints.

**Observed check** · Checked the physical sign before construction and the skyline, cloud movement, rotating markers and a change from distant marker to local prompt at the expanded ward.

**Code** · [presentation/land.rs](src/presentation/land.rs) · [presentation/mod.rs](src/presentation/mod.rs)

**Tests** · [`actual_doors_and_manual_walking`](evidence/third-20261229/release/checks/all.txt#L46) · [`rescue_shortcuts_only_offer_real_residents_at_the_pond_and_house`](evidence/third-20261229/release/checks/all.txt#L87)

**Frames and clips** · [First sign](evidence/third-20261229/release/gallery/2560x1020/meadow-sign.png) · [Up the tower](evidence/third-20261229/release/gallery/3440x1440/high-stair.png) · [Drifting clouds](evidence/third-20261229/release/motion/clouds.mp4) · [Find a resident](evidence/third-20261229/release/gallery/2560x1020/ward-far.png) · [Moving marker](evidence/third-20261229/release/motion/markers.mp4) · [At the gate](evidence/third-20261229/release/gallery/2560x1020/ward-near.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [motion](evidence/third-20261229/release/motion/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[meadow](evidence/third-20261229/ward/1280x720/meadow.png) · [meadow-sign](evidence/third-20261229/ward/1280x720/meadow-sign.png) · [high-stair](evidence/third-20261229/ward/1280x720/high-stair.png) · [high-cloud](evidence/third-20261229/ward/1280x720/high-cloud.png) · [ward-far](evidence/third-20261229/ward/1280x720/ward-far.png) · [ward-near](evidence/third-20261229/ward/1280x720/ward-near.png) · [meadow](evidence/third-20261229/ward/2560x1020/meadow.png) · [ward-oblique](evidence/third-20261229/ward/2560x1020/ward-oblique.png)

</details>

**Scope** · Scale, tower silhouette and the marker treatment are visual interpretations.

## [ARE-308](https://linear.app/harwood/issue/ARE-308/21-introduce-companions-through-the-next-expedition) · Introduce companions through the next expedition

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 23:34-24:28 · transcript 67, 68

Both travelers already appear in the town immediately after construction. Stage the meeting on the next venture, make rescue and return meaningful, then place them in town. Verify interrupted runs and grandfather existing relationships.

Before [21:44](evidence/third-20261229/before/1304.jpg) · [21:58](evidence/third-20261229/before/1318.jpg) · [23:36](evidence/third-20261229/before/1416.jpg) · [24:12](evidence/third-20261229/before/1452.jpg)

New houses send you back to Lantern Wood. A win opens a path for two visible travellers. Early retreat leaves a rescue pending. After the win either retreat or a later defeat brings them to the hearth and the gate, with no automatic relationship or recruitment. A legacy house without the new flag keeps its occupants. The chapter validator now plays the rescue. Corrected two stale fixtures to account for an additional haul and one victory XP.

**Observed check** · New construction left an empty house. Early retreat kept the rescue pending. A win and return brought both people home. Existing occupants remained available after loading old visits.

**Code** · [simulation/battle.rs](src/simulation/battle.rs) · [simulation/city.rs](src/simulation/city.rs) · [presentation/mod.rs](src/presentation/mod.rs)

**Tests** · [`house_then_a_real_rescue_and_only_then_two_individual_contacts`](evidence/third-20261229/release/checks/all.txt#L186) · [`rescue_changes_scene_key_even_when_party_and_buildings_are_identical`](evidence/third-20261229/release/checks/all.txt#L33) · [`receipt_preserves_the_discovery_even_if_the_other_traveller_wasnt_heard_yet`](evidence/third-20261229/release/checks/all.txt#L86)

**Frames and clips** · [After construction](evidence/third-20261229/release/pad/11ha-empty-house.png) · [Rescue objective](evidence/third-20261229/release/nella/20a-search.png) · [Travellers in danger](evidence/third-20261229/release/pad/11i-trapped.png) · [Clear a way](evidence/third-20261229/release/motion/rescue.mp4) · [Rescue return](evidence/third-20261229/release/pad/11j-rescue.png) · [Two arrivals](evidence/third-20261229/release/nella/20e-arrival.png) · [Revisiting the empty scene](evidence/third-20261229/release/gallery/2560x1020/empty-house.png)

**Logs** · [pad](evidence/third-20261229/release/pad/events.txt) · [nella](evidence/third-20261229/release/nella/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[rescue](evidence/third-20261229/logs/rescue-b.txt) · [rescue](evidence/third-20261229/logs/rescue-c.txt) · [rescue](evidence/third-20261229/logs/rescue-d.txt) · [empty-house](evidence/third-20261229/ward/1280x720/empty-house.png) · [search](evidence/third-20261229/ward/1280x720/search.png) · [saved-two](evidence/third-20261229/ward/1280x720/saved-two.png) · [rescue-return](evidence/third-20261229/ward/1280x720/rescue-return.png) · [lantern](evidence/third-20261229/ward/1280x720/lantern.png) · [saved-two](evidence/third-20261229/dialogue/1280x720/saved-two.png)

</details>

**Scope** · The rescue gate applies to new construction. The migration retains residents on older visits.

## [ARE-309](https://linear.app/harwood/issue/ARE-309/22-center-the-dialogue-experience) · Center the dialogue experience

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 24:43-31:06 · transcript 70, 72, 73, 74, 75, 77, 78, 79, 80

The guest is present but player responses are separated by a stat block. Give both speakers a shared composition, player-side questions, optional stats and stable actions. Test first contact, trust, travel to the other person, recruitment and later conversations.

Before [25:19](evidence/third-20261229/before/1519.jpg) · [27:19](evidence/third-20261229/before/1639.jpg) · [28:22](evidence/third-20261229/before/1702.jpg) · [30:12](evidence/third-20261229/before/1812.jpg) · [30:50](evidence/third-20261229/before/1850.jpg)

Two speakers flank one reading area. The player asks, listens and chooses replies there. The original masked hero painting is unchanged. A new [full-length version](assets/ui/art-traveller.png) faces the resident and the optional date portrait setting is retained. Buttons for walking to the other person, stats, guide and town share a footer. Stats open separately and Back restores the line. Recruitment shows the class symbol. Resident dialogue acknowledges the rescue.

**Observed check** · Played the two recruitment orders, conversational branches, separate profile and return, trust, firewood payment and date. Plain listening preserved both dialogue randomness and recruitment state.

**Code** · [ui/people.rs](src/ui/people.rs) · [ui/exchange.rs](src/ui/exchange.rs) · [simulation/bonds.rs](src/simulation/bonds.rs)

**Tests** · [`listening_does_not_advance_the_dialogue_rng_or_recruitment`](evidence/third-20261229/release/checks/all.txt#L62) · [`only_successful_costs_fly_and_they_settle_once`](evidence/third-20261229/release/checks/all.txt#L66) · [`only_the_right_person_can_build_trust`](evidence/third-20261229/release/checks/all.txt#L108)

**Frames and clips** · [Meet Venn](evidence/third-20261229/release/venn/26b-introduction.png) · [At the hearth](evidence/third-20261229/release/nella/24-nella.png) · [Ask her name](evidence/third-20261229/release/nella/26a-name.png) · [Answer](evidence/third-20261229/release/nella/26d-replies.png) · [Trust feedback](evidence/third-20261229/release/pad/14-trust.png) · [Other companion](evidence/third-20261229/release/venn/32-left-out.png) · [Firewood payment](evidence/third-20261229/release/motion/payment.mp4) · [Time together](evidence/third-20261229/release/motion/date.mp4)

**Logs** · [venn](evidence/third-20261229/release/venn/events.txt) · [nella](evidence/third-20261229/release/nella/events.txt) · [pad](evidence/third-20261229/release/pad/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [art prompt and source](evidence/third-20261229/portrait.md)

<details><summary>Earlier development evidence</summary>

[voices](evidence/third-20261229/logs/voices-b.txt) · [duet](evidence/third-20261229/logs/duet-b.txt) · [hearth](evidence/third-20261229/dialogue/1280x720/hearth.png) · [name](evidence/third-20261229/dialogue/1280x720/name.png) · [meet-nella](evidence/third-20261229/dialogue/1280x720/meet-nella.png) · [ask-nella](evidence/third-20261229/dialogue/1280x720/ask-nella.png) · [nella](evidence/third-20261229/dialogue/1280x720/nella.png) · [trust](evidence/third-20261229/dialogue/1280x720/trust.png) · [staff](evidence/third-20261229/dialogue/1280x720/staff.png) · [left-behind](evidence/third-20261229/dialogue/1280x720/left-behind.png) · [heard-venn](evidence/third-20261229/dialogue/1280x720/heard-venn.png) · [date-you](evidence/third-20261229/dialogue/1280x720/date-you.png) · [Portrait source and prompt](evidence/third-20261229/portrait.md)

</details>

**Scope** · A new full-body illustration extends the existing masked avatar. The original portrait is preserved.

## [ARE-310](https://linear.app/harwood/issue/ARE-310/23-add-a-party-comparison-interface) · Add a party comparison interface

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 24:43-24:59 · transcript 69, 71

Static comparisons to the hero cannot compare two companions. Add a deliberate compare view with independent party choices, complete aligned data, meaningful differences and Back to the caller.

Before [24:50](evidence/third-20261229/before/1490.jpg) · [25:44](evidence/third-20261229/before/1544.jpg)

Compare builds opens a separate two-sided view. Current gear, role, membership, attacks and all eight combat numbers are visible. Pick either person or trade sides. LB/RB and LT/RT address separate columns. The table uses the displayed values for deltas. The test covers all distinct party pairs, two unrecruited contacts, Back and no changes to the underlying party.

**Observed check** · Compared both sides, including Venn and Nella before recruitment. Exercised all distinct party pairs and independent selection. The comparison left membership and gear intact.

**Code** · [ui/roster.rs](src/ui/roster.rs) · [ui/loadout.rs](src/ui/loadout.rs)

**Tests** · [`playtest03_comparison_selects_either_side_without_equipping_or_recruiting`](evidence/third-20261229/release/checks/all.txt#L70) · [`formation_and_a_fitted_tool_follow_the_selected_person`](evidence/third-20261229/release/checks/all.txt#L58)

**Frames and clips** · [Venn and Nella](evidence/third-20261229/release/pad/12f-both.png) · [From stats](evidence/third-20261229/release/pad/12d-profile.png) · [Choose either column](evidence/third-20261229/release/pad/12e-columns.png) · [Beyond hero comparisons](evidence/third-20261229/release/gallery/2560x1020/compare-pair.png) · [From conversation](evidence/third-20261229/release/nella/26h-compare.png)

**Logs** · [pad](evidence/third-20261229/release/pad/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [nella](evidence/third-20261229/release/nella/events.txt)

<details><summary>Earlier development evidence</summary>

[duet](evidence/third-20261229/logs/duet-b.txt) · [compare-hero](evidence/third-20261229/dialogue/1280x720/compare-hero.png) · [compare-pair](evidence/third-20261229/dialogue/1280x720/compare-pair.png) · [party](evidence/third-20261229/dialogue/1280x720/party.png) · [people](evidence/third-20261229/dialogue/1280x720/people.png)

</details>

**Scope** · Changes compare displayed values. They do not score an optimal build.

## [ARE-311](https://linear.app/harwood/issue/ARE-311/24-make-bag-and-money-access-persistent) · Make bag and money access persistent

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 38:36-38:52 and 40:04-40:17 · transcript 81, 94, 97

Brass is visible but separated from inventory. Provide a persistent purse and bag entry, category icons and direct return from inspection, including safe expedition and dialog handling.

Before [31:13](evidence/third-20261229/before/1873.jpg) · [38:41](evidence/third-20261229/before/2321.jpg) · [40:10](evidence/third-20261229/before/2410.jpg)

[Versioned reference](PLAYTEST-03-REFERENCES.md) distinguishes Blizzard’s open-bag currency from the player’s request for a balance on the closed bag. Inventory and equipment share category variants. The combined icon and purse opens with I, pointer or controller focus. Home, field, reports and conversations share one control. Trail finds and home stock remain separate. A field or decision overlay only permits inspection. A committed wish first updates the visible balance at collection. The portal and death transition suppress input.

**Observed check** · Checked the wallet and category icons in town, during a climb, in a conversation and on a report. Inspection in the field preserved the run and distinguished banked stock from finds.

**Code** · [ui/bag.rs](src/ui/bag.rs) · [ui/exchange.rs](src/ui/exchange.rs) · [ui/wardrobe.rs](src/ui/wardrobe.rs)

**Tests** · [`playtest03_purse_from_dialogue_trail_and_report_is_reversible`](evidence/third-20261229/release/checks/all.txt#L79) · [`playtest03_gear_and_inventory_pins_use_the_same_reserved_lane`](evidence/third-20261229/release/checks/all.txt#L75)

**Frames and clips** · [In the wood](evidence/third-20261229/release/gallery/2560x1020/trail-bag.png) · [At home](evidence/third-20261229/release/gallery/2560x1020/bag.png) · [On controller](evidence/third-20261229/release/pad/20-bag.png) · [Change category](evidence/third-20261229/release/gear/10-category.png) · [After an expedition](evidence/third-20261229/release/gear/18-purse.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [pad](evidence/third-20261229/release/pad/events.txt) · [gear](evidence/third-20261229/release/gear/events.txt)

<details><summary>Earlier development evidence</summary>

[gear](evidence/third-20261229/logs/gear-notebook.txt) · [purse](evidence/third-20261229/logs/purse-d.txt) · [gear](evidence/third-20261229/logs/gear-b.txt) · [stores](evidence/third-20261229/outfit/1280x720/stores.png) · [trail-bag](evidence/third-20261229/outfit/1280x720/trail-bag.png) · [report](evidence/third-20261229/outfit/1280x720/report.png) · [receipt](evidence/third-20261229/outfit/1280x720/receipt.png) · [parry](evidence/third-20261229/outfit/1280x720/parry.png) · [ask-nella](evidence/third-20261229/outfit/1280x720/ask-nella.png) · [gear-bag](evidence/third-20261229/outfit/2560x1020/gear-bag.png) · [city-first](evidence/third-20261229/outfit/2560x1020/city-first.png)

</details>

**Scope** · Transitions and the title omit field controls. The closed-bag money display is a First Light adaptation.

## [ARE-312](https://linear.app/harwood/issue/ARE-312/25-diversify-gear-and-expand-equipment-ui) · Diversify gear and expand equipment UI

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 39:18-39:58 · transcript 95, 96

The paper doll has few meaningful slots. Consolidate versioned reference evidence before expanding equipment. Include head, ring and boot items with understandable per-person effects, item ownership, real equip and remove actions, compatibility and saves.

Before [39:28](evidence/third-20261229/before/2368.jpg) · [39:49](evidence/third-20261229/before/2389.jpg) · [39:54](evidence/third-20261229/before/2394.jpg)

[Equipment reference](PLAYTEST-03-REFERENCES.md) records the anatomical slots, interfaces, version limits, settings reports, tradeoffs and a deduplicated task map. Both WoW hover reports are dated separately. Shared compatibility and preview logic cover hand, coat, head, boots, both rings and all eight stats. The wardrobe shows worn and free pieces separately, the selected wearer, destination, automatic return of replacements, lost tool effects and drag targets. Seven pieces rotate through second clearings after the house. The local rehearsal earned a full set on seven returns. The updated default sorts by body position and keeps the cleric’s stair lens discoverable. Equipment comparisons use actual active modifiers at the current level. Both earlier WoW hover reports retain their dates and source type.

**Observed check** · Seven real returns supplied six wearable positions. Checked 126 swaps and compatibility cases, matching rings on distinct fingers, selected destinations, rejected drags, other wearers and mid-climb reload.

**Code** · [ui/wardrobe.rs](src/ui/wardrobe.rs) · [ui/pointer.rs](src/ui/pointer.rs) · [domain.rs](src/domain.rs) · [simulation/city.rs](src/simulation/city.rs)

**Tests** · [`six_slots_two_fingers_and_the_forecast_survive_rotation_and_resume`](evidence/third-20261229/release/checks/all.txt#L193) · [`playtest03_select_destination_and_drag_each_finger_independently`](evidence/third-20261229/release/checks/all.txt#L81) · [`playtest03_gear_and_inventory_pins_use_the_same_reserved_lane`](evidence/third-20261229/release/checks/all.txt#L75) · [`mouse_over_a_previous_coat_does_not_redirect_keyboard_e_on_a_new_wearer`](evidence/third-20261229/release/checks/all.txt#L63)

**Frames and clips** · [Choose a ring](evidence/third-20261229/release/gear/04a-selected.png) · [Headpiece](evidence/third-20261229/release/gear/03-new-hat.png) · [Boots](evidence/third-20261229/release/gear/04-boots.png) · [Preview right](evidence/third-20261229/release/gear/05-right.png) · [Drag to left](evidence/third-20261229/release/gear/06-left.png) · [Two matching rings](evidence/third-20261229/release/gear/07-worn.png) · [Remove one](evidence/third-20261229/release/gear/08-one.png) · [Copper](evidence/third-20261229/release/gear/09-other.png) · [Venn](evidence/third-20261229/release/gear/09a-venn.png) · [Nella](evidence/third-20261229/release/gear/09b-nella.png) · [Drop at 720p](evidence/third-20261229/release/gear-small/06-left.png) · [Worn at 1440p](evidence/third-20261229/release/gear-wide/07-worn.png)

**Logs** · [gear](evidence/third-20261229/release/gear/events.txt) · [gear-small](evidence/third-20261229/release/gear-small/events.txt) · [gear-wide](evidence/third-20261229/release/gear-wide/events.txt)

<details><summary>Earlier development evidence</summary>

[gear](evidence/third-20261229/logs/gear-notebook.txt) · [gear](evidence/third-20261229/logs/gear-b.txt) · [gear](evidence/third-20261229/logs/gear-c.txt) · [gear-first](evidence/third-20261229/outfit/1280x720/gear-first.png) · [gear-set](evidence/third-20261229/outfit/1280x720/gear-set.png) · [gear-ring](evidence/third-20261229/outfit/1280x720/gear-ring.png) · [gear-bag](evidence/third-20261229/outfit/1280x720/gear-bag.png) · [gear-hood](evidence/third-20261229/outfit/1280x720/gear-hood.png) · [gear-band](evidence/third-20261229/outfit/2560x1020/gear-band.png) · [gear-boots](evidence/third-20261229/outfit/2560x1020/gear-boots.png) · [gear-nella](evidence/third-20261229/outfit/2560x1020/gear-nella.png) · [gear](evidence/third-20261229/outfit/2560x1020/gear.png)

A scripted fingertip crossing another item on the way to the second ring initially displaced the choice. [Reproduction](evidence/third-20261229/logs/ring-regression.txt). Pinning the chosen piece until a new selection or drag, then checking every wearer in the actual party order, restored the full path. [04a-selected](evidence/third-20261229/press/04a-selected.png) · [05-right](evidence/third-20261229/press/05-right.png) · [06-left](evidence/third-20261229/press/06-left.png) · [07-worn](evidence/third-20261229/press/07-worn.png) · [08-one](evidence/third-20261229/press/08-one.png) · [09-other](evidence/third-20261229/press/09-other.png) · [09a-venn](evidence/third-20261229/press/09a-venn.png) · [09b-nella](evidence/third-20261229/press/09b-nella.png) · [17-preserved](evidence/third-20261229/press/17-preserved.png) · [equipment.log](evidence/third-20261229/press/equipment.log)

</details>

**Scope** · Both dated WoW reports and the supplied Maxroll summaries are identified separately. Gear rotation and values remain tunable.

## [ARE-313](https://linear.app/harwood/issue/ARE-313/26-simplify-wishing-pond-tossing) · Simplify wishing-pond tossing

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 40:22-40:42 and 46:56-48:08 · transcript 98, 99, 109, 110

The toss screen first asks for a junk type. Make a generic toss easy, allow multiple or all junk and show different physical flights. Test payment, safe inventory exclusions, feedback, cancel and resume. Keep the ambiguous navigation remark open.

Before [40:34](evidence/third-20261229/before/2434.jpg) · [46:58](evidence/third-20261229/before/2818.jpg) · [47:32](evidence/third-20261229/before/2852.jpg) · [48:05](evidence/third-20261229/before/2885.jpg)

`simulation` validates a single basket against junk, reserves protected stock and commits one wish per piece. The shore light opens a generic one-piece toss. Aiming, individual stacks, quantity, all, and three launch angles share the same preview and flight solver in `presentation/pond.rs`. At most nine representative objects fly. The receipt credits the full basket and aggregates the gifts. Back before a throw is free.

**Observed check** · Single, mixed and all-junk baskets were exercised. Skip, low and loft each settled 307 pieces to the same 1,763 brass and 75 gifts as singles. A saved receipt survived reload. Protected items stayed out.

**Code** · [ui/pond.rs](src/ui/pond.rs) · [simulation/pond.rs](src/simulation/pond.rs) · [presentation/pond.rs](src/presentation/pond.rs)

**Tests** · [`the_whole_junk_pile_preserves_singles_gold_and_protected_stock`](evidence/third-20261229/release/checks/all.txt#L198) · [`playtest03_controller_mixed_wish_can_change_and_cancel_then_settle_once`](evidence/third-20261229/release/checks/all.txt#L73) · [`styles_conserve_landing_and_gravity_across_the_fan`](evidence/third-20261229/release/checks/all.txt#L32)

**Frames and clips** · [Mixed basket](evidence/third-20261229/release/gear/19-skip.png) · [Toss and collect](evidence/third-20261229/release/motion/wish.mp4) · [Skip arc](evidence/third-20261229/release/gear/20-spray.png) · [Banked gifts](evidence/third-20261229/release/gear/21-banked.png) · [After reload](evidence/third-20261229/release/gear/22-reopened.png) · [Low arc](evidence/third-20261229/release/nella/62-low-arc.png) · [High arc](evidence/third-20261229/release/gallery/3440x1440/junk-high.png)

**Logs** · [gear](evidence/third-20261229/release/gear/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [nella](evidence/third-20261229/release/nella/events.txt) · [gallery](evidence/third-20261229/release/gallery/commands.jsonl)

<details><summary>Earlier development evidence</summary>

[wish](evidence/third-20261229/logs/wish-b.txt) · 135 contacts in the pond. Each of three 307-piece batches matched 307 singles (1,763 brass and 75 gifts). Also checked save round trips, rejection of non-junk and reaching the shore on foot. [shore](evidence/third-20261229/wishes/1280x720/shore.png) · [junk-list](evidence/third-20261229/wishes/1280x720/junk-list.png) · [junk-all](evidence/third-20261229/wishes/1280x720/junk-all.png) · [junk-low](evidence/third-20261229/wishes/1280x720/junk-low.png) · [junk-high](evidence/third-20261229/wishes/1280x720/junk-high.png) · [junk-paid](evidence/third-20261229/wishes/1280x720/junk-paid.png) · [skip](evidence/third-20261229/wishes/2560x1020/skip.png) · [splash](evidence/third-20261229/wishes/2560x1020/splash.png) · [coins](evidence/third-20261229/wishes/2560x1020/coins.png) · [wish](evidence/third-20261229/wishes/2560x1020/wish.png).

The controller exercise settled a 28-piece mixed wish for 133 brass, one Singing tin and six Street tracings. Reopening the thirteenth test trip preserved the result. [19-skip](evidence/third-20261229/press/19-skip.png) · [21-banked](evidence/third-20261229/press/21-banked.png) · [22-reopened](evidence/third-20261229/press/22-reopened.png) · [events.txt](evidence/third-20261229/press/events.txt)

</details>

**Scope** · Up to nine objects depict the basket. The selected arc changes trajectory, while the ledger settles every piece.

## [ARE-314](https://linear.app/harwood/issue/ARE-314/27-grow-the-walkable-city-and-meaningful-plots) · Grow the walkable city and meaningful plots

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Medium · 48:14-49:43 · transcript 111, 112

The meadow boundary provides little evidence of a city growing. Extend reachable ground, telegraph available and future plots and connect local flora or fauna, cost and people to actual uses. The suggested nine units are a design experiment.

Before [48:22](evidence/third-20261229/before/2902.jpg) · [48:58](evidence/third-20261229/before/2938.jpg) · [49:27](evidence/third-20261229/before/2967.jpg)

Tried the suggested top-centre layout. `content/world.ron` and `presentation/land/plots.rs` keep the same ward and exits. Building the house opens nine adjoining 30 × 30 m clearings, with a walking grid, varied ground, plants and animated pollinators. L or City map opens the survey. Walk to each site, inspect a real plan and its costs, then choose whether to spend. The old workbenches, Copper, Sela’s East Street counter and keeper use their existing conditions. Five possible plots are marked Unplanned and have no spend action.

**Observed check** · Checked 162 connections with and without construction. Walked to the western site, inspected costs and built with the pad. Copper appeared. Future plots had no spend action.

**Code** · [ui/district.rs](src/ui/district.rs) · [presentation/land/plots.rs](src/presentation/land/plots.rs)

**Tests** · [`playtest03_connected_district_all_landings_and_build`](evidence/third-20261229/release/checks/all.txt#L71) · [`actual_doors_and_manual_walking`](evidence/third-20261229/release/checks/all.txt#L46)

**Frames and clips** · [All nine plots](evidence/third-20261229/release/gallery/2560x1020/plots.png) · [Walk west](evidence/third-20261229/release/pad/11m-west.png) · [Arrive at a site](evidence/third-20261229/release/pad/11n-site.png) · [Review cost](evidence/third-20261229/release/pad/11o-plan.png) · [After building](evidence/third-20261229/release/gallery/3440x1440/plot-built.png) · [Future use](evidence/third-20261229/release/gallery/1280x720/plot-future.png) · [Local landscape](evidence/third-20261229/release/gallery/2560x1020/plot-9.png) · [Home square](evidence/third-20261229/release/pad/11k-here.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [pad](evidence/third-20261229/release/pad/events.txt)

<details><summary>Earlier development evidence</summary>

[district](evidence/third-20261229/logs/district-c.txt) · 162 directed routes, including same-site stops, before and after construction. Checked static and live collision each step. Controller pointer selected a plot, walked, spent the glassworks cost, verified Copper and reached the stall. The first test failed when the harness pointed in walking mode. The passing case selects hand mode first. [plots](evidence/third-20261229/district/1280x720/plots.png) · [plot-future](evidence/third-20261229/district/1280x720/plot-future.png) · [plot-ready](evidence/third-20261229/district/1280x720/plot-ready.png) · [plot-built](evidence/third-20261229/district/1280x720/plot-built.png) · [plot-1](evidence/third-20261229/district/1280x720/plot-1.png) · [plot-2](evidence/third-20261229/district/1280x720/plot-2.png) · [plot-3](evidence/third-20261229/district/1280x720/plot-3.png) · [plot-4](evidence/third-20261229/district/1280x720/plot-4.png) · [plot-5](evidence/third-20261229/district/1280x720/plot-5.png) · [plot-6](evidence/third-20261229/district/1280x720/plot-6.png) · [plot-7](evidence/third-20261229/district/1280x720/plot-7.png) · [plot-8](evidence/third-20261229/district/1280x720/plot-8.png) · [plot-9](evidence/third-20261229/district/1280x720/plot-9.png) · [plot-works](evidence/third-20261229/district/2560x1020/plot-works.png) · [plot-copper](evidence/third-20261229/district/2560x1020/plot-copper.png) · [plot-home](evidence/third-20261229/district/2560x1020/plot-home.png) · [chart](evidence/third-20261229/district/2560x1020/chart.png).

</details>

**Scope** · The 3 × 3 plan is a prototype. Five plots have no spending action.

## [ARE-315](https://linear.app/harwood/issue/ARE-315/28-polish-the-title-and-opening) · Polish the title and opening

**Done** · [30 December evidence](PLAYTEST-03-CLOSURE.md) · Low · 01:19-02:32 and 02:55-03:01 · transcript 13, 14, 15, 16, 17, 18, 19

The empty Continue slot and detached Quit draw attention away from starting. Keep a unified menu with New Game first, real Continue only when available, then Quit. Retain the frame, typography and ordered opening. One-word branding is optional.

Before [01:20](evidence/third-20261229/before/80.jpg) · [02:17](evidence/third-20261229/before/137.jpg) · [02:49](evidence/third-20261229/before/169.jpg) · [02:56](evidence/third-20261229/before/176.jpg) · [03:01](evidence/third-20261229/before/181.jpg)

`ui/dawn.rs` gives the one-word Anemoia mark and its moving reflection a single menu. New Game comes first. Continue appears immediately below only with a readable journey, keeps default focus when one exists and retains paging. Quit shares the same group. A traced border and glint replace the plain fade while preserving the weight, hierarchy and camera landing before The Meadow. The title camera looks clear of the sign. The curved bank now hides the pond’s square outer edge. The opening clock finishes the camera arc at 4.55 s. The frame follows at 4.61 s, the title at 4.80 s, and both dissolve before narration at 8 s.

**Observed check** · Checked empty, readable, multiple and unreadable save states, Continue and New Game. Viewed the opening arc and title in motion. All ten original hashes stayed unchanged across copied-save trials.

**Code** · [ui/dawn.rs](src/ui/dawn.rs) · [visits.rs](src/visits.rs) · [desktop.rs](src/desktop.rs)

**Tests** · [`playtest03_title_only_offers_real_visits_and_never_overwrites`](evidence/third-20261229/release/checks/all.txt#L82) · [`title_does_not_write_or_replace_any_other_visit`](evidence/third-20261229/release/checks/all.txt#L95) · [`interrupted_write_preserves_last_commit_and_skips_incomplete_reservations`](evidence/third-20261229/release/checks/all.txt#L94)

**Frames and clips** · [No previous visit](evidence/third-20261229/release/gallery/2560x1020/title.png) · [Six-trip copy](evidence/third-20261229/release/dawn/00-title.png) · [Wordmark in motion](evidence/third-20261229/release/motion/title.mp4) · [New Game](evidence/third-20261229/release/motion/opening.mp4) · [Look down](evidence/third-20261229/release/nella/00-water.png) · [Land on the pond](evidence/third-20261229/release/nella/00-landed.png) · [Framed title](evidence/third-20261229/release/nella/01-intro.png) · [Narrator](evidence/third-20261229/release/nella/01b-narration.png) · [Continue after saving](evidence/third-20261229/release/dawn/11-reopened.png) · [Grove copy](evidence/third-20261229/release/grove/11-reopened.png) · [Light copy](evidence/third-20261229/release/light/11-reopened.png) · [Wood copy](evidence/third-20261229/release/wood/11-reopened.png)

**Logs** · [gallery](evidence/third-20261229/release/gallery/commands.jsonl) · [dawn](evidence/third-20261229/release/dawn/events.txt) · [motion](evidence/third-20261229/release/motion/commands.jsonl) · [nella](evidence/third-20261229/release/nella/events.txt) · [grove](evidence/third-20261229/release/grove/events.txt) · [light](evidence/third-20261229/release/light/events.txt) · [wood](evidence/third-20261229/release/wood/events.txt) · [timing](evidence/third-20261229/release/motion/opening.csv) · [resume check](evidence/third-20261229/release/continue.json)

<details><summary>Earlier development evidence</summary>

[title](evidence/third-20261229/morning/1280x720/title.png) · [overhead](evidence/third-20261229/morning/1280x720/overhead.png) · [orbit](evidence/third-20261229/morning/1280x720/orbit.png) · [landed](evidence/third-20261229/morning/1280x720/landed.png) · [intro](evidence/third-20261229/morning/1280x720/intro.png) · [outro](evidence/third-20261229/morning/1280x720/outro.png) · [meadow](evidence/third-20261229/morning/1280x720/meadow.png) · [title](evidence/third-20261229/morning/2560x1020/title.png) · [intro](evidence/third-20261229/morning/2560x1020/intro.png) · [meadow](evidence/third-20261229/morning/2560x1020/meadow.png) · [migrate.log](evidence/third-20261229/morning/migrate.log)

</details>

**Scope** · The wordmark and light trace are a reversible artistic choice. The copies were played in separate folders.
