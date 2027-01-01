# The Anemoia look

For the Grove, let violet shade give way to luminous yellow-green foliage, pale blue distance and a restrained rose cast in the brightest mist. Greens carry color. Keep cool sky and water lighter and quieter. Keep the copper eyespot, warm fingers, wood, glass rim and brass readable. Softness belongs in the light and distance. Check the player can still find the interactive silhouette, read a gesture and separate foreground from ground.

## Source and uncertainty

These settings come from the supplied *Bevy Dreamcore Grade* notes on [the Lightroom study](https://www.instagram.com/reel/DfhmpqwR-j-/). The [supplied WGSL](../../../../tools/reels/112/porchlight/grade/dreamcore_grade.wgsl) is already tracked verbatim. It is a display-space interpretation. Adobe slider math and the original mask coverage are unknown.

| Panel | Captured or estimated controls |
|---|---|
| Light | Contrast −20, highlights −30, shadows +35, whites +8, blacks +22 |
| RGB curve | Approximate pairs (0.02, 0.04), (0.16, 0.15), (0.46, 0.47), (0.79, 0.78), (0.99, 0.97) |
| Color | Temperature −21, tint −38, saturation +31. The −39.5° hue control may apply to a local mask. |
| Effects | Texture −8, clarity −18, dehaze −8, vignette +5. Positive means brighter edges. |
| Split tone | Hue, saturation and luminance for shadows (268°, 12, +6), mids (65°, 6, +4), highlights (346°, 11, +7) |

| HSL channel | Hue | Saturation | Lightness |
|---|---:|---:|---:|
| Red | 0 | −8 | +12 |
| Orange | −3 | −8 | +16 |
| Yellow | −12 | +5 | +21 |
| Green | −18 | +20 | +28 |
| Aqua | −12 | −18 | +21 |
| Blue | −10 | −25 | +32 |
| Purple | +3 | −12 | +16 |
| Magenta | 0 | −10 | +12 |

Yellow and aqua may have been +22. Exposure, vibrance, global wheel, balance, blending, grain and sharpening were not reliably captured. Keep them as explicit experiments. The original notes' native `ColorGrading` approximation uses temperature −0.021, tint −0.038, post-saturation 1.20 and an inferred +0.20 EV. Native HDR controls do not reproduce the eight color bands or tinted wheels. Do not stack that preset with the fitted display transform.

## Reference experiment

Use the [corrected WGSL](../../../../tools/reels/112/porchlight/grade/dreamcore_grade_fixed.wgsl) for [offline comparisons](proof.md#compare-hue-on-a-neutral-frame). In WGSL `select(false_value, true_value, condition)` takes the second value when true. The supplied original reverses the HSL-to-RGB branches for `q`. At lightness below 0.5 the correct expression is `l * (1 + s)`. Preserve the historical source for provenance.

The function expects **display sRGB** and two blurred versions in the same space after tone mapping. It softens local contrast, cools white balance, compresses luminance, applies the point curve, tests hue and saturation, adjusts overlapping HSL channels with a neutral guard, adds the three wheels, mixes pale haze and brightens the edges. Blur widths are an approximation. The project’s [older Metal study](../../../../tools/reels/112/porchlight/grade/develop.metal) also explores reduced strength and a targeted foliage shift. Treat it as historical look development. Compare amount 1 and a gentler mix when needed. Choose warm-color protection or a motivated mask over an indiscriminate hue shift if the skin or props break.

## The shipping path

1. [Camera optics](../../../../src/camera.rs) use HDR, TonyMcMapface, bloom and depth of field. [Air](../../../../src/atmosphere.rs) integrates [atmospheric light](../../../../assets/shaders/air.wgsl) after the main pass before early post-processing. Its 3D grade field is separate from the final display correction. `terrain::grade` shapes the ground.
2. [Card activation](../../../../src/cards.rs) inserts `Grade` only for positive `look.grade` when `ANEMOIA_NEUTRAL` is **absent**. The string `0` still disables the pass. `assets/world.ron` sets the Grove to 1.0. The default is 0 and Studio exposes 0–1. Scope a card intensity adjustment there before retuning the shared shader.
3. `FullscreenMaterialPlugin<Grade>` runs after tonemapping in Bevy 0.20.1. [grade.wgsl](../../../../assets/shaders/grade.wgsl) reads linear color at group 0 binding 0, encodes to display sRGB, applies the fitted bounded correction and green-sensitive contrast, mixes by intensity at binding 2, then decodes to linear for the render target. Preserve both transfer functions. An already encoded PNG needs neither another encode nor a second grade.
4. [native.ts](../../../../web/src/render/native.ts) extracts a literal WGSL slice from `let r = display.x` through just before `let rgb =`. Preserve these anchors, vector typing, `adjusted` and `contrast` or update the adapter deliberately. [print.frag.glsl](../../../../web/src/render/print.frag.glsl) applies the final intensity mix in display space and adds its tiny output dither. If changing the transform, verify both renderers in motion. A source-level build cannot prove the GLSL runs.
5. [tools/grade.py](../../../../tools/grade.py) fits the residual and **overwrites** the shipping shader. Only run for a requested refit, in an isolated copy with aligned neutral frames and reference plates. Preserve the existing fit. Inspect the generated diff and alternating-frame holdout before promoting it. Do not train on the holdout or paste the helper WGSL over a fragment entry point.
