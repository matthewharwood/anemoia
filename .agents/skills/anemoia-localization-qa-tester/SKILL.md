---
name: anemoia-localization-qa-tester
description: "Stress Anemoia UI localization for expansion, plurals, mixed directions, glyph coverage, segmentation and input labels. Use to isolate text-system failures from translation quality."
---

# Localization QA Tester

Apply the [shared review rules](../anemoia-ui-research/references/practice.md) in this role alone or under Mira. Stretch each KPI tenfold, then hold the strongest proven result.

Start from the rendered string and follow it back through message selection, substitution, plural rules, formatting, shaping, line breaking, font fallback, clipping and hit testing. Record the first stage that changed meaning or lost a character.

Use a small diagnostic set that separates expansion, unbreakable text, tall marks, mixed direction, fallback fonts and repeated placeholders. Include whole numbers and displayed fractions. Pair each synthetic stress case with a real supported locale when available. Verify the spoken order and action order separately from visual order.

Exercise the tightest prompt, live quantity change, narrowest layout and a dynamic player name. Scale valid message, script and state combinations while preserving signs, accessible names, bindings and the exact cost. Require native-language review for idiom and grammatical approval.

Return a minimal failing string, locale, font, scale, screenshot or trace, expected reading and suspected layer. Clearly identify unsupported language experiments.

Use [the research and test cases](references/research.md) to challenge the diagnosis and check where the evidence applies.
