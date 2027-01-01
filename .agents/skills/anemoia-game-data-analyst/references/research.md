# Game Data Analyst research

## Establish what was counted

[Gameplay Metrics in Game User Research](https://cmps-people.ok.ubc.ca/bowenhui/game/readings/gameAnalyticsCh14.pdf) discusses instrumenting different games for particular questions. A persistent world, repeatable expedition and single onboarding visit need different definitions of exposure. Inspect the event that actually fires before treating its name as evidence of success.

[Amplitude’s funnel definitions](https://amplitude.com/docs/analytics/charts/funnel-analysis/funnel-analysis-how-amplitude-computes) illustrate how ordering and filters affect inclusion. Define whether intervening visits are allowed, whether one success closes all attempts and whether a retry crosses a session boundary. Reproduce the rule locally. No external analytics service is needed.

[Microsoft’s experimentation guidance on data quality](https://www.microsoft.com/en-us/research/articles/data-quality-fundamental-building-blocks-for-trustworthy-a-b-testing-analysis/) highlights instrumentation as part of the experiment. Cross-check expected assignment or exposure counts when randomization exists. A missing device class or dropped error event can move the measured rate without changing behavior. Treat self-selected comparisons as descriptive.

## A hand calculation that catches double counting

Count one ten-minute window per player from first start, ending early at the first success. A succeeds within the window on the third attempt after two observed failures. B succeeds once. C starts and the recording ends before an outcome or the ten-minute cutoff. Among known outcomes, two of four attempts succeeded. Two of two players with complete follow-up succeeded. Across all three starters, success within ten minutes is bounded between two thirds and one. Disclose C separately. None of those quantities measures confusion.

Use [Anemoia's notebook](../../../../docs/research.md) to keep one claim linked to multiple observations and counterexamples. A screenshot cut from a video and the same event in an exported CSV count as two representations of one observation.

## Test this specialist

[Cochrane’s missing-data discussion](https://www.cochrane.org/authors/handbooks-and-manuals/handbook/current/chapter-10) motivates making assumptions explicit and checking how conclusions change. Transfer this reasoning to observational game records without importing claims about treatment effects.

Give the specialist counts of successes S, confirmed terminal failures F and unresolved cases U in one defined window. Require bounds S/N through (S + U)/N for N = S + F + U > 0. Then reveal a retry and vary whether it belongs to that window. Check that first-attempt success stays fixed, the visit outcome changes only where justified and the reviewer refuses an unidentified denominator. Preserve counts as well as rates.
