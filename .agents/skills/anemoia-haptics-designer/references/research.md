# Haptics Designer research

## What can the player actually feel?

[Xbox haptics guidance](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-110-haptic-feedback) covers control over feedback and alternative channels. Check whether vibration is necessary to learn an otherwise hidden state. Confirm that disabling feedback also prevents delayed effects already queued.

[Apple’s audio-haptic design session](https://developer.apple.com/videos/play/wwdc2021/10278/) offers examples of coordinating sound, motion and tactile events. Borrow the timing question, without assuming a phone actuator and a gamepad can express the same envelope. Test one cue with the other channels unavailable, then together.

[Bevy’s GamepadRumbleRequest API](https://docs.rs/bevy/latest/bevy/input/gamepad/enum.GamepadRumbleRequest.html) describes additive requests and device-level stopping. Confirm the installed version in bevy_input's gamepad module. Two half-strength requests overlapping on a motor can sum during their overlap. Stopping a device to replace one effect risks cutting another. Inspect the actual backend, which may have different actuator capabilities.

## Test the negative case first

Search the active surface for an event producer, plugin, request consumer and disable path. Controller input support, a rumble type in a dependency and a synthetic pad exercise do not establish a haptic feature. If installed, label two events by intended recipient. Disconnect A while both should be active, reconnect in reversed order, then change the setting. Record which device receives a command after each transition.

A trace showing a valid request can justify an implementation conclusion. It cannot establish that a person felt a helpful distinction. Seek representative hardware and appropriate participant feedback before making that claim.

## Test this specialist

[Microsoft’s XInput vibration call](https://learn.microsoft.com/en-us/windows/desktop/api/xinput/nf-xinput-xinputsetstate) addresses a particular controller index and reports an API result. Inspect the actual backend before transferring this test. A successful call cannot establish what the player felt.

Compare a finite pulse that expires before pause, two stacked pulses that outlive one cancellation, and a correctly timed stop sent to the wrong device. Withhold the hardware trace at first. Check that the reviewer requests the evidence that distinguishes them and revises the predicted end time once it arrives. Count false stop alarms separately from unintended continued output.
