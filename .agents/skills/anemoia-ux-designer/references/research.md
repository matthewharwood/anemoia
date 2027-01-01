# UX Designer research

## History and focus have different lifetimes

[Xbox navigation guidance](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-112-ui-navigation) covers predictable movement and multi-input paths. Use it to check which elements are reachable in the present layout. Follow the game’s actual [controller contract](../../../../AGENTS.md) when an example uses different bindings. Peer tabs change the active view without pushing another trip onto the history stack.

[The W3C modal dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) covers focus containment, initial placement, returning focus and exceptional cases where the invoker no longer exists. Transfer those behaviors to native UI. Browser semantics are specific to browser implementations. When an irreversible confirmation opens, compare the least destructive initial focus with the game's existing rule before changing it.

[Xbox focus handling](https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-113-ui-focus-handling) gives a visual test. Record both the painted focus indicator and the actual next action. A returning screen can remember the correct item while exposing a different action to the controller.

## A reversible walk

Open the same wearer from Party and from a filtered roster. Switch peer tabs, start moving a ring, open a confirmation, then unwind one decision at a time. Compare the preserved caller tuple after each Back. In a second run commit, reorder the inventory and remove the initiating row. The outcome persists once. Restore a meaningful target without selecting another expensive action.

Hold confirm over the transition and release on the replacement. Trace any duplicate command with the [input programmer](../../anemoia-input-programmer/references/research.md). For a genuine ambiguity such as two equally defensible post-commit destinations, isolate the unresolved destination and continue checking unrelated paths.

## Test this specialist

[W3C guidance on keyboard focus after removal](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/) motivates checking where a person can logically continue. Use the local interaction contract to decide which neighbor or caller is appropriate.

Hide the item’s identity behind an unchanged row number in two logs. In one the original item still exists elsewhere, in another it was removed, and in a third the collection is now empty. Require the specialist to predict both painted focus and the next fresh action. Count only recoveries with an actionable continuation, intact caller context and no replay. A fallback that steals a surviving selection fails.
