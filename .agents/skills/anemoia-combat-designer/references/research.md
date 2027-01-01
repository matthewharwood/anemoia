# Combat Designer research

## Align urgency, availability and presentation

[Riot’s Clarity in League](https://www.leagueoflegends.com/en-us/news/dev/clarity-in-league/) describes prioritising consequential effects and aligning visible shapes with actual gameplay. Rank cues by the cost of missing them and time left to act. The most damaging event may already be unavoidable. A less spectacular prompt can still be the only live choice.

[Xbox guidance on UI time limits](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-116-time-limits) draws a boundary around timed interactions outside the core mechanic. Audit an expiring explanation separately from a deliberately timed parry. Do not turn the guidance into a reason to rebalance an attack.

[Game Accessibility Guidelines on adjustable speed](https://gameaccessibilityguidelines.com/include-an-option-to-adjust-the-game-speed/) suggests timing alternatives. Where slowdown already exists, compare what happens to simulation time, UI animation and real input sampling. Treat any new assist or difficulty rule as a design proposal.

## Boundary experiment

For a hypothetical legal range of ticks 12 through 17 inclusive, inject at 11, 12, 17 and 18. If the cue appears at 14, determine whether those first two ticks were advertised by another channel. A prompt still glowing after closure could be an acknowledgement. Verify its state and binding before naming a bug.

In First Light compare X capture, RT parry, LT lantern or wax, LB Flash and RB assist or continue under the [binding contract](../../../../AGENTS.md). Contrast held and fresh presses at report entry. Use the [performance engineer](../../anemoia-performance-engineer/references/research.md) to separate queueing delay from a late simulation signal.

## Test this specialist

[Riot’s combat patch notes](https://2xko.riotgames.com/en-gb/news/game-updates/2xko-patch-notes-1-1-3-mar-10-2026/) distinguish startup, active and recovery phases in an actual fighting game. Use that distinction to ask which phase a visible cue describes. Derive timings from Anemoia’s own simulation.

Shuffle short traces where the prompt is a warning, a legal invitation or a late acknowledgement. Offset render frames from simulation ticks. For each trace check the inferred first and last legal input against the command log, including the ticks just outside. Require the specialist to preserve a legitimate early warning and flag a late invitation without claiming to know human reaction time.
