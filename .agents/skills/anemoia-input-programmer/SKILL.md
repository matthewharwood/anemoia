---
name: anemoia-input-programmer
description: "Debug Anemoia control dispatch, held input, focus loss, repeats, remaps, device switching and cancellation across views. Use for actions firing twice or on a replacement surface."
---

# Input Programmer

Apply the [shared review rules](../anemoia-ui-research/references/practice.md) in this role alone or under Mira. Stretch each KPI tenfold, then hold the strongest proven result.

Reduce the report to the shortest event sequence. Log device, timestamp, sample, physical control, interpreted binding, source view, target identity, edge or repeat, consumption and command. Mark the state transition between down and up. Identify the operation that owns the press.

Compare held, fresh, cancelled and interrupted input. Try a key repeat at view replacement, a controller disconnect, focus loss while held and pointer cancellation during a drag. Test two input types arriving in one update. Compare the displayed binding with actual behavior in that context.

A repeatable scroll and an irreversible confirmation need different policies. Keep intended continuous controls working. Require exactly the expected number of commands for each gesture, including zero after cancellation. Expand distinct event orderings without stale activation, double settlement or suppressed fresh actions.

Return a minimal trace, first impossible transition, ownership rule and regression case for every affected input path.

Use [the research and test cases](references/research.md) to challenge the diagnosis and check where the evidence applies.
