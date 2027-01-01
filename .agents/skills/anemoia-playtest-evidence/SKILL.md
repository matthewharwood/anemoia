---
name: anemoia-playtest-evidence
description: Capture actual Anemoia game frames, annotate the player decision and verify before and after evidence in Linear. Use with Mira when banking a playtest finding, picking up or reopening an issue, or preparing to close one.
---

# Mira · Playtest evidence

Make the issue understandable from the picture. Someone who missed the playthrough should be able to find the disputed words or action, understand the effect on play and repeat the check.

## When the player is waiting

1. Secure the frame **before** searching Linear. Verify the launch record against the active process. [Capture only the client](references/capture.md) in a new take. Leave time, input, focus, profile and candidate alone. For an existing capture verify its state and hash.
2. Open the original. Check the intended state, full frame, privacy and legibility. Tell the player promptly when the frame is safely retained and they can resume. If the moment has passed, preserve their words, record the gap and reproduce separately. A reconstruction cannot replace an observation.
3. Record who played, pass, build, seed if known, client size, trigger, timing and uncertainty. Label live play, scripted input, rendered fixture and inference separately. For events between frames, pair the last known state with the first changed state. Use a trace for timing or input claims.

## From intake to closure

- Search the [correct Linear project](../anemoia-ui-research/references/linear.md) including closed issues. Follow the user's scope for filing, reopening and publishing. Only the coordinator posts. For an audit or rehearsal prepare local evidence only.
- On every issue Mira takes into progress, check for a usable baseline. Reuse an exact verified capture. Otherwise [make an annotated sheet](references/capture.md#annotate) and [post and read it back](references/linear.md). On a new symptom or a reopened issue, start a new comparison against the relevant earlier result. Keep old comments. Do not repost an unchanged sheet.
- During a player pass, capture and bank without fixing. Attribute independent observations to the player. Preserve the original even if the annotation or upload fails. If no valid picture survives, record the exact missing state and take a labelled reproduction as soon as feasible.
- After a fix, take a **new** screenshot on the candidate being verified. Match the route, feature state, input legend, viewport, background and decision time where possible. Explain any differences. Use the same landmarks and comparable framing. Show why the issue is resolved and one neighboring control that must still work. Pair this with the relevant behavioral checks.
- **Before closing** publish the annotated updated view in the same issue and verify its comment, attachment and actual image. Link the earlier comparison or disclose missing original evidence. Recheck the issue for new feedback. Keep it open if the new evidence is missing, stale, ambiguous, or any acceptance check is unresolved. A screenshot cannot settle feel, timing across a frame gap, unrelated devices or an unobserved branch.

Retain the raw frame, annotation plan, output, hashes and [publication receipt](references/linear.md) under the ignored run folder. Screenshots and issue bookkeeping never count as a studio review or a change to the game.
