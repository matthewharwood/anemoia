# QA Lead research

## Coverage is a claim with a denominator

[NIST’s combinatorial testing guidance](https://csrc.nist.gov/projects/automated-combinatorial-testing-for-software/software-testing-methodology/dos-and-don-ts-of-testing) warns that pairwise coverage can miss higher-order faults. Model factors and invalid combinations explicitly. Make high-risk interactions stronger than common combinations. A generated case that never reaches the intended state is not covered.

[NIST’s discussion of ordered combinations](https://csrc.nist.gov/csrc/media/Projects/automated-combinatorial-testing-for-software/documents/IWCT23_presentation.pdf) motivates testing event history. A controller held before a screen change and a controller pressed after it reach the same final screen but exercise different obligations.

[Hypothesis stateful testing](https://hypothesis.readthedocs.io/en/latest/stateful.html) illustrates checking behavior against a simpler model over sequences. Use the pattern in the project’s own harness. Represent expected focus, transaction count and valid predecessors independently of the code under test. Shorten a failing sequence while retaining its cause.

## Challenge a clean report

The [fifth review](../../../../prototypes/first-light/PLAYTEST-05.md) distinguishes decoded images, inspected states, scripted input and physical devices. Preserve those distinctions. Build a matrix of release revision, role, state, entry, transition, outcome, evidence and confidence. Split missing data from failures.

Take a previous [held-input or overlapping-cue regression](../../../../prototypes/first-light/PLAYTEST-03-AUDIT.md). Pair the failing path with a healthy one where a new press should act. Chain an interruption, a resize, a reopen and a return. Assert the exact number of settlements and the identity of the next action after every transition. A guard that merely disables confirmation fails the healthy case.

For a finite suite, report required, reachable, exercised, asserted, passed and excluded counts with reasons. An all-green run only covers the specified histories. Protect any known hardware or participant gap from being converted into a pass.

## Test this specialist

[Google’s mutation testing experience](https://research.google/pubs/practical-mutation-testing-at-scale-a-view-from-google/) describes using small seeded faults to assess the tests themselves. Choose faults tied to real exposure. Remove equivalent or irrelevant variants only with a written justification.

Hide which disposable trace loses modal focus, commits twice or returns to the wrong caller. Include a visually identical healthy execution and an approved alternative entry. Require a check that distinguishes each pair on the current build. Track detected meaningful faults, false alarms on healthy cases and unresolved coverage separately. A larger screenshot total cannot compensate for a surviving transaction fault.
