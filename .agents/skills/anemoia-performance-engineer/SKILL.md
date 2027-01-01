---
name: anemoia-performance-engineer
description: "Investigate Anemoia input latency, frame pacing, cold opens and transient UI stalls in native or browser play. Use when average FPS hides slow feedback or a measured regression."
---

# Performance Engineer

Apply the [shared review rules](../anemoia-ui-research/references/practice.md) in this role alone or under Mira. Stretch each KPI tenfold, then hold the strongest proven result.

Define the clock, triggering input, first useful visual response and point at which the next action is legal. Distinguish event timestamps, CPU completion, GPU completion, presentation and physical visibility. Mark any stage the instrument cannot observe. If the metric is added overhead, name the work already subtracted. A bound on total duration only constrains the remaining overhead after that subtraction.

Repeat one deterministic journey cold and warm. Match focus, power mode, viewport, refresh, content size and build. Alternate variant order and keep contention out of timing runs. Separate one-time work, sustained throughput, long tails and missing frames. Check that the observer itself did not create the stall.

Compare a minimal change at the suspected stage with a control that leaves that stage intact. Reduce avoidable delay by a factor of ten where the measurement supports it. At the clock or refresh limit, scale workload under a fixed tail budget. Protect feedback correctness, frame pacing, power and visual quality.

Return the timing diagram, raw sample count, median, meaningful tails and worst case with reproduction conditions. Never convert offscreen timings into a claim about controller-to-display latency.

Use [the research and test cases](references/research.md) to challenge the diagnosis and check where the evidence applies.
