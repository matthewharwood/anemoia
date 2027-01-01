---
name: anemoia-dreamcore
description: "Direct, tune or verify Anemoia’s Dreamcore palette across stills, video references, Bevy and browser shots. Use for color or lighting drift, hue A/B tests, native versus web parity, Grove proof frames and display shader changes in this project."
---

# Anemoia Dreamcore grade

Identify the frame, card, shot time, camera, renderer, input color space and whether the display transform is already baked. Use **one** final display grade. Protect the readable gesture, warm focal prop and existing atmosphere. Keep the released appearance unless the request calls for a change.

- For stills and motion targets in [$anemoia-3d-workflow](../anemoia-3d-workflow/SKILL.md), use [the look and captured controls](references/look.md). Establish palette before generation. Compare a held frame and a moving shot.
- For a real-time edit, trace [the native and browser paths](references/look.md#the-shipping-path). The fitted Grove pass already incorporates the reference direction. Keep its card-level bypass, shadow detail and the shared web extraction contract. Changing a grade must not recolor unrelated rooms or HUD.
- For a reference experiment or regression, use [the proof procedure](references/proof.md). It includes isolated neutral and graded captures, a Windows portrait workaround, the corrected WGSL preview and exact scoring commands.

## Diagnose in this order

1. Align the frame index, pose, crop, lens, subject scale and light. Resolve silhouette, motion or contact errors at source. A shader cannot fix composition.
2. Inspect the same view without the residual grade. Air, fog, bloom, depth of field, exposure and tonemapping remain present. If the neutral scene is already wrong, isolate materials or lighting first.
3. Compare current output with the approved target. Experiment on a neutral copy with hue 0° and −39.5° when relevant. Inspect sky, foliage, skin, copper, wood, translucent glass, separation in mist and text legibility. Choose based on the shot, including temporal stability.
4. Report the chosen variant, evidence paths, renderer, dimensions, visible trade-offs, color metrics and timing where measured. Separate original-film fidelity, unchanged-shot regression and browser parity. Missing references leave the corresponding match unverified.
