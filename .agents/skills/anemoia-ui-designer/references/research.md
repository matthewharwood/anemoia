# UI Designer research

## Three ways grouping can fail

[Experimental work on competing proximity and similarity cues](https://pubmed.ncbi.nlm.nih.gov/9797920/) motivates putting the cues into conflict. Move the price near the wrong item without changing its styling. Then restore proximity but make it resemble a category heading. Does the ambiguity follow location or treatment?

[Carbon's grid system](https://www.carbondesignsystem.com/building-blocks/foundations/2x-grid/overview) distinguishes fixed geometry from fluid spans. Apply the distinction to a compact inventory and ultrawide details pane. Treat its spacing units as an example. Derive Anemoia's sizing from its runtime transform and content.

[Whitney and Levi’s crowding review](https://www.cs.jhu.edu/~ayuille1/JHUcourses/ProbabilisticModelsOfVisualCognition2018/Lec2/VisualCrowding.pdf) distinguishes noticing an object from recognizing it among neighbors, particularly outside central vision. Compare an isolated warning, one near similar marks and one in the periphery during a real task. A still can reveal collisions but cannot establish fixation or reading performance.

## The last usable width

In First Light [drawing and input share a design transform](../../../../prototypes/first-light/src/ui/ink.rs). Convert between design units and final pixels before diagnosing a spacing failure. Capture the same choice at compact, default and ultrawide sizes. Probe a narrow interval around the first actual wrap. Confirm that removing an optional detail does not detach a button from its item or change which item it activates.

Try a case with two identical quantities and different costs. Ask which price belongs to the focused item. If a divider fixes the association in one orientation but fails with a wrapped name, replace the relation rather than repeatedly tuning individual offsets.

## Test this specialist

[W3C’s reflow discussion](https://www.w3.org/WAI/WCAG22/Understanding/reflow) distinguishes controls that can reflow from content such as a map whose spatial relationships are essential. Check that the exception stays local to that content.

Use unseen widths immediately below, at and above a predicted breakpoint. For adjacent nonshrinking clusters add their minimum widths, intervening gaps and outer insets once. Compare the prediction with rendered rectangles after rounding, then check the height of the wrapped result and input order. Score exact boundary predictions separately from unverified scan order. Hiding an action to make a row fit fails.
