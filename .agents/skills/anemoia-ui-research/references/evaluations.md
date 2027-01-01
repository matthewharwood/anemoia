# Designing evaluations that keep getting harder

For each role, ask what an exceptional player experience would make possible on every eligible screen and transition. Invent a test that could prove the current design falls short. Respect frozen decisions, including shared controls that would change those decisions.

## Set the terms before looking at the candidate

1. **Name the player's task and the risk.** Write a prediction, the strongest competing explanation and the observation that would overturn your prediction. Choose the test that can tell them apart.
2. **Record a baseline.** Save the build, path into the state, input, display, timing, data, evidence and reproduction steps. Include boundaries, interruptions, the least successful case and a fresh case held back from tuning. Agree on tolerances for noisy measurements in advance.
3. **Protect the floor.** Keep every applicable project contract, previously verified gain and unaffected behavior. Carry known defects as open findings. Speed cannot compensate for wrong actions, lost context, poorer legibility or weaker art direction. Judge each input, state and display separately.
4. **Set an extraordinary target.** Aim for the best conceivable result under the real constraints, even when you cannot yet see the solution. For example, predict the exact consequence on first encounter, lose zero inputs at every transition boundary, or recognize a destination from a single silent frame. Define what counts as a failure and who or what can observe it. Treat a miss as work to do.
5. **Test the test.** Try a known bad example and a plausible alternative. If removing a required action, hiding a difficult case or making every element louder earns a better result, repair the evaluation and rerun the baseline. Preserve the old result and explain the revision.

## Use three complementary approaches

| Approach | Design a probe | Evidence to keep |
| --- | --- | --- |
| Creativity | Try subtraction, a different organizing principle and an idea borrowed from a distant discipline. For a report, compare a receipt, a travel journal and a before/after inventory. What can each express that the others lose? | Matched alternatives, the task each serves, the weakest example and why the chosen direction belongs in this world. |
| Craftsmanship | Inspect the exact instant the cue changes hands. Step through the last frame of the old view, first frame of the new view and first actionable frame. Reverse direction, resize and change input at each boundary. | Frame sequence plus input and state traces. Check alignment, timing, occlusion, focus, readable labels and consequences together. |
| Science | Change one proposed cause at a time under matched conditions. Vary order, include a control and repeat noisy trials. Challenge the winner with unfamiliar content or a different path into the same state. | Raw observations, denominators, ranges, order, failures, confounds and limits on what the test establishes. |

For qualities such as restraint or belonging, use ordered descriptions anchored to real examples. For instance, **competes** means ornament steals emphasis from the decision, **coexists** means the choice reads clearly but the ornament is interchangeable, and **reinforces** means a distinctive detail helps explain the choice. Compare unlabeled variants in varied order, cite the exact detail that changed the verdict and retain dissent. Do not average away a weak case.

Separate evidence types. Code can establish a dispatch rule. A rendered frame can show the visible cue. A timed interactive trace can show what actually fired. A reviewer can offer a reasoned judgment. Only observed players support claims about player understanding, preference or feel. Describe sample and uncertainty. Missing participants or hardware leave that claim unverified. Simulated roles are never independent participants.

## Invent unfamiliar challenges

Adapt these First Light examples to the active role. Check the current [playable routes](../../../../prototypes/first-light/README.md) before using them.

- **The interrupted wish.** Cut away just after a pond offering lands. Ask a player what left the bag, what has been credited and what remains at the shore. Separately verify a single pickup after reopening an isolated test journey. A rehearsal alone cannot test persistence.
- **The misleading twin.** Present two report tiles where the quantity resembles a button cue. Vary counts while keeping the action fixed, then change input while keeping counts fixed. Check what visually moves and ask a player which mark they would press.
- **The missing narrator.** Remove sound from a fork recording, then show a different fork with motion stopped. Can a player tell which path rewards them, what Auto will do and how to buy reading time? Test actual pause and resume separately in play.
- **The return trip.** Take two callers into the same character detail, switch input midway, then unwind one view at a time. Compare focus, page, filter and historical values against each original caller. Try releasing a carried press on the first frame back.

## Raise the bar without moving the goalposts

- Version each evaluation. When a failure escapes detection, add the smallest reproducer and a nearby counterexample. When an apparent win surprises you, invent a test that could expose a shortcut. Rerun prior cases alongside the new ones.
- **Start tenfold beyond whichever is stronger, the expectation or the measured baseline.** From 10 safe transitions aim for 100. Reproduce 100 and aim for 1,000. If the measured baseline already beats 10 with 20, aim straight for 200. If a solution overshoots 100 with 300, aim for 3,000. If 1,000 proves unreachable and 500 is the best actually verified, hold 500. Keep chasing any feasible gap. Never round a partial win up to an untested result. Repeating the same trace does not increase distinct coverage.
- For lower-is-better measures, divide by ten at each step, for example 100 ms → 10 ms → 1 ms of added latency. Name both timing endpoints, the hardware and the measurement resolution. Preserve deliberate anticipation and necessary reading time. A shorter animation alone proves no latency gain.
- For bounded qualities, keep the ceiling intact and scale a meaningful challenge instead. At 100% correct focus returns, grow independent caller and interruption combinations tenfold. For **reinforces**, demand that judgment across ten times as many distinct relevant scenes, preserving the original anchors. Never multiply an ordinal score, invent duplicate cases or inflate the interface to meet a count. Once the finite space is covered, record its boundary and seek a different failure mode.
- For a miss, list the plausible causes and materially different remedies. Try each viable route, including removing a constraint you invented. Combine promising partial wins. Record what failed, why and what was learned. In a Mira-led review, each applied UI change immediately restarts the full role sequence. In an independent review, recheck this assignment and its affected dependencies. Keep experiments isolated until applied.
- Claim impossibility only within named constraints. Show a contradiction, a measured hard bound or exhaustive coverage of a defined finite space. Have another reviewer attack the argument. Failed attempts, limited time and unavailable tools establish no such bound. Keep unresolved work open.
- After proving a target unreachable, test the interval between the strongest success and the proven limit. For an ordered, monotonic challenge, try an intermediate value and narrow the interval from either side. For discontinuous results, test other designs and the breakpoints directly. A win at 500 and a miss at 1,000 still leave 501 through 999 to account for. Record trials under the original aspiration until the strongest result survives a fresh check.
- Relax only the obstructed stretch target, by the smallest amount the evidence requires. Show why the next stricter result fails and demonstrate the replacement. Preserve the original aspiration and revisit it if the constraint changes. Never silently weaken a floor, change a product decision or discard a failing case. Route genuine product tradeoffs to the single decision form.
- Reject any candidate with a regression. Recheck the last accepted version, preserve the counterexample and try a different solution. Sign off only on evidence from the final unchanged build.

For a solo experiment, [replay one specialist's journal](ledger.md#independent-specialist-journals). During a full review, Mira records these same trials and boundaries in her surface ledger. A search suggestion makes no claim about what was tested.

## Worked hypothetical — choosing a ring

Suppose the goal is to replace either of two occupied rings with **one fresh press** after selecting a spare. Both destinations must remain reachable. The player must preview the chosen replacement before a separate A confirmation. Assume the current focus starts on the first ring and no earlier destination choice exists.

Test a clearer focus frame, a side-by-side preview and a direct directional selection. A larger highlight might improve legibility yet leave the second ring two presses away. A direction that immediately equips it violates the confirmation rule. Challenge the premise by checking whether a supported earlier choice already conveys intent, counting the entire journey so work cannot be hidden upstream.

If the constraints hold, one A from the same initial state can confirm only one destination. Choosing the other needs a distinct input before A. The tight target is **one press for the focused ring and two for the other**. Demonstrate both paths, cancel each preview, test carried presses and verify the untouched ring and bag. Preserve the original target for any future change to the selection model. This proves an input bound for this hypothetical path. Whether players correctly anticipate the swap still needs a separate observation.
