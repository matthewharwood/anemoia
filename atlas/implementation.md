# Anemoia • Building a playable route

**Proposed design and acceptance plan.** Only the opening three cards exist in [the game world](../assets/world.ron). The eight books describe different ways to play the same journey. Their 320 subjects are design references. One encounter can use an animal, a tool, a ritual and a doorway from four different books.

Start with the feeling of knowing where to put a key in a house you have never entered. Let that hunch help the player act. Give an impossible memory a physical clue, a character who understands part of it and a change the player can notice on returning. Keep a familiar sound or object in view when the room breaks a rule of the world.

The adventure puzzle asks what fits. The roleplaying encounter asks who could help and what it might cost. The return visit lets somebody remember how you treated them. For example, at the rain arcade a guard can brace a shield against the downpour, a maker can repair the gutter and a lone traveller can wait for a lull. Show where the spill will land before committing. Let the player step back, change tools or try the next beat.

## Build in this order

1. **Protect the first walk.** Keep [the fixture](../tests/first-route.ron) intact. Start a separate world copy in Studio. Retain card UUIDs, entry keys and exit keys. City Y0 is separate from the tower. The [stage ranges](arc.json) suggest where to place a few authored cards. Adjacent addresses grant no passage. Leave −1 empty.
2. **Make one puzzle work in greybox.** In a RON copy, use the [existing card types](../src/world.rs) for GLB shells, fixed blockers, named arrivals, hotspots and paired exits. Start with distinct poses for an empty cup and a ringing one. In [story.rs](../src/story.rs), test prerequisites together and apply each reward once. Use `Remember` for a clue read in one room, `Set` for milestones checked elsewhere, `Give` for durable objects. Preserve the sole equipment slot for `Viewing glass`. The ticket can become a boat and the lamp can stay on a sill by changing which actions and props a flag enables. Inventory currently records ownership permanently.
3. **Add conversation and tactics to that same puzzle.** Give each encounter stable action and speaker keys independent of display text. Offer a tool, a companion’s intervention or a careful unaided solution. Converge on one puzzle outcome. Keep each favour separate from the gate. Set one response flag and a pending reminder. When travelling to the reply card, resolve the reminder in the speculative copy inside `Progress::travel`. Reloading in place must never count as a return. In [runtime.rs](../src/runtime.rs), let the existing focus scan open a choice. Pause movement and clear the previous walk segment during the choice. Cancel without firing an action. Recheck reach and prerequisites on confirmation. Keep the map in [atlas.rs](../src/map/atlas.rs) limited to discovered routes and reveal endpoints only after traversal.
4. **Give the scene motion.** Script the tell, intervention, consequence and safe reset on the active card. Use [card layers](../src/cards.rs) for visible poses, light and spatial loops. Add a sequencer for hinges, guided boats and creature rigs. Spinning or hiding a prop currently leaves the fixed collision rectangles unchanged. Keep the walkable deck still on the train, move the salt flats and gate the exit. Use named landings for ferry travel. Add dynamic collision only after testing safe dismounts and obstructed respawns.
5. **Scale after a full round trip.** Add any new rule to evaluation, [validation](../src/world.rs), [Studio controls](../src/editor/inspector.rs), isolated F5 previews and save tests together. Then author one complete path through the remaining stages before introducing optional detours. Use each entry’s model brief for scale, material and pivots. Export the movable part separately from its housing. Test at player eye height with the intended fog before polishing it.

## One more thing to find

Every `reveal` is an optional proposal, including those in the playable opening. Start under the lensmaker’s desk. From above, show a bead of ink hanging against gravity. From below, let it resolve into a black island with a lit apprentice’s hut. Move sideways and the hut should shift against the shore. Let the player wonder who kept the lamp burning for them.

Author a stable observation key, a reachable spot, the relevant angle or gesture and a small second scene under the active root. Extend [the player view](../src/player.rs) for lowered or tilted inspection with clearance checks. Give a seated player the same view through a held inspect action. Test line of sight against the tabletop, since the current distance and facing checks alone can see through it. Prefer a shallow set behind a masked opening to rendering a second whole world.

Approach, align, reveal, then step away. Mark the find once with `Remember` and allow repeat viewing. Restore the prior view on cancel. A missed discovery must cost no item or passage. Test the secret before and after picking up the glass, with the desk still reachable on the last visit. No extra sound or geometry should persist in the clean replay.

## Eight scene tests

Follow [the campaign arc](arc.json) in order. Each test starts after the preceding milestone. Replay both social choices from separate saves, then try walking away. Make tomorrow the next successful arrival in the relevant room after leaving it. At the ending, the reply card is the workshop. Declining help always leaves the physical puzzle available.

**01 · First light.** Walk out without the glass. The high ring must stay hidden. Use the city ring to recover the glass. Ascend, descend and return. Read the sun on visit two to set `sun_seen`, even if you skipped the moon. For the proposed extension, find your height on the workshop door. Show Venn the tracing or walk back with her. On the next visit check her response and the wet coat on a second hook. Verify the rain stair opens in either case.

**02 · The rain arcade.** The roof knocks like a visitor. Shelter the tinker’s fire with a shield or pry open the gutter. On return he shares his rescued tea or shows his dry stock. Fit the lid on the tin cup. Catch the clear note on the third ripple to set `rain_caught`. A splash clears only the attempt. Cress can restore the flow.

**03 · A drowned school.** Play the cup at the inverted bell. Miss the ferry and call it again. Find the warm desk by its chipped foot and rub chalk into the slate until your name appears to set `name_read`. Give back the chalk or trace the route on the wall. Expect an extra chair or a boat waiting at your bank. Keep the slate readable after either choice.

**04 · The bell orchard.** Give the reader a hand muffling the bronze or follow the moths to a tune. On return he recognises your steps or the melody. Strike a wrong bell and watch a pear fall. Match the slate and ring the bell with a rope, sabre or padded hammer to set `road_awake`. Wait for the mileworm to settle before opening the stair. Keep the missing stone marked.

**05 · The night train.** Two passengers appear in the glass. Put the bag on the seat, fail inspection, then hang it up. Punch both fares or tell the guard who is missing. The return gift is a folded timetable or a written apology. A clear seat authorises one ticket at the press. Collecting it sets `ticket_home`. Repeating inspection issues no second fare home.

**06 · The paper sea.** Fold the ticket where the table smells of library paste. Undo one bad crease, then launch. Have the binder reinforce the keel or save the letter for her to read back. Distract the match crab and lower the lamp. If the line slips, the cradle returns to the bell. Set `lamp_saved` only with the flame aboard. Keep the moored boat available after reload.

**07 · Houses of snow.** In the rising snow, offer the glazier warmth or a view. Return to find a handprint or a route in the frost. Seat both lamp feet before setting `window_lit`. A jammed foot comes free with thaw. A hand draws the curtain. On reload, the lamp remains in the sill and the height marks still open the ladder without requiring a second lamp.

**08 · The last window.** Recall the workshop mark in a house you have never lived in. Ask Venn to wait or invite her through. Align both mirror lights, then return the borrowed light to set `light_returned`. A missed alignment leaves the handles reachable. Take the clear glass back through the garden passage. Expect one damp coat if Venn waited and two if she came through. Check the altered bench and both Grove rings after relaunch.

## Saves and recovery

- **Current behaviour.** A hotspot applies effects immediately. Travel works on a copy of progress, including exit effects and the next visit. [Runtime](../src/runtime.rs) activates the new root after loading and spawn checks, then calls [the atomic writer](../src/author.rs). A bad destination cancels the pending root. A write error can leave live progress ahead of disk.
- **Proposed checks.** Stop before and after each reward and reload a disposable save. Expect the last named arrival, unchanged visit count, correct layer, no duplicate item and a usable route onward. Keep unfinished gestures local and restart them from a safe pose. A failed write must retain the previous checkpoint, show an unsaved indicator and offer retry. Test denied writes separately. For a missing GLB or blocked arrival, verify that the old root and camera survive, the pending root is gone, the saved bytes match and no crossing, reward or return dialogue was committed. Preserve version 1 saves and migrate a copy if persistent fields change.
- **Solvability.** For each stage explore the reachable combinations of room, arrival, relevant facts, equipment, choices and visits capped at the highest tested threshold. Trace backwards from success. Every reachable state must still lead to success, including through a retry. A loop of retries alone fails. Exercise both player movement and logic, since a route through doors alone cannot prove that a hand can reach a lever. Check the full journey with all optional help declined.

## Visual and performance checks

These are proposed targets for release builds on the project’s M4 Max. Preserve baseline captures before replacing output files. Use the [existing verification recipes](../docs/verification.md) and extend [the disposable checks](../tools/check-cards.sh) with a separate route fixture for the new content.

| Check | Evidence and pass condition |
| --- | --- |
| Grove continuity | Compare all 19 clean portrait frames with a pre-change build using [check-grove.py](../tools/check-grove.py). For every frame, block median ΔE00 ≤ 1 and p95 ≤ 3. This measures regression against the game. Compare the [film](provenance.md) separately. |
| Legibility | Capture arrival, action, failure and return from the playable camera on a MacBook display. Retain foreground parallax, soft coloured distance and a sharp point of attention. Test the clue without audio, then without colour cues. Replace rapid or timed responses with a hold or pause option. |
| Frame pacing | Alternate baseline and candidate over four matched runs each. Use 72 warmup frames and 360 measured frames per scripted path. Also record a live input walk with prompts, effects and prefetch at 3456 × 2160. Target p95 ≤ 33.3 ms during control and ≤ 5% p95 regression on shared paths. Report p50, p95, p99 and worst frame by room. Separate fades and offscreen panel runs. |
| Loading and residency | Repeat five out-and-back circuits. Target p95 main-thread activation ≤ 16.7 ms. Report request-to-control separately. At frame 50 after control returns require one active root, one gameplay camera, a maximum of one silent pending root and no retained emitters from the previous room. Compare repeated identical states for growth in mesh, image and audio counts. Measure GPU memory independently. |
