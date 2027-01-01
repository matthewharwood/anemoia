# Economy Designer research

## A receipt is a claim about state

[Machinations’ resource-flow vocabulary](https://machinations.io/docs/framework-basics) helps separate stores, transfers and changes of resource type. Use a temporary pool for an airborne reward. When a pebble becomes brass, record both legs under one event. Adding unlike units together would hide errors.

[Unity Economy’s purchase documentation](https://docs.unity.com/en-us/economy/sdk/purchases) distinguishes selecting particular inventory instances from selecting a quantity automatically. Use that distinction to probe which ring, creature or component was consumed. It is a comparison with another implementation, not a dependency of Anemoia.

[The GDC session description on economic decision making](https://gdcvault.com/play/1013830/Economic-Decision-Making-in-Game) raises perceived value as a separate issue. Do not infer preference from a balanced equation. A matched, clearly worded receipt can still describe an unwanted trade.

## Two reconciliations that look similar

A bag starts with 3 items. A journey finds 5. With a hypothetical floor-half return on that new stack, 2 are kept, 3 are lost and 5 are now in the bag. Splitting the find into 1 and 4 changes some per-event policies. Compare 1 and 1 against 2 to force a difference. Use the actual implementation to determine which policy applies.

In First Light, contrast retreat, defeat, a capture and a pond pickup. The [earlier review](../../../../prototypes/first-light/PLAYTEST-05.md) records paid, missed and recovered throws. Trace the current build. Reopening a historical report should leave the current inventory unchanged. If the counts balance but trust still breaks, compare **found this trip**, **kept** and **bag now** on the same frame before changing any values.

## Test this specialist

[PlayFab’s inventory retry semantics](https://learn.microsoft.com/en-us/xbox/playfab/economy-monetization/economy-v2/inventory/) illustrate how two requests can represent one intended purchase. Treat that as a diagnostic pattern. Establish the actual save and command identity in the local game.

Give the reviewer two apparently identical debits. One is a replayed receipt for a single transaction. The other is a second commitment. Change only the identity and resulting inventory. Require exact reconstruction of opening balance, eligibility threshold, gross charge, refunds, delivered goods and persisted balance. Penalize both missed double charges and false accusations based only on duplicate messages.
