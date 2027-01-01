# UI Programmer research

## Draw, resolve, commit

[egui’s discussion of multi-pass immediate mode](https://docs.rs/egui/latest/wasm32-unknown-unknown/egui/) explains why a rendering function can run more than once. [Context discard behavior](https://docs.rs/egui/latest/egui/struct.Context.html) is useful for reproducing layout retries. Count distinct user intents and domain mutations separately from repeated measurements or repaints. Use the dependency version in the selected Cargo.lock.

[egui widget identity](https://docs.rs/egui/latest/egui/struct.Id.html) provides a handle for state across frames. Distinguish an object ID from the ID of a particular presentation of that object. Two views of one character may share the same character record but require different focus state. Conversely, a row surviving a sort should not acquire the previous occupant’s pending action.

## Reproduce a mismatch

Trace [First Light’s target collection](../../../../prototypes/first-light/src/ui/mod.rs), [pointer handling](../../../../prototypes/first-light/src/ui/pointer.rs) and [desktop command queue](../../../../prototypes/first-light/src/desktop.rs). Use the actual displayed frame's origin and scale. Verify the final clip and priority when two active rectangles overlap. Compare keyboard focus with pointer position after switching devices.

[The native target tests](../../../../prototypes/first-light/src/ui/tests.rs) include virtual fingertip checks. Extend a center-point walk with a disappearing target, same-position replacement, scaled border point and scrolled-out row. An ordinary release over the intended control can activate it. A release over a replacement cannot inherit that owner's press. For a browser implementation inspect its actual event handlers and stacking context. Do not import egui assumptions.

## Test this specialist

[Bevy’s deferred Commands queue](https://docs.rs/bevy/latest/bevy/ecs/system/struct.Commands.html) illustrates why a command and its visible world mutation can occur at different points. Use this branch for Bevy. In another client trace the actual reducer, callback or message dispatch.

Independently vary the number of layout passes, routed commands and domain writes. Include a healthy two-pass layout, one command delivered twice and one operation making two legitimate related writes. Require identification of the earliest broken invariant by stable interaction and entity ID. A fix must preserve the legitimate multi-write operation and remain correct when layout repeats.
