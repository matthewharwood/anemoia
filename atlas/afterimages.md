# Afterimages • A second way home

**Design study.** The eight [book endings](echoes.json) each ask what happens when a discovery in one room changes a physical rule in another. The two combinations below are optional proposals beyond the books. No game or checkpoint changes are included.

## Play the connections

A three-digit address means volume, chapter, entry. For example, 654 is the paper star in volume VI, chapter five, entry four. The numbers below refer to [field guide subjects](features.csv). The waiting windows are rehearsal timings. Let people hold a pose or pause to inspect it. Hide the countdown. A movement, an occlusion or a sound should tell the player when the room is ready.

| Afterimage | Notice first | Hold here | Seconds | Find what remains |
| --- | --- | --- | --- | --- |
| I · The smallest landing | 112 and 614, either order | 365 · shade the lamp | 1–2.5 | 112 · a flame inside the shell |
| II · Music through the ceiling | 253 and 654 | 654 · catch the punch shadow | 2–2.25 | 275 · a hallway follows your lead |
| III · The dry side of water | 625 | 364 · reverse the tide wheel | 1.25–4 | 861 · a breathing tide mark |
| IV · A place at the table | 424 | 452 · align the aisles | 1.5–3 | 465 · fish under the chair |
| V · The weight of a guest | 513 and 545 | 673 · crouch during a breath | 3–5 | 673 · the other chair slides out |
| VI · A door for each hour | 614 and three distinct hours at 654 | 682 · align towel and branch | 0.75–3.5 | 614 · rain before the first drop |
| VII · Absence in the front row | 724 | 733 · hide the door with the gap | 1–3 | 454 · your coat in the paper |
| VIII · Weather under glass | 822 and 854 | 882 · turn the road upright | 0.5–2.25 | 882 · an upstream postcard |

**IX · The train that came to fetch you.** After dawn, with I, II, VI and VII kept, fit the coat’s shadow over the station clock in 654. Hold for two seconds as the whistle runs backwards. The platform moves a carriage length while the train stays still. Lift the frond at 112. A child wearing your school coat stands at the barrier inside the shell. They hand you the dry sock. Your adult handwriting is on its label.

**X · A plate kept warm.** After dawn, with III, IV, V and VIII kept, slip the postcard under the short leg of the wet chair at 673. Step off the loose board for three seconds. Each spoonful taken from the bowl raises the tide. Tilt the island at 861. A kitchen comes up through the wallpaper. Someone has cut your toast into soldiers and kept the crusts on their own plate.

## Rehearse the design

Run `python3 atlas/check_afterimages.py` from the repository root. Only the standard library is required. [The rules](afterimages.json) use quarter-second ticks and one measurable property per exception. Story milestones make locations available for rehearsal. Reaching a location stands for completing its local observation. The model assumes completed rooms and props can be revisited. Travel, real-time controls, rendering and physics simulation remain future work.

A valid pose changes the property when confirmed inside the window. Missing it or stepping away resets only the pose. A follow-up action records a keepsake once. Shared observations at 614 and 654 remain available to other paths. The journal round-trips through JSON in memory, retaining story progress, observations, distinct hours, changed rules and keepsakes. A reload drops the current view and any unfinished gesture.

The verifier checks the eight source triples, isolated solutions, both spiral orders, missing prerequisites, early and late attempts, departures, reloads, repeat visits, both combination orders and the same eight story outcomes with no secrets found.
