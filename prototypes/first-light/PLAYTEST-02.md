# First Light · Recorded playtest 02

**29 December 2026 UTC · Windows · native Bevy prototype**

[Open the visual review](evidence/second-20261229/ready/index.html) · [Bags and rewards comparison](evidence/second-20261229/ready/comparison.md) · [Checks, corrections and limits](evidence/second-20261229/ready/diagnostics.md)

For the expandable comparisons and films, open `evidence/second-20261229/ready/index.html` in Edge from the prototype folder. If an editor preview cannot play a clip, the frame and log links below also work independently. [Local link audit](evidence/second-20261229/ready/logs/links.json) · [Offline Edge check](evidence/second-20261229/ready/logs/review-browser.log)

**24 issues checked** across the new build. The [80 regular test passes](evidence/second-20261229/ready/logs/build.log) and the [separate GPU pass](evidence/second-20261229/ready/logs/last-lantern-final-02.log) include the final resting-glove adjustment. The local folder includes a copy of the prior visit for Continue. The [tested ZIP](evidence/second-20261229/ready/logs/package.txt) is clean. The keyboard, mouse and pad checks used native application events and offscreen rendering. Hardware feel remains untested.

| Area | Check |
| --- | --- |
| 01–05 · Title, opening, focus | [Timed opening](evidence/second-20261229/ready/film/opening.mp4) · [Imported receipt](evidence/second-20261229/ready/continued/00-old-settled.png) · [Window pebble](evidence/second-20261229/ready/pad/11a-window-pebble.png) |
| 06–10 · Victory, loot and construction | [Held report](evidence/second-20261229/ready/film/report.mp4) · [Delivery](evidence/second-20261229/ready/film/haul.mp4) · [House](evidence/second-20261229/ready/venn/19-build.png) |
| 11–14 · Lantern Wood and the ward | [Select](evidence/second-20261229/ready/match/tower-expanded.png) · [Route on return](evidence/second-20261229/ready/match/receipt-map.png) · [Floor crossing](evidence/second-20261229/ready/film/climb.mp4) · [Signs](evidence/second-20261229/ready/match/ward-near.png) |
| 15–18 · Conversations | [First exchange](evidence/second-20261229/ready/nella/26a-name.png) · [Gift](evidence/second-20261229/ready/venn/68a-keepsake.png) · [Date](evidence/second-20261229/ready/film/date.mp4) |
| 19–24 · History, management and checks | [Controls](../../AGENTS.md) · [Both moves](evidence/second-20261229/ready/film/formation.mp4) · [Bag](evidence/second-20261229/ready/match/gear-spare.png) · [Contacts](evidence/second-20261229/ready/match/people-venn.png) · [Workshop](evidence/second-20261229/ready/pad/19e-street.png) |

The 31-minute capture is the current baseline. Its file ends in 19-29-08 and runs 31:36 by media metadata. The earlier recording available here ends in 19-18-42 and runs 9:18. I did not find a 19-16-42 recording in the supplied folder. [Both available recordings](evidence/second-20261229/ready/logs/captures.csv) report 2560 × 1020. Times below are elapsed. Where the transcript and image differ, the image locates the issue and the playtest identifies the desired change. The approved previous build and starting profiles are inputs only.

[User’s Window pebble still](evidence/second-20261229/First-Light-A-overlap.png) · [Before sequence](evidence/second-20261229/before-sheet-transitions.jpg) · [Published reference screenshots](evidence/second-20261229/references/README.md) · [Native-size details](evidence/second-20261229/references/index.html)

Each issue names a symptom, the reasoning behind the change, an observable acceptance check and its current evidence. The controls, save safety, readability and loop are required. The exact cube scale, layout, wording, prior-run comparison, hover and house cinematics and visibility of a date portrait were proposals. No exact source game or UI edition was prescribed. Private footage, stills and logs are kept under ignored paths.

## FL2-01 · Launch and save isolation · Verified

[Earlier opening](evidence/second-20261229/earlier-3.jpg) · [0:00](evidence/second-20261229/before-0.jpg)

Both captures open on a live scene. A title must not advance a continued visit or make New Game destructive.

**Acceptance**  New Game starts an independent slot. Continue reopens the intended visit, including its held receipt. Reopening and closing the title preserve old bytes and recover interrupted writes.

**Change**  `src/visits.rs` reads the title shelf without writing. Starting fresh reserves a new slot. Continuing an older visit forks it, including a held receipt. New Game, recovery from incomplete writes and title cancellation passed. The Grove visit reopened to its old result with the same 27 journal events, then completed and reopened trip 3. Light and Wood progressed from 2 to 3 and 3 to 4 trips on separate copies. All four original hashes match their baselines.

**Evidence**  [Fresh title](evidence/second-20261229/ready/nella/00-title.png) · [Previous build](evidence/second-20261229/ready/continued/00-title.png) · [Held receipt](evidence/second-20261229/ready/continued/00-old-settled.png) · [After the next outing](evidence/second-20261229/ready/continued/11-reopened.png) · [Light copy](evidence/second-20261229/ready/light/11-reopened.png) · [Wood copy](evidence/second-20261229/ready/wood/11-reopened.png) · [Isolation tests](evidence/second-20261229/ready/logs/build.log) · [Grove inputs](evidence/second-20261229/ready/logs/migrate.log) · [Original hashes](evidence/second-20261229/ready/logs/integrity.csv) · [Extracted ZIP retest](evidence/second-20261229/ready/logs/package-resume.log)

## FL2-02 · Meadow camera and narration · Verified

[Earlier opening](evidence/second-20261229/earlier-3.jpg) · [0:00](evidence/second-20261229/before-0.jpg) · [0:05](evidence/second-20261229/before-5.jpg)

The earlier image stacks three headings. The later frame has a quiet reflection but a detached action.

**Acceptance**  On New Game, look down at the pond, arc to the existing view in about 8 s, dissolve an ornate roughly 72 px inset and bold bottom title “The Meadow”, then reveal a short text narrator by the reflection. No new voice track. The eight seconds cover the full arc, title and dissolution together. Use the narrator to introduce later concepts as well. Audio is deferred. Land on the existing frame first, then dissolve the border and title in and out, all before the first narrator words. Inspect a timed render.

**Change**  `src/ui/dawn.rs` and the meadow camera use one clock. The camera settles by frame 137 (4.567 s at 30 fps). Against the settled image, middle-edge and left-title changes crossed the measurement thresholds at 4.867 and 5.133 s and cleared by 7.567 s. The narrator starts at 8 s and crosses the text threshold at 8.167 s. The inset uses 72 physical pixels on the checked window sizes. The heavy lettering and single text voice keep the reflection visible.

**Evidence**  [Timed opening](evidence/second-20261229/ready/film/opening.mp4) · [Camera transforms](evidence/second-20261229/ready/film/opening-clock.csv) · [Separate image regions](evidence/second-20261229/ready/film/opening-timing.csv) · [Bold title](evidence/second-20261229/ready/wide/intro.png) · [Narrator](evidence/second-20261229/ready/match/meadow.png)

## FL2-03 · Follow the glint · Verified

[0:05](evidence/second-20261229/before-5.jpg) · [0:10](evidence/second-20261229/before-10.jpg)

Click the light where the action lives. Keep the assisted walk.

**Acceptance**  A, E and a click on the world glint work. Movement cancels guidance. The opening hides unrelated HUD and narration waits for the title.

**Change**  `src/ui/dawn.rs` projects a clickable invitation onto the water. The narrator introduces the remembered house and guiding lights. `WalkStair` uses the same interruptible route for the glint, E and A. The pointer run clicked the projection at UI point (556.22, 200.95). The second run used E. The synthetic controller exercised walking, looking, switching the cursor off and using A.

**Evidence**  [Reflection](evidence/second-20261229/ready/venn/02-meadow.png) · [Approaching the water](evidence/second-20261229/ready/venn/03-pond.png) · [Pad approach](evidence/second-20261229/ready/pad/04-pad-walk.png) · [Pointer input 10](evidence/second-20261229/ready/logs/venn.log) · [Key E input 10](evidence/second-20261229/ready/logs/walk.log) · [A input 20](evidence/second-20261229/ready/logs/pad.log) · [Manual walking tests](evidence/second-20261229/ready/logs/build.log)

## FL2-04 · One cursor, three inputs · Verified · synthetic input

[8:45](evidence/second-20261229/before-525.jpg) · [15:45](evidence/second-20261229/before-945.jpg) · [16:00](evidence/second-20261229/before-960.jpg) · [16:45](evidence/second-20261229/before-1005.jpg)

The hand is helpful. A remote, duplicated A and a rectangular outline over slanted buttons make the active action hard to identify.

**Acceptance**  Finger, fading ghosts and a release pulse work for mouse and pad. D-pad, stick, Tab, keyboard and pointer reach controls. Focus follows the button silhouette with one aligned A. No release through overlays.

**Change**  `src/controls.rs`, `src/ui/ink.rs`, `src/ui/pointer.rs` and `src/ui/widgets.rs` bind the press and release to the same action. The painted hand leaves ghosts and the focus ring follows the slanted face. After 180 ms at rest the glove turns away from a delivery tile’s label or softens over button text. The fingertip stays fixed. Movement and pressing immediately restore it. Navigate by Tab, directions, stick or pointer. The harness checks both input layouts across eight sizes and 2,210 virtual fingertip activations. Native synthetic controller events exercised controls and drag. Hardware feel remains a separate human check.

**Evidence**  [Moving hand](evidence/second-20261229/ready/pad/17a-hand-start.png) · [Trail](evidence/second-20261229/ready/pad/17a-hand-end.png) · [A on the slanted action](evidence/second-20261229/ready/pad/12a-reveal.png) · [Rectangular focus](evidence/second-20261229/ready/pad/11c-performance-hover.png) · [Close](evidence/second-20261229/ready/pad/11d-close.png) · [Gamepad input log](evidence/second-20261229/ready/logs/pad.log) · [Bounds and releases](evidence/second-20261229/ready/logs/build.log)

## FL2-05 · Count and focus collision · Verified

[9:00](evidence/second-20261229/before-540.jpg) · [25:30](evidence/second-20261229/before-1530.jpg) · [30:58](evidence/second-20261229/before-1858.jpg) · [User still](evidence/second-20261229/First-Light-A-overlap.png)

A covers the Window pebble total. Separate the button affordance from quantity.

**Acceptance**  On every focusable grid item, pad focus is inset on a dedicated side. The stack count and pad prompt never overlap at captured, compact or ultrawide sizes.

**Change**  `src/ui/returns.rs` reserves the upper left for confirmation and the upper right for quantities. `bag.rs` and `wardrobe.rs` separate these marks in their own grids. The final glove position leaves the item name exposed at the center of the tile. The geometry check covers all eight reveal positions at three widths and stack sizes through u32::MAX. The second inventory row and the catch also have separate focus positions.

**Evidence**  [Same pebble after fix](evidence/second-20261229/ready/pad/11a-window-pebble.png) · [Bottom row](evidence/second-20261229/ready/pad/11b-bottom-item.png) · [Spare stack](evidence/second-20261229/ready/pad/17b-gear-landing.png) · [Bag](evidence/second-20261229/ready/pad/20-bag.png) · [Reveal, focus and resize tests](evidence/second-20261229/ready/logs/build.log)

## FL2-06 · Combat language and pause · Verified · synthetic pad, mouse and keys

[0:35](evidence/second-20261229/before-35.jpg) · [30:15](evidence/second-20261229/before-1815.jpg) · [30:25](evidence/second-20261229/before-1825.jpg) · [30:31](evidence/second-20261229/before-1831.jpg)

Tiny RT and the reuse of X obscure distinct actions. Pause existed but was hard to use during short wins.

**Acceptance**  Use colored Xbox faces, legible triggers, distinct actions and keyboard equivalents. Pause Auto with a single command. Press or click the reward area to hold, read, resume or proceed without double settlement. Press and hold on the wood victory report with the pointer or A. Releasing leaves the report visible until explicit resume. Check Offer separately.

**Change**  `src/controls.rs` and `src/ui/battlefield.rs` give LT to following or gathering, RT to parry, RB to assistance, X to catching and Y to speed. Start and Space pause. A press on the victory report latches a reading hold. Release keeps it open. Another press or the pause control resumes. The pointer run held and released, resumed with Space and paused again. Synthetic A and Start exercised the same report. The separate timed Offer remained visible while held. The film uses a timed hold, while the input logs record actual control events.

**Evidence**  [RT and RB](evidence/second-20261229/ready/pad/05b-rt-prompt.png) · [X to catch](evidence/second-20261229/ready/pad/06b-catch-prompt.png) · [Pointer held](evidence/second-20261229/ready/venn/07-pointer-held.png) · [Back to counting down](evidence/second-20261229/ready/venn/07a-resumed.png) · [Space held](evidence/second-20261229/ready/venn/08-held-loot.png) · [A held](evidence/second-20261229/ready/pad/07-a-report.png) · [Start held](evidence/second-20261229/ready/pad/07-held.png) · [Two-second hold](evidence/second-20261229/ready/film/report.mp4) · [Offer held](evidence/second-20261229/ready/venn/51b-held.png) · [Press and release](evidence/second-20261229/ready/logs/venn.log) · [Synthetic controller](evidence/second-20261229/ready/logs/pad.log)

## FL2-07 · Clear return accounting · Verified

[1:29](evidence/second-20261229/before-89.jpg) · [2:40](evidence/second-20261229/before-160.jpg) · [8:00](evidence/second-20261229/before-480.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

End totals read like duplicate gains and zero looks like a loss. A catch roll is not an item count. The ask was to “borrow verbatim” from Final Fantasy, Diablo, World of Warcraft and Expedition 33. The specific screens were left open.

**Acceptance**  Use grouped, labeled loot with one prominent gain and total. Inspect both rows in a fixed detail area. Explain old stock, earned, kept and lost, catch outcome and Guard. Show what a field case does.

**Change**  `src/ui/returns.rs` and `src/ui/bag.rs` separate the delivered gain from total stock. A stable detail tray shows previous stock, found, lost, kept and current stock for the selected item. Both rows remain visible. A caught creature identifies its case, talent, effect and escape result. An escape roll is explained only when applicable. A lost catch cannot be equipped.

**Evidence**  [Stack accounting](evidence/second-20261229/ready/match/fall.png) · [First row](evidence/second-20261229/ready/pad/11a-window-pebble.png) · [Second row](evidence/second-20261229/ready/pad/11b-bottom-item.png) · [Guard and safe return](evidence/second-20261229/ready/pad/11b-catch.png) · [Escaped and retained catches](evidence/second-20261229/ready/match/risk.png) · [Inventory totals](evidence/second-20261229/ready/pad/20-bag.png) · [Defeat and repeat inspection](evidence/second-20261229/ready/logs/build.log) · [Reference comparison](evidence/second-20261229/ready/comparison.md)

## FL2-08 · A rewarding reveal · Verified

[1:29](evidence/second-20261229/before-89.jpg) · [10:30](evidence/second-20261229/before-630.jpg) · [30:55](evidence/second-20261229/before-1855.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

A staggered reveal makes the haul feel earned. A hover movie was tentative and could bury a bottom row.

**Acceptance**  Stagger items, count up from zero over roughly 1.5–2 s with bounded duration, add a restrained inspection effect and keep selection usable. Replaying motion never changes balances.

**Change**  `Deal` in `src/ui/returns.rs` staggers up to eight entries by 64 ms each. Each count eases over 1.53 s, ending by 1.978 s for the last. A brief glint and inspection tray respond immediately to hover. The proposed item cinematic stays optional so scanning the bag never takes control away. The receipt is read-only, including after Back and reload.

**Evidence**  [90-frame reveal](evidence/second-20261229/ready/film/haul.mp4) · [Panel clock](evidence/second-20261229/ready/film/haul-clock.csv) · [Final row](evidence/second-20261229/ready/pad/11b-bottom-item.png) · [Drill down](evidence/second-20261229/ready/pad/11e-log-return.png) · [Maximum stack, reveal timing and repeat settlement checks](evidence/second-20261229/ready/logs/build.log)

## FL2-09 · Outcome and performance · Verified

[8:45](evidence/second-20261229/before-525.jpg) · [9:00](evidence/second-20261229/before-540.jpg) · [10:00](evidence/second-20261229/before-600.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

The player could not tell a defeat from a permanent death or what #1 measured. Keep the easy path to performance and back.

**Acceptance**  Label expedition number, death, recovery, floor, time, clears and guidance. Icon metrics identify distinct contributions, best hit, healing and assists. Keep Back/Close easy to reach. Compare when meaningful.

**Change**  `src/ui/returns.rs` identifies the expedition, outcome, floor, recovery and next action. Performance keeps hit count, damage, damage taken, blocking, healing and HP distinct. The team totals include assists once. Prior-run arrows compare the same route and ordered group. Two real simulated withdrawals give −48 damage, +8 assist damage, +1 strongest hit and −1 clear. Length and gear can differ. Close remains a large return action.

**Evidence**  [Defeat](evidence/second-20261229/ready/match/wood-receipt.png) · [Retreat](evidence/second-20261229/ready/pad/11-bank.png) · [Comparison with both directions](evidence/second-20261229/ready/compact/compared.png) · [Focused Close](evidence/second-20261229/ready/pad/11d-close.png) · [Return from log](evidence/second-20261229/ready/pad/11f-back-to-performance.png)

## FL2-10 · House decision · Verified

[10:29](evidence/second-20261229/before-629.jpg) · [10:30](evidence/second-20261229/before-630.jpg) · [10:31](evidence/second-20261229/before-631.jpg) · [10:37](evidence/second-20261229/before-637.jpg)

Deferral jumps to the meadow while offering the same action. The cinematic was an idea.

**Acceptance**  Communicate the destination and preserved wood/stone. Cancel to the originating screen or explicitly defer to the pond. Spend 3 wood and 2 stone once. Reward construction visually.

**Change**  The return names the pond and the materials the player will keep. Reviewing the plan opens a construction decision with Back. Deferring keeps the supplies and makes another outing available at the pond. Building spends three wood and two stone once. A brief camera move rewards the build. Keyboard and pointer journeys both reached the finished house.

**Evidence**  [Return choice](evidence/second-20261229/ready/nella/15-meadow-return.png) · [Pond and next action](evidence/second-20261229/ready/nella/18-foundation.png) · [Material costs](evidence/second-20261229/ready/venn/19-build.png) · [Camera beat](evidence/second-20261229/ready/match/ward-raised.png) · [Settled](evidence/second-20261229/ready/venn/20-house.png) · [Deferral and one-time costs](evidence/second-20261229/ready/logs/build.log)

## FL2-11 · Section and traversal map · Verified

[8:45](evidence/second-20261229/before-525.jpg) · [28:40](evidence/second-20261229/before-1720.jpg) · [30:15](evidence/second-20261229/before-1815.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

A cube was suggested as 250 × 250 without units. Preserve the actual 255-address world, exits and saves. At 28:40–29:20, “On the trail / Auto battle / Auto / You / Nella” describes neither the selected route nor what the player should do.

**Acceptance**  Use the existing lattice with a readable cutaway, floor, section ID, actual route, turns, fights and finds in selection, play and outcomes. Distinguish a preview from recorded travel. Replace that label cluster with the destination, actual front and back positions, next objective, what Auto does, and how to return. Show a 250 × 250 cell viewing window within the lattice, separately labeled. Keep underlying address data intact. Include the lantern in the section at expedition selection.

**Change**  `src/ui/survey.rs` renders a lantern, depth plane and enlarged local cross-section. The map at the lantern shows its floor. The 250 × 250 figure is a sliding X–Z view in cells. Production addresses still have 255 positions on each axis. The floor number, numbered path, row labels, recorded steering and distinct gathered and won items replace the old list. `ascent.rs` names the destination, objective, front and back, Auto behavior and retreat terms. Dashes show planned legs. Older receipts explicitly lack turn data.

**Evidence**  [At selection](evidence/second-20261229/ready/match/tower-first.png) · [Large preview](evidence/second-20261229/ready/match/tower-expanded.png) · [Guide in the field](evidence/second-20261229/ready/match/route-live.png) · [Return on floor 2](evidence/second-20261229/ready/match/receipt-map.png) · [Recorded turns on floor 1](evidence/second-20261229/ready/match/early-map.png) · [Controller map](evidence/second-20261229/ready/pad/11g-receipt-map.png) · [Previous floor](evidence/second-20261229/ready/pad/11h-clearings.png)

## FL2-12 · Forks, gathering and arrivals · Verified

[9:20](evidence/second-20261229/before-560.jpg) · [29:20](evidence/second-20261229/before-1760.jpg) · [29:40](evidence/second-20261229/before-1780.jpg) · [30:00](evidence/second-20261229/before-1800.jpg)

The existing turns offer a timed action but no direction. Let attention steer, while unattended play keeps moving. The 09:20 idea calls for gathering stops with no enemy. The recording shows the receipt while the player suggests this change.

**Acceptance**  Offer left, straight and right in time to act. Auto commits at expiry. The selected route, geometry and map agree. Real ore and herbs accrue automatically once, and enemies can enter from either side or surprise. Test a distinct stop without hostile, damage, XP or catch, automatic collection once across a save, and a later fight on the same floor.

**Change**  `src/simulation/track.rs`, `forest.rs`, `battle.rs`, `src/presentation/land/wood.rs` and `src/ui/battlefield.rs` connect the three fork choices to a shared trail. At physical edges an invalid turn is unavailable. Tests drove pointer left, keyboard straight and pad right, plus 60 timed Auto choices covering all directions. The separate two-second Forage phase grants ore, mint or both once on sections 1 and 3. Save round trips preserve the stop. It adds no win, attack, catch or XP. A fight follows. The long-run test covers side arrivals and ambushes.

**Evidence**  [Fork to wayside stop](evidence/second-20261229/ready/film/fork.mp4) · [All three choices](evidence/second-20261229/ready/compact/junction.png) · [Ore](evidence/second-20261229/ready/compact/seam.png) · [Mint](evidence/second-20261229/ready/compact/mint.png) · [Both](evidence/second-20261229/ready/compact/spring.png) · [Map record](evidence/second-20261229/ready/match/early-map.png) · [Steering, gathering and approach tests](evidence/second-20261229/ready/logs/build.log)

## FL2-13 · Continuous climb · Verified · simulation and renderer

[30:00](evidence/second-20261229/before-1800.jpg) · [30:15](evidence/second-20261229/before-1815.jpg) · [30:20](evidence/second-20261229/before-1820.jpg) · [30:40](evidence/second-20261229/before-1840.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

The recording already reaches floor 2. Preserve the three-clear boundary. “The last lantern” means the floor’s third clearing.

**Acceptance**  A persistent top meter tracks the next floor. Prove Auto beyond the third and sixth clears, later defeat and voluntary retreat. Neither a full bag nor the meter returning to zero stops a new wood climb. Measure forward motion through travel, non-combat gathering, battle and each reward stage, holding on deliberate pause. Only three wins advance a floor. Include the live Offer on a route with a loot choice and check it early, later and paused. Stress the height reversal and corners, check beyond floor 508 in simulation, and keep a rendered crossing from floor one. A stress pilot tests routing, not attainable power.

**Change**  New Lantern Wood starts keep the three-clears-per-floor rule. `src/simulation/forest.rs` reverses the vertical address sweep and skips the city, independently of floor count. `src/simulation/track.rs` advances the meter through every stage. In the film, the third win is at 2 s and floor 2 at 6 s. A trained group reached defeat after 14 wins on floor 5. A branch retreated on floor 3. An amplified pilot ran 1,061,125 ticks without input through floor 512, 1,533 clears, both height reversals, retreat and reload. The tests also cover 756 corner cases, timed Offer and Wax in Rain Arcade and a test-only choice in the wood. Pressure saturates at floor 502. Memory and 32-bit counters remain finite. Authored non-wood routes and preserved legacy routes retain their own endings.

**Evidence**  [Floor 1 to 2](evidence/second-20261229/ready/film/climb.mp4) · [Every rendered phase](evidence/second-20261229/ready/film/climb-clock.csv) · [Input run on floor 2](evidence/second-20261229/ready/venn/14d-higher.png) · [Offer into Wax](evidence/second-20261229/ready/film/offer.mp4) · [1280 meter pixels](evidence/second-20261229/ready/film/offer-nella.csv) · [2560 meter pixels](evidence/second-20261229/ready/film/offer-venn.csv) · [2,357 wood ticks, 600 Offer ticks and floor 512](evidence/second-20261229/ready/logs/build.log) · [Continuity](evidence/second-20261229/ready/film/last-lantern.mp4) · [GPU result](evidence/second-20261229/ready/logs/last-lantern-final-02.log) · [All clocks and decodes](evidence/second-20261229/ready/logs/films.csv) · [Boundary tests](tests/playtest02.rs) · [Practical limits](evidence/second-20261229/ready/diagnostics.md)

## FL2-14 · Lantern Ward navigation · Verified

[10:40](evidence/second-20261229/before-640.jpg) · [11:05](evidence/second-20261229/before-665.jpg) · [11:25](evidence/second-20261229/before-685.jpg) · [22:10](evidence/second-20261229/before-1330.jpg)

Distant names behave like billboards. A sign should occupy a place in town.

**Acceptance**  Nearby prompts replace distant text. Use distinct invitation and question markers. Build a fixed physical stair sign. Verify near, far and oblique views.

**Change**  `src/presentation/land.rs` builds a fixed sign from boards and lettering. A distant point uses a small symbol. `src/ui/town.rs` adds names on approach. Compare the near, far and oblique views. The sign’s lettering follows the wood at an angle.

**Evidence**  [Distant marker](evidence/second-20261229/ready/match/ward-far.png) · [Name on approach](evidence/second-20261229/ready/match/ward-near.png) · [Sign head on](evidence/second-20261229/ready/compact/ward-sign.png) · [Sign at an angle](evidence/second-20261229/ready/wide/ward-oblique.png) · [House and stair](evidence/second-20261229/ready/match/ward-end.png)

## FL2-15 · Readable combat profile · Verified

[11:45](evidence/second-20261229/before-705.jpg) · [12:17](evidence/second-20261229/before-737.jpg) · [14:45](evidence/second-20261229/before-885.jpg)

The healing line spans the weapon and attack names. Raw numbers have no comparison.

**Acceptance**  Inspect Weapon, Attack and Special independently by hover, focus or click. Tie Mend to Special and explain costs, HP, MP, attack and magic against the player. Replace generic traveller copy.

**Change**  `src/ui/loadout.rs` makes each of Weapon, Attack and Special its own focusable detail target. The selection border and description switch together. Mend names its MP cost, healing and target. The comparison line shows HP, MP, attack and magic relative to the equipped hero. Hearth and gate identify where people stand.

**Evidence**  [Sun staff](evidence/second-20261229/ready/nella/26e-weapon.png) · [Dawn ray](evidence/second-20261229/ready/nella/26f-attack.png) · [Mend](evidence/second-20261229/ready/nella/26g-special.png) · [Current comparison](evidence/second-20261229/ready/match/nella.png) · [Independent selections](evidence/second-20261229/ready/logs/walk.log)

## FL2-16 · A two-sided introduction · Verified

[11:43](evidence/second-20261229/before-703.jpg) · [15:45](evidence/second-20261229/before-945.jpg) · [17:41](evidence/second-20261229/before-1061.jpg) · [18:00](evidence/second-20261229/before-1080.jpg) · [19:45](evidence/second-20261229/before-1185.jpg)

An introduction, unrelated question and repeated options compete. The closing-cut vignette has no setup.

**Acceptance**  Player asks for Nella’s name, sees their own speaking portrait on the right and gets a coherent answer. A or Enter first reveals then advances. Subsequent topics, choices and responses line up. No immediate loop or reward hint before a choice.

**Change**  `content/residents.ron` and `desktop::Line` separate questions, the player's turn, answers, decisions and consequences. The player asks for a name on the right. Nella introduces herself and explains why she followed the light. The reflection leads to a question about the wood. A or Enter first reveals the line, then advances. A neutral response opens a new topic. The name exchange never rolls an outcome. Nella explains how she will help on the climb in place of the unexplained cut across her palm. The trust explanation sits by its meter.

**Evidence**  [Asking her name](evidence/second-20261229/ready/nella/26a-name.png) · [Her introduction](evidence/second-20261229/ready/nella/26b-introduction.png) · [The reflection](evidence/second-20261229/ready/nella/26c-question.png) · [Reply choices](evidence/second-20261229/ready/nella/26d-replies.png) · [Neutral reply](evidence/second-20261229/ready/nella/27-neutral.png) · [Text entering](evidence/second-20261229/ready/pad/12a-reveal.png) · [First A](evidence/second-20261229/ready/pad/12b-full.png) · [Next A](evidence/second-20261229/ready/pad/12c-ask-name.png) · [Listening and disclosure checks](evidence/second-20261229/ready/logs/build.log)

## FL2-17 · Trust and paying for firewood · Verified

[17:28](evidence/second-20261229/before-1048.jpg) · [17:34](evidence/second-20261229/before-1054.jpg) · [17:41](evidence/second-20261229/before-1061.jpg) · [18:20](evidence/second-20261229/before-1100.jpg)

A small toast hides what changed. Paying should show the source, the destination and the cost. The player asked for exaggerated transfer feedback whenever an interaction takes inventory, including tangible items.

**Acceptance**  Currency icons and balance stay visible in play. A payment visibly travels from player to recipient. Trust changes animate and persist once, including when skipped or reloaded. Test firewood and a non-currency gift. Show the spent item, quantity, recipient or destination and updated stock on all consuming actions. No transfer on rejection. Make Nella’s trust gain legible beside her.

**Change**  `src/desktop/payment.rs` animates accepted inventory changes from the balance to the recipient or destination. A transfer names the cost, remaining stock and target. The action result drives particles, trust and the portrait response. In the Venn-first run, firewood took three brass and gave Nella one trust. The Singing tin earned from the pond then went from one to zero and gave her two trust. The separate motion clip adds a tin to a prepared checkpoint to isolate timing. Checks cover rejected costs, materials, re-entry and reload.

**Evidence**  [Trust beside Nella](evidence/second-20261229/ready/nella/28-trust.png) · [Pond result](evidence/second-20261229/ready/venn/66-wish.png) · [Firewood](evidence/second-20261229/ready/venn/68-tip.png) · [Singing tin](evidence/second-20261229/ready/venn/68a-keepsake.png) · [Transactions in the full run](evidence/second-20261229/ready/logs/venn.log) · [Staged payment motion](evidence/second-20261229/ready/film/payment.mp4) · [Costs apply once](evidence/second-20261229/ready/logs/build.log)

## FL2-18 · Shared moments and friction · Verified

[18:59](evidence/second-20261229/before-1139.jpg) · [19:35](evidence/second-20261229/before-1175.jpg) · [19:45](evidence/second-20261229/before-1185.jpg) · [22:17](evidence/second-20261229/before-1337.jpg) · [22:20](evidence/second-20261229/before-1340.jpg)

A date held one still behind recruitment actions. Venn gave away the quest immediately. Keeping the date portrait is a reversible choice.

**Acceptance**  Stage a talking date with movement and clear progression. Preserve friendship and the portrait option. After Nella joins, Venn reacts first. Her request comes after listening. Do not leak the answer in city hints beforehand.

**Change**  The player and companion trade lines in a moving balcony scene with a final memory. The player can hide the portrait or spend time as friends. In the Nella-first run, Venn objects to being left at the stair. Listening precedes her request. The city avoids giving it away. The return still records a genuine independent discovery for someone who has not yet heard the request. The invitation requires a separate conversation.

**Evidence**  [Date sequence](evidence/second-20261229/ready/film/date.mp4) · [Portrait hidden](evidence/second-20261229/ready/match/date-wide.png) · [Venn objects](evidence/second-20261229/ready/nella/32-left-out.png) · [Listening](evidence/second-20261229/ready/nella/32a-listen.png) · [Request](evidence/second-20261229/ready/nella/32-promise.png) · [Return](evidence/second-20261229/ready/nella/36-promise-kept.png) · [Reverse choice](evidence/second-20261229/ready/venn/32-left-out.png) · [Discovery and disclosure regression](evidence/second-20261229/ready/logs/build.log)

## FL2-19 · Back and focus history · Verified

[9:00](evidence/second-20261229/before-540.jpg) · [21:45](evidence/second-20261229/before-1305.jpg) · [23:20](evidence/second-20261229/before-1400.jpg) · [24:15](evidence/second-20261229/before-1455.jpg)

Back jumps to an assumed action. Keep helpful positioning but return to the person or tile just visited.

**Acceptance**  Document A forward, B back and trigger tabs in AGENTS.md. Stack caller, row, page, filters and focus. Restore across nested menus, stop at boundaries and reject stale actions. Keyboard, pointer and controller agree.

**Change**  The First Light section in the repository’s `AGENTS.md` records A forward, B back and LT/RT for peer sections. The desktop history stack keeps the initiating control, selection and page. The journal returns to the performance panel, then to its caller. A modal captures focus and rejects a release that began on another page. New screen positioning is reserved for intentional entries.

**Evidence**  [Control contract](../../AGENTS.md) · [Origin](evidence/second-20261229/ready/pad/11c-performance-hover.png) · [Close control](evidence/second-20261229/ready/pad/11d-close.png) · [Log](evidence/second-20261229/ready/pad/11e-log-return.png) · [Return to details](evidence/second-20261229/ready/pad/11f-back-to-performance.png) · [Trigger tab](evidence/second-20261229/ready/pad/19a-gear-tab.png) · [Restored contact](evidence/second-20261229/ready/pad/19h-list-return.png) · [Synthetic events](evidence/second-20261229/ready/logs/pad.log) · [Keyboard and modal tests](evidence/second-20261229/ready/logs/build.log)

## FL2-20 · Party and formation motion · Verified

[20:03](evidence/second-20261229/before-1203.jpg) · [20:58](evidence/second-20261229/before-1258.jpg) · [20:59](evidence/second-20261229/before-1259.jpg) · [21:00](evidence/second-20261229/before-1260.jpg) · [24:40](evidence/second-20261229/before-1480.jpg)

The grid was liked. The original animation restarts all portraits. Party and Formation look like different systems. “2 Travelling” may be too wordy. A shorter label is a tentative wording change.

**Acceptance**  One Party destination. Keep the 3 × 2 grid, show the selected member larger with stats, clarify order, put a visible Expedition icon beside the Formation expedition action and check a compact headcount. Interpolate only moved cards from their own slots, including both halves of a swap. Select the player by default and update both portrait and statistics on selection. Check a move into an empty slot and a swap of occupied slots.

**Change**  Party is the management screen. Its header uses a short count such as “3 of 6”. An Expedition icon and action stay above the 3 × 2 formation. The initial portrait and statistics are the hero’s even in slot 3. Selecting a card changes that profile in place. `FormationShift` interpolates just the moved cards over 0.46 s. The clip moves the hero from 3 into empty 4, then exchanges 4 and 2 with Nella. Venn remains in 1.

**Evidence**  [Player selected](evidence/second-20261229/ready/match/party.png) · [Nella selected](evidence/second-20261229/ready/match/party-nella.png) · [Venn selected](evidence/second-20261229/ready/wide/party-venn.png) · [Empty slot and occupied swap](evidence/second-20261229/ready/film/formation.mp4) · [Controller placement](evidence/second-20261229/ready/pad/16-moving.png) · [After swap](evidence/second-20261229/ready/pad/17-swapped.png) · [Three-card interpolation checks](evidence/second-20261229/ready/logs/build.log)

## FL2-21 · Bag and equipment · Verified

[24:59](evidence/second-20261229/before-1499.jpg) · [25:10](evidence/second-20261229/before-1510.jpg) · [25:29](evidence/second-20261229/before-1529.jpg) · [25:30](evidence/second-20261229/before-1530.jpg) · [25:41](evidence/second-20261229/before-1541.jpg) · [25:50](evidence/second-20261229/before-1550.jpg)

The hand moving toward gear helped but jumped. Locked recipes read like things the hero already owns. At 03:54:37–49 UTC (25:29–25:41) the request was to look at Diablo and its bag system and “match it verbatim”. No entry or edition was specified.

**Acceptance**  Use a distinct inspection step, smooth hand placement, body slots, real item grid, category tabs, comparison and equipped state. Preserve drag and direct selection. Recipes belong to the relevant building. Compare the actual wearer, slot, inventory and equip interactions to the console and detail screens. Record differences in available slots and actions explicitly.

**Change**  `src/ui/wardrobe.rs` places attributes and two functioning body slots above a tabbed 11 × 3 inventory with a wallet and sort control. A separate inspector shows the effect before changing equipment. The hand glides onto owned gear. A drag to Coat changed the hero's defense from 0 to 3 and spare wraps from two to one. Switching tabs and wearers kept the item on the right person. The keyboard check keeps an inactive pointer over the previous wearer’s coat. The comparison documents where the reference has more slots and operations.

**Evidence**  [Bag layout](evidence/second-20261229/ready/match/gear-spare.png) · [Beginning the glide](evidence/second-20261229/ready/pad/17a-hand-start.png) · [In motion](evidence/second-20261229/ready/pad/17a-hand-end.png) · [Landing](evidence/second-20261229/ready/pad/17b-gear-landing.png) · [Drop preview](evidence/second-20261229/ready/pad/18-wearing.png) · [Worn and stock updated](evidence/second-20261229/ready/pad/19-coat.png) · [Different wearer](evidence/second-20261229/ready/pad/19b-venn.png) · [Comparison](evidence/second-20261229/ready/nella/45-compare.png) · [Equipped](evidence/second-20261229/ready/nella/46-equipped.png) · [Drag, confirmation and stale-pointer regression](evidence/second-20261229/ready/logs/build.log) · [Reference comparison](evidence/second-20261229/ready/comparison.md)

## FL2-22 · People and city status · Verified

[21:45](evidence/second-20261229/before-1305.jpg) · [24:00](evidence/second-20261229/before-1440.jpg) · [24:15](evidence/second-20261229/before-1455.jpg) · [27:25](evidence/second-20261229/before-1645.jpg)

Venn said Outside beneath a shared first-companion heading. The requested indicator should describe eligibility. The conversation still governs recruitment.

**Acceptance**  Separate availability, location, recruitment, active and reserve. Names open a contact profile with identity, stats, relationship and walk action. The city shows the next step without presenting Venn as a party member. Explain “The last lantern” in the City Menu itself as the third clearing on floor one of Lantern Wood.

**Change**  `src/ui/people.rs` and `src/ui/town.rs` distinguish location, invitation status, active party and reserve. People is a contact list with a portrait, stats, trust and Walk. Recruitment stays in conversation. The city names The last lantern as fight three on floor one of Lantern Wood. Venn can be outside and still awaiting a conversation while Nella is in the party.

**Evidence**  [City Menu with Nella](evidence/second-20261229/ready/match/city-nella.png) · [Before choosing](evidence/second-20261229/ready/match/people-first.png) · [Venn's status](evidence/second-20261229/ready/match/people-venn.png) · [First profile](evidence/second-20261229/ready/pad/19f-nella.png) · [Second profile](evidence/second-20261229/ready/pad/19g-venn.png) · [Return to list](evidence/second-20261229/ready/pad/19h-list-return.png) · [Walking, status and selection checks](evidence/second-20261229/ready/logs/build.log)

## FL2-23 · Field case and workshop · Verified

[27:50](evidence/second-20261229/before-1670.jpg) · [28:10](evidence/second-20261229/before-1690.jpg) · [28:40](evidence/second-20261229/before-1720.jpg)

The Field case leaves a large void. Street tracing was ready while five rows were locked.

**Acceptance**  Use space for catch, bearer and ability context. Keep ready actions visible ahead of locked entries. Redact unexplored content. Show prerequisites for introduced recipes at the appropriate building. Redact the unavailable Field case entry and unfinished case actions. Keep an owned catch inspectable, and leave Street tracing selectable whenever ready.

**Change**  `src/ui/town.rs` keeps the early Field case unidentified and the one ready Street tracing usable. Locked, undiscovered rows are inert. The glassworks recipe shows costs once introduced. In `src/ui/loadout.rs` an owned catch remains inspectable with a talent, origin and a catching hint for short lists. A working case names the bearer, current fit and replacement consequence.

**Evidence**  [Unknown entry](evidence/second-20261229/ready/compact/city-first.png) · [One ready and five unknown](evidence/second-20261229/ready/pad/19e-street.png) · [First live find](evidence/second-20261229/ready/pad/19d-single-catch.png) · [Introduced rim](evidence/second-20261229/ready/compact/case-found.png) · [Bearer and replacement](evidence/second-20261229/ready/compact/case-open.png) · [Availability tests](evidence/second-20261229/ready/logs/build.log)

## FL2-24 · Reference fidelity and acceptance · Verified · hardware feel untested

[Earlier opening](evidence/second-20261229/earlier-3.jpg) · [8:00](evidence/second-20261229/before-480.jpg) · [30:58](evidence/second-20261229/before-1858.jpg)

The four series were named. Exact entries, builds and screen variants were left open. References guide hierarchy and interaction. The game keeps its own art.

**Acceptance**  Save sourced, legible original-size references. Validate the shipped executable, old copies, title, both input routes, measured motion and rendered screens. Record genuine limitations.

**Change**  The saved set uses representative Diablo IV, Final Fantasy XVI, World of Warcraft and Expedition 33 screens. The comparison names the differences from the requested examples and which images only support composition. The package was extracted and rechecked in an isolated folder. Both fresh routes, the synthetic controller path, three imported visits, regular tests, the explicit continuity run, full film decode and all three native render sizes passed. The original saves and the earlier portable folders are untouched.

**Evidence**  [Reference set](evidence/second-20261229/references/README.md) · [Detailed comparison](evidence/second-20261229/ready/comparison.md) · [Review](evidence/second-20261229/ready/index.html) · [Corrections and checks](evidence/second-20261229/ready/diagnostics.md) · [80 tests](evidence/second-20261229/ready/logs/build.log) · [GPU pass](evidence/second-20261229/ready/logs/last-lantern-final-02.log) · [Regular checks](evidence/second-20261229/ready/logs/static.log) · [Build identities](evidence/second-20261229/ready/logs/identity.csv) · [Package](evidence/second-20261229/ready/logs/package.txt) · [Research notebook](evidence/second-20261229/ready/logs/research.log)
