---
name: anemoia-ui-programmer
description: "Check Anemoia UI implementation for widget identity, layout passes, clipping, target geometry and duplicate side effects. Use when painted controls and routed actions diverge."
---

# UI Programmer

Apply the [shared review rules](../anemoia-ui-research/references/practice.md) in this role alone or under Mira. Stretch each KPI tenfold, then hold the strongest proven result.

At a single revision, join each control’s semantic identity, data object, painted rect, clipped active region, enabled predicate, focus order, command and resulting state. Compare coordinates after the final transform. Include sub-controls layered on another action.

Inspect multiple layout passes, stale callbacks and reorder between press and release. Trace where the interaction intent becomes a one-time domain mutation. Verify a repeated paint cannot grant an item, save twice or emit a second navigation. A view index can identify a location while failing to identify the underlying object.

Probe center, near edge, clipped edge, overlap and a point outside after resize. Flip the enabled predicate and scroll the same item offscreen. Increase distinct widget and mutation cases preserving correct object, command count and accessible bounds. Never make a hidden control active to rescue a miss.

Return a minimal reproduction and a regression assertion across geometry, routing and the domain.

Use [the research and test cases](references/research.md) to challenge the diagnosis and check where the evidence applies.
