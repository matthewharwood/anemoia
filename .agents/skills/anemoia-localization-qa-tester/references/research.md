# Localization QA Tester research

## Fit has several independent dimensions

[W3C text size in translation](https://www.w3.org/International/articles/article-text-size/) explains why very short labels can grow disproportionately. Estimate with real strings and measured glyph bounds. One global expansion percentage is a stress setting, never a guarantee. Try both a long compound and a taller line with combining marks.

[Microsoft’s pseudolocalization guide](https://learn.microsoft.com/en-ca/globalization/methodology/pseudolocalization) helps expose hard-coded strings, truncation and concatenation. Add visible boundaries around text in a disposable copy while preserving placeholders, escapes and button glyph tokens. A translated fragment can still be in the wrong grammatical position.

[Unicode CLDR plural rules](https://cldr.unicode.org/index/cldr-spec/plural-rules) use minimal pairs and locale-specific categories. Compare 0, 1, 2, 11, 21 and a displayed 1.0 where supported. Derive expected categories from the target locale, including visible fractions. A valid category is not itself a complete translated sentence.

[W3C guidance on directional isolation](https://www.w3.org/International/questions/qa-bidi-unicode-controls) addresses mixed-direction inserts. For markup use appropriate directional markup. For plain text test isolated inserts through the actual text renderer. Compare the signed value, Latin name, punctuation and adjacent input hint in logical and visual order.

## An edge case worth keeping

A negative reward followed by a player name looks correct until the amount changes to two digits and the line wraps. Replace only the name with an opposite-direction example, then only the number. Inspect the raw value, the resolved localized string, shaped glyphs and final clip. A shifted minus with the right underlying balance must still fail. Do not “fix” a shaping issue by reversing the string or trimming code units.

## Test this specialist

[Unicode’s bidirectional algorithm](https://www.unicode.org/reports/tr9/) defines how directional isolates affect surrounding text. Compare raw logical order, resolved runs and rendered glyph positions. Never infer the stored identifier from its visual order alone.

Hand the reviewer one mirrored layout with correct action bindings, one corrupted mixed-direction identifier and one synthetic locale with unknown support. Require a separate verdict on meaning, mechanics and shipping scope. Count diagnoses localized to the correct stage after changing only one insertion. Distinguish a documented locale regression from diagnostic risk when the supported locale list is unavailable.
