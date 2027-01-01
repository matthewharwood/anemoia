# Performance Engineer research

## Choose endpoints precisely

[PresentMon’s field definitions](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md) distinguish intervals between Present calls and how long a frame was actually displayed. Retain dropped and unobserved events separately. [Microsoft’s GPUView overview](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/using-gpuview) explains the event timeline available in a native trace. Link a visible state change to its specific frame before blaming the GPU or display queue.

[The web.dev INP breakdown](https://web.dev/articles/optimize-inp) separates waiting for a callback, handling it and waiting for presentation. Use [Chrome’s performance recording reference](https://developer.chrome.com/docs/devtools/performance/reference) to align actual work. A page metric does not cover every continuous game input or identify when a scene finished loading. Instrument the action that matters.

## A comparison that can overturn the diagnosis

Use [First Light’s documented timing modes](../../../../prototypes/first-light/README.md). Keep the normal window, direct path and offscreen sample separate. If a hitch only appears in the first displayed inventory, compare cold decoding or upload, first text layout, pipeline creation and window presentation. Retest the next open with a different inventory and the same assets to isolate data-dependent work.

At 60 Hz a frame period is about 16.7 ms. A two-frame visual wait cannot identify where those milliseconds went. With 12 observations a nearest-rank p99 is just the maximum. Report that limitation and get more independent runs. For noisy values choose a conservative reporting resolution before testing. A win within noise cannot raise the floor.

## Test this specialist

[NIST’s one-sided exact binomial limits](https://itl.nist.gov/div898/software/dataplot/refman2/auxillar/exacbino.htm) support a narrower question than estimating p99 precisely. Predeclare a wait threshold and ask whether the exceedance probability is below 1%. With zero exceedances in n independent, representative trials under the same conditions, the one-sided 95% upper limit is 1 − 0.05^(1/n). At n = 298 it is about 1.00024%. At 299 it is about 0.99691%. This is a fixed-sample example. It does not estimate the latency of the 99th percentile, justify repeated looks or make adjacent frames independent.

Give the reviewer the same apparent success count as 299 neighboring frames from one opening, then as separate randomized openings. Check that the verdict depends on the sampling unit, missing events and planned stopping rule. Include overlapping CPU and GPU spans to catch double counting. A tight bound for one condition cannot cover an untested device.
