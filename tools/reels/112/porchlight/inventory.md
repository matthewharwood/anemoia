# A pocket on loan

Nella hands you the jar before you have decided where to put it. The pink knot under the rim and the knot on the pocket icon identify the same object. The glass is on loan. All you keep at the end is the sight of a familiar window.

With the [production media](../../README.md) restored, [play the film](try.html), inspect the handoff in `review.html#f=155&cut=clean` or open the local cue sequence in `references/README.md`.

## What the film lets you try

The uninterrupted cut takes 30 seconds. The interactive version pauses for as much time as you need, in the gaps between lines. It follows the filmed path. Touch, mouse and keyboard all work. The controls below use frames at 24 fps, counted from zero.

| Action | Input opens | Film holds | What happens |
| --- | ---: | ---: | --- |
| Accept | 111 | 131 | Tap the jar on Nella’s palm or the small jar beside the prompt. |
| Equip | 166 | 189 | Select the middle pocket. Try the viewing glass or the empty pocket first to check the feedback. |
| Sweep | 359 | 390 | Drag upward from the hand-held jar or its icon. A short or sideways drag leaves the jar open. Try again immediately, or use **Assist the sweep**. |
| Return | 567 | 600 | Tap the occupied jar with Nella in reach. The glass changes hands and the guide escapes onto the lip. |

Press Enter at a hold to perform the action. Space pauses or resumes the film. The CC button adds names and dialogue. Replay clears this local session. The prototype recognizes a sweep that rises at least 222 pixels in a 1920-pixel canvas with lateral travel up to 86% of that rise. The threshold scales with the displayed frame. A successful motion plays the photographed arc.

## Proposed rules for a free-moving player

### What the player owns

Keep one quest record with a stable guide ID, the owner of the jar, its contents, a pocket pin, the current tool and the previously selected tool. Poses, screen prompts and sound cues are derived from the record. A player may fill their ordinary bag, leave the clearing or swap tools at any point. Giving the jar back is the only way to relinquish it while the favour is active.

| State | Truth in the world | How to leave it |
| --- | --- | --- |
| Offered | The jar belongs to Nella. The guide is near her collar. No space has been reserved. | Accept at arm’s reach when her presenting hand goes still. Walking away leaves the offer open. |
| Borrowed | The empty jar has its own temporary binding in the middle. The player has received its weight. | Select the rose bow to equip the jar. A second acceptance has no effect. |
| Equipped | The active item is the open jar. The guide perches on the dew fern. | Choose another tool to stow it, or catch the guide. A missed swing keeps the jar equipped. |
| Occupied | One living guide is attached inside the jar. A wing silhouette replaces the empty interior of the icon. | Show the jar to Nella and confirm the handoff. A stowed, occupied jar stays sealed. |
| Returned | Nella holds the glass. The guide perches on the lip. The temporary binding has gone. | Restore the player’s previous tool when available. A single lit window in the journal recalls the room. |

The three visible pockets are shortcuts. Keep the lens on the left. If the middle shortcut is occupied, present the loan above that binding and keep its original assignment available in the bag. Reveal it again when the loan ends. The right pocket keeps its original contents. Never consume a bag slot, move an owned item, or push one onto the ground. The guide inside the jar has no separate inventory entry. Disable sale, crafting, splitting and dropping for the loan.

### Read the wings

1. **Find the tip.** The same copper eyespot that led to the snail turns sideways on the leaf. A heavy drop hangs underneath. The wings close, the forest falls quiet and a dotted upward trail appears. Each cue can stand alone.
2. **Choose the motion.** Open a 2.6-second opportunity on the folded pose. It includes the first flutter. While the pointer starts on the jar or its icon, capture that pointer and suspend camera drag. Keep normal camera control elsewhere. On release, cancellation, focus loss or a menu opening, clear the gesture and return camera control.
3. **Check the mouth.** Sample the guide’s body relative to the moving rim throughout the upward arc. When it travels from above the plane of the opening to below, interpolate the crossing and check its radial distance against the inside radius. Reject side impacts, a backward pass, a sealed jar, other butterflies and a crossing beyond reach. Test each interval crossed by a fast sweep. Resolve the first valid crossing once per gesture.
4. **Seal and carry.** At the crossing, transfer the existing guide to the jar and save the occupied state together. Leave the bow behind the wrist by a fraction of a beat. Give the water film a single ripple. Filter the wingbeats through glass. The shape inside the icon confirms the catch even with no sound or colour.
5. **Allow a miss.** The insect circles back to the nearest visible frond. Release the pointer before arming another sweep. An early swing, an expired window or a missed rim costs nothing. For an assisted catch, hold the ready pose until the player taps or presses the action key, then perform the same reachable arc. Reduced motion can suppress camera overshoot and the bright pulse.

### Find the way back

On the way out, only the eyespot glints. On the way back, the porch lamp answers at the same height. When Nella’s palm is reachable and unobstructed, replace the route hint with **Give her the jar**. The player can keep walking. A brush past the snail cannot turn in the quest.

The player’s thumb stays under the glass until both of Nella’s hands support it. Commit the new owner, removal of the loan, restored shortcut, new guide anchor and journal entry in one saved change. The curtain and the two chairs appear under the same lamp the player just walked toward. Let the room linger until the player looks away.

### Recovery checks for Bevy

| Interrupt here | Expected result after recovery |
| --- | --- |
| The player opens a menu during an upward swipe. | The camera is free again. The guide returns to the fern if the rim had yet to cross. |
| The player saves before or after the guide enters. | Restore one guide at the fern or one in the jar according to the committed state. Discard the previous gesture. |
| The player leaves with all shortcuts full. | The lens and ordinary assignments survive. The reserved jar is still present when the player returns. |
| The player switches tools after capture. | The occupied icon remains. Equipping it again shows the same guide and no fresh swipe cue. |
| The game closes during the return animation. | Before transfer, offer the occupied jar again. After transfer, resume with the window already recorded. |
| The player taps twice or comes back after completion. | Nella can show the room again. The journal still holds one entry and the original pocket layout remains intact. |

These are proposed runtime behaviours. The local interactive film exercises the four choices, retry, captions, assisted input and replay. It has no 3D collision solver, save file or free camera.
