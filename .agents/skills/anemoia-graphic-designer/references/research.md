# Graphic Designer research

## Measure the rendered specimen

[Xbox text display guidance](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display) specifies a body-height measurement spanning ascenders and descenders. It also treats text embedded in glyphs as text. Separate this check from the size in a font configuration file. Record both the display resolution and UI scale.

[Legge’s review of digital reading with low vision](https://legge.psych.umn.edu/sites/legge.psych.umn.edu/files/2020-08/Legge%202016%20Reading%20with%20Digital%20Low%20Vision.pdf) discusses angular print size and magnification. A desktop screenshot can pass a pixel check yet say little about a sofa viewing distance. If screen size or distance is unknown, keep the pixel measurement and leave the angular claim unverified. Long-form reading evidence does not establish split-second digit identification.

[MDN’s numeric font feature reference](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-numeric) distinguishes equal-width and proportional numerals. Verify support in the selected font and renderer. Equal-width digits can stabilize changing columns while using more room. Decimal alignment requires its own test. Native egui and browser CSS take different paths.

## A substitution experiment

In [First Light's type assignments](../../../../prototypes/first-light/src/ui/ink.rs), compare title, label and body roles with the actual font data. Show 9 → 10, 99 → 100, +1 → −1, 0/O and 1/I/l at real size. Vary the background and action state independently. Compare scanning for the sole changed value with comparing two different units side by side.

If a sign disappears in one fallback face, isolate font coverage, shaping, clipping and contrast. If all glyphs survive yet unrelated numbers seem paired, follow the [UI designer’s grouping test](../../anemoia-ui-designer/references/research.md).

## Test this specialist

[The OpenType feature registry](https://learn.microsoft.com/typography/opentype/spec/features_pt) defines proportional and tabular figure substitutions. Inspect which feature and font are actually used in the rendered run. Equal figure advances alone cannot establish that a sign remains distinct.

Create a specimen where the column shifts with value width and a second where the column is steady but a stroke disappears. Ask the specialist to predict which failure a feature change can fix. Test unseen values in the actual rasterizer, including a digit change with constant sign and a sign change with constant digits. Require the explanation to match both geometry and glyph evidence.
