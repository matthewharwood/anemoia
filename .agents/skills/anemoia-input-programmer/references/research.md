# Input Programmer research

## Do not conflate a device edge with an intentional press

[Bevy ButtonInput](https://docs.rs/bevy/latest/bevy/input/struct.ButtonInput.html) documents keyboard focus transitions and the different treatment of gamepad buttons. Confirm the locked bevy_input button_input module. A focus change can produce a release or press observation even when a key never moved. Check the preceding focus event before blaming a repeat.

[winit KeyEvent](https://docs.rs/winit/latest/winit/event/struct.KeyEvent.html) separates physical key, logical key, text and repeat. [Browser KeyboardEvent.repeat](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/repeat) is a separate signal. Compare commands to bindings rather than matching text in a localized glyph. A release or synthesized focus transition need not be labeled as repeat.

[Pointer Events](https://www.w3.org/TR/pointerevents/) distinguishes cancellation and capture loss from ordinary release. Capture can end normally after release. Inspect order before treating every lost capture as an abort. See [Xbox input guidance](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-107-input) for evaluating alternatives to holds, simultaneous input and rapid tapping.

## A transition proof

In [First Light controls](../../../../prototypes/first-light/src/controls.rs), follow the pressed target into [dispatch](../../../../prototypes/first-light/src/ui/mod.rs). Compare holding A across defeat, releasing while Log is focused and pressing A again. Only the fresh press should open the log. Add a focus change immediately before release. Compare with holding an intentionally continuous action while the same view remains active.

Read [the binding contract](../../../../AGENTS.md) before applying any platform convention. Test simultaneous keyboard and pad activity as a conflict, preserving which device actually acted rather than allowing idle axis noise to decide.

## Test this specialist

[winit’s window event documentation](https://docs.rs/winit/latest/winit/event/enum.WindowEvent.html) describes synthesized key transitions on focus changes on particular platforms. Verify the locked version, backend and whether that information survives into the action layer. A false repeat flag cannot prove a fresh press.

Give the specialist a carried press, a genuine release and rapid repress, and a device change while both controls are down. Vary focus and update boundaries. Require exact predictions for consumed edges and domain commands. A remedy that suppresses both the stale command and the first legitimate new one fails. Confirm an intentional held repeat still works.
