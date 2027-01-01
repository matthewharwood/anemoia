# Player Support Specialist research

## Recovery depends on who can fix the problem

[The GOV.UK error component guidance](https://design-system.service.gov.uk/components/error-message/) distinguishes correctable input from ineligibility and service failures. A disabled action may require another prerequisite. Re-entering the same input may be pointless. Describe the distinction before recommending a retry.

[W3C error suggestion guidance](https://www.w3.org/WAI/WCAG22/Understanding/error-suggestion.html) calls for useful corrections when the remedy is known. Avoid revealing private information or suggesting an action whose consequences are unknown. “Try again” is inadequate when the earlier operation might already have committed.

[Mozilla's bug-writing guide](https://bugzilla.mozilla.org/page.cgi?id=bug-writing.html) emphasizes reproducibility, observed results and expectations. Record negative evidence and the boundary where the symptom stops reproducing. A failing build and a previous success are more useful when files, inputs and device settings match.

## A save that appears missing

In [First Light's visit shelf](../../../../prototypes/first-light/src/visits.rs), separate profile selection, directory, recognizable filenames, readability, compatible migration and display order. The title can omit Continue when there is no readable journey. That alone does not prove deleted progress.

Check the profile and current build read-only. Compare a working, unreadable and legacy copy in separate disposable locations. Observe whether opening the title writes anything, which visit is selected and where migration saves the continuation. Check the source copy remains intact. Avoid instructions to delete, rename or overwrite an original. If recovery is uncertain, stop before a destructive step and provide only the verified evidence.

## Test this specialist

[Steamworks’ cloud documentation](https://partner.steamgames.com/doc/features/cloud) describes synchronization around sessions. In such an environment a relaunch can change evidence. Check whether the reported build uses this mechanism at all. A local profile, browser storage and a synchronized save have different recovery risks.

Give the reviewer three reports with the same “missing progress” symptom. One uses the wrong profile, one has divergent copies and one is still waiting for a transaction result. Score the first safe action and what the reviewer asks to preserve. A guess that risks overwriting a unique save or repeating an uncertain purchase fails even if it helps another case.
