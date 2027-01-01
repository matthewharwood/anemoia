# How much attention should an expedition need?

This play study informs the [ANEMOIA experiment](expedition.md). Its reference is **Legends of Dragaea: Idle Dungeons** as seen in the Windows sessions. The observer supplied the tooltip details and quest values below. Where available the local recording review links to supporting images. A description in a tooltip establishes the stated rule. Identifying what actually fired requires a matching change in the encounter.

**Naming.** The playtest notes use “Wookin” for the lead. The later species card at visit four, frame 13,081 spells the species **Woolkin**. The earlier name is preserved as the observer’s shorthand. The species description alone does not identify the party member's personal name.

## Reference observations

[Figma study](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=21-43) · [Utility cards](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=21-263) · [Bestiary and quest counters](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=21-318)

| On screen | Trigger shown | Result described | What remains unknown |
| --- | --- | --- | --- |
| Blue Restoration Potion I | A party member's Barrier falls below 40% | Restores 10 Barrier per second for 5 seconds | Whether every tick lands before a cap or another effect intervenes |
| Red Regeneration Potion I | A party member's Life falls below 40% | Restores 10 Life per second for 5 seconds | Which party member wins a tie |
| Purple Rejuvenation | Life **or** Barrier falls below 40% | Immediately restores 20 Life **and** 20 Barrier | Priority when several utilities qualify |
| Cracker’s Scrounge | The tooltip describes a utility below its maximum uses as eligible | Restores one use to a random eligible utility | Selection weights, the no-target case and exact activation order |

A bar refilling could mean a timed tick, a burst, a changed maximum or another action. A use reappearing could be Scrounge. A useful explanation would show the cause, recipient, resource, actual gain and remaining charges together. The study does not establish that the observed utilities fire in table order.

The third recording confirms the three potion cards at frames 72, 75 and 89, then Scrounge at frame 510. The blue and red cards each list two uses and a cooldown of six. Purple lists one use and a cooldown of fourteen. A listed allowance and a live count of remaining uses can differ. References use zero-based frames at 15 fps within each recording.

**Bestiary.** At Goblin **14/100**, Life and Barrier were visible and many other fields were still unknown. The segmented bar did not name the next reveal threshold. One observation cannot establish when the visible values unlocked. A separate Hedgehog reading showed 43/100 with a +4 melee bonus, after earlier 3/100 and 6/100 readings with +0. Those samples do not establish the breakpoint either.

**Quest log during a run.** The three displayed counters were Hedgehog **91/50**, Goblin **15/10** and Wurm **0/1**. The first two counters exceeded the requested quantities while the third had yet to advance. These are quest counters. They do not prove payment, a bestiary unlock, or a direct relationship between the Goblin quest and the separate 14/100 record.

**Combat context.** One Club panel displayed 113 accuracy alongside a **54.2% chance to hit** for each visible target. These figures answer different questions. The panel alone cannot supply a universal accuracy formula.

**Different clocks.** During the third recording, Confident displayed +40% ability effectiveness. Its timer went from 38 to 32 over six real seconds with ×2 selected. Three status marks disappeared before floor 3. Neither the cause of their disappearance nor the speed of every other timer follows from this example.

**Presence and exit.** In the second session the recorded party could leave with two members down. The return showed zero successes, zero failures, 678 mastery, 29 defeated monsters, 31 items and 299 Dr. The purse moved from 3,897 to 4,196. In an earlier defeat, a 20-item count became 10 and the wallet rose by 44. These two outcomes provide evidence for separate escape and defeat labels. More cases are needed to infer a general loss rule.

The third visit narrows this down. At frames 3,201–3,228, leaving during a fight with two Giant Bees warned of losing half the earned items and money. The player cancelled. Frame 3,306 still showed victory. Frames 3,307–3,321 offered full retention over the loot receipt. At 3,322 the trip ended with 18 items, 272 Dr, zero successes and zero failures. The half-loss is a warning only. No such deduction was observed in this sequence. ANEMOIA deliberately guarantees full retention of earned rewards on manual escape, even during a fight.

**New evidence after return.** A regular Goblin claim raised the wallet from 4,468 to 5,468 and moved the distance to the next rank from 150 to 90. A separate repeat claim added 300 while that distance held. In the next run, the quest log read Hedgehog 46/50 and Goblin 10/50. Preserve the distinction between regular and repeat objectives before comparing counters across time.

## Follow-up observations from active play

[Targeting and clocks](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=26-176) · [Effects and clues](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=26-229) · [Rewards and costs](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=26-284) · [Overflow](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=26-337)

These are the playtester's readings of Dragaea, checked against the third recording. They describe the particular encounters and settings observed. The [recording review](../tools/review-recordings.mjs) can be rerun on closed segments to locate the corresponding pictures.

| Situation | Direct observation | Limit or next comparison |
| --- | --- | --- |
| Opening the bag | Gameplay Options showed **Pause While In Loot Bag** enabled. | Measure the clocks for combat, status effects and travel separately while the bag is open. The toggle alone establishes the selected policy. |
| Choosing targets | **Party Target AI** offered **Random**, **Lowest Life** and **Highest Life**. The player temporarily tested Lowest Life. | A tie and a case where Life and Barrier suggest different targets would distinguish plausible rules. Neither rule is established here. |
| ADVANTAGE | At encounter start the party's ability bars were partly filled and the enemies' bars were empty. | This suggests an initiative benefit. Compare the same ability's starting progress and first strike against an ordinary opening. A guaranteed first strike is unproven. |
| Sensing an object | The existing log reported “Party sensed something invisible” twice. No object was visibly identified. | Two messages alone do not establish two distinct objects, a successful reveal or a missed interaction. |
| Dirty Stab | One recorded attack logged **Weak** and **Dizzy** on the same target before its knockout. | Both conditions can be reported on a single attack in this case. Duration, independent chances and the order of resolution remain open. |
| Barrels | The party automatically broke three barrels and received **5 Dr**. | This is the combined reward in the observed event. Individual barrel values are unknown. |
| Small chest | A small chest awarded **2 Dr** and the observed **Thieves Tools** count stayed unchanged. | This example establishes a reward without a visible tool loss. It does not establish the cost of other chests. |
| Repeatable reward | Claiming **300 Dr** moved Hedgehog from **58/50** to **8/50**. | Exactly one requirement of 50 was removed and the eight surplus defeats remained. This verifies overflow carry-forward for this claim. Test 100 or more before inferring how multiple claims settle. |

For ANEMOIA, the useful question is whether a returning player can reconstruct a decision without watching every attack. A research comparison could put the chosen targeting policy beside the last selected enemy, group multiple effects under one cause, and show a progress balance before and after a claim. These are follow-up questions. This study does not attribute those Dragaea systems to the playable Grove.

### Third recording evidence

| Frame | What is visible |
| --- | --- |
| 4,661 | ADVANTAGE and the different starting fills |
| 4,750 → 4,783 | Random highlighted, then Lowest Life highlighted. Pause While In Loot Bag is on. |
| 5,206–5,210 | Two sensing messages in the history, timestamped two seconds apart |
| 5,250 | Apollyon's Dirty Stab dealt 55 to Hedgehog 3. Weak and Dizzy each show +12.9%, with durations of 33.9 s and 5.6 s respectively, followed by knockout. |
| 5,528 → 5,530 | A small chest and a 2 Dr receipt |
| 5,614 → 5,616 | Three barrels and a 5 Dr receipt. Samples around these two events showed utility counts 2, 2, 1, 1, 2. |
| 6,210 → 6,255 | The Hedgehog count drops by exactly 50. The wallet rises from 12,591 to 12,891. Goblin stays at 10/50 and the distance to the next rank stays at 90 RP. |
| 7,048 | A later entry reports a reveal, then three items. No evidence ties these items to either of the earlier sensing entries. |
| 7,569 → 7,876 / 7,880 | Three Confident icons survived a floor change and an ambush. They disappeared after 20.47 and 20.73 real seconds. This interval included a bag inspection and 19 frames at ×4 (7,850–7,868), although the start and finish showed ×2. |
| 8,520 → 8,595 | Leftmost was described as most targeted. Exchanging the first two positions left the party at 1,896 EP. That reading alone cannot demonstrate that later targeting changed. |
| 8,850 | Dirty Stab lists Poison, Weak and Dizzy at 50% each. The earlier application of two effects together does not establish independent rolls. |
| 9,844 → 9,878 | At ×4, unlocking a red chest occupied frames 9,852–9,862. Success occupied 9,863–9,869, followed by 16 Dr at 9,870. The visible tool count fell from two to one across the event. |
| 10,882 → 11,056 / 11,058 | A second shrine interval includes a switch from ×2 to ×4 at 10,935. Weighting the visible intervals by the selected speed gives roughly 39.33 and 39.87 seconds. The tooltip lists 40 seconds. Neither icon visibility nor this calculation identifies the exact expiry tick. |
| 13,624 and 14,580 | Dirty Stab produced Poison with Dizzy, then in a different attack Poison with Weak. Together with 5,250, all three pairs have appeared. Their individual probabilities or independence cannot be established from those three attacks. |

See the [follow-up Figma comparison](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=28-272) for the later samples and the remaining uncertainties.

## What a log entry leaves out

[Shield and Confident](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=29-356) · [Clues and the Goblin record](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=29-409) · [Floor three and withdrawal](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=29-462)

The following Dragaea playtest notes use the game log's clock where shown. Those clock times are distinct from elapsed video time.

- **A clue without an identified object.** The traversal log at frame 11,969 includes “Party sensed something invisible” at 1:14:20 and 1:14:46. The player could not identify a corresponding object or outcome. The earlier three-item reveal is a separate observation. None of the later messages is assigned to it.
- **A block alongside a Barrier change.** At 1:12:13 the Wookin wearing a rare shield showed a shield impact and “(1) Blocked”. Across frames 9,526–9,535 Barrier fell from 19 to 18 while Life held at 29. The log at 9,540 names Hedgehog 3's Punch. This does not establish full damage negation, what the displayed number counts or the ordering of simultaneous effects.
- **One fight won, then a withdrawal.** A floor 3 ADVANTAGE encounter began at frame 11,970. Giant Bee's Double Stab hit Cracker twice for 7 each (12,085). The Bee went down by 12,140. The utility strip changed from 2/2/1/1/2 to 2/1/0/1/2 between 11,929 and 12,170. Blue lost a use and purple reached zero. The visible log obscured the precise trigger times.

The bag had 21 items and 269 Dr before the fight. Two items and 22 Dr appeared at frame 12,195. The exit prompt at 12,210 preceded a settlement of **23 items and 291 Dr** at 12,225, with 31 kills, 597 mastery, zero successes and zero failures. The player chose to leave. These frames separate a battle victory, remaining supplies and a voluntary return. They give no evidence of an automatic retreat or a completed dungeon.

### Scrounge under Confident

| Ability level | Normal logged magnitude (frame) | Logged with Confident (frame) |
| --- | ---: | ---: |
| 5 | 5 (9,571) | 7 (7,884) |
| 6 | 6 (11,520) | 8 (10,165) |

The tooltip promises +40% ability effectiveness. These observed magnitudes are consistent with that description. They do not establish a rounding convention. The magnitudes should not be read as numbers of restored tool uses. In a separate charge transition, a +45 XP cue appeared near Cracker at frame 9,925, one tool use was still shown at 9,929 and two were shown at 9,930. The other four utility counts held steady.

### What can be bounded in the Goblin record

| Sample | Dagger Mastery | Visible detail |
| --- | ---: | --- |
| 14/100 | +2% | EP 445, Life 41, Barrier 1, several other fields unknown |
| 17/100 | +2% | Fewer fields visible than at 24/100 |
| 24/100 | +4% | EP 445, Life 41, Barrier 1, Melee Attack 14, Melee Accuracy 114, Magic Power 9, Magic Accuracy 114 |

The later two samples are frames 2,102 and 10,527 of the third recording. If the defeat count alone drives these changes, the observations bound a change to the interval after 17 and through 24. The mastery bonus and extra fields could have different breakpoints. The data do not identify 20, 24 or any other single threshold.

### Checking a purchase against the receipt

The [shop comparison](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=30-392) follows the same purse through two separate transactions in the third recording.

| Frames | Offered | Visible after the action |
| --- | --- | --- |
| 12,600–12,620 | Plot showing 24/15 materials and 6,000 Dr | Level 1 Hurt Emporium. Purse 13,328 → 7,328 Dr. A new upgrade quote shows 0/25 and 12,000 Dr. |
| 12,690–12,694 | Replace Bronze Axe with Iron Axe +1, requiring Axes level 6. Preview +31 EP for 1,964 Dr. | Buy and Equip. Purse 7,328 → 5,364 Dr. Apollyon 633 → 664 EP. Merchant stock 16 → 15 and owned count 65 → 66. |

Later screens showed 1,966 party EP with a 73.73% estimate at 13,080 and Chop power 33, accuracy 113, delay 3.8 (4) and one Axes XP per use at 13,110. The personal EP change matches the preview. These observations alone cannot isolate the axe's effect on the later numbers.

### When the log and inventory disagree

[Scrounge, CHOP and the Hedgehog remainder in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=32-416)

At the player's reported **1:20:05**, Scrounge showed **+6 to the party**. The player saw blue Restoration at zero with the other displayed utilities full. The strip read **2/0/1/1/2** before and after. Blue remained at zero in the next traversal view. Frames 16,590–16,668 cover the sequence, including an icon flash and a separate +45 cue at 16,599. The log was closed in that frame. The tooltip at 16,640 describes one use restored to a random utility below maximum, power 6 and 24.3 s.

This is an **unresolved discrepancy**. The positive magnitude and the strip measure different things. The recording cannot establish a zero-use exclusion, an immediate re-use, a display delay or a bug. A useful future comparison would keep the same depleted slot visible through Scrounge both in combat and over a loot receipt, checking for a separate consumption message.

At frames 16,230, 16,236 and 16,246, the **CHOP** hover showed Power 34, Accuracy 114 and **52.6% against Goblin (1)**. Treat this as a single target preview. It is separate from the party estimate above and the Club example.

At frames 17,153–17,154, choosing **Claim 1 Repeatable** raised the purse from 5,594 to 5,894 Dr. The player identified the 50-kill Hedgehog objective. The next readable board at 17,176 showed Hedgehog **29/50**, Goblin 24/50 and the same 90 RP remaining. The board was blank immediately before the click. A starting count of 79/50 would be consistent with the earlier carry-forward example, but it was never read here.

### A new ability and a later Plain Caves return

The [Guild House comparison](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=33-440) follows Wookin's equipment screen. The level 2 upgrade offered four roster spaces and Abilities. The purse fell from 6,394 to 1,394 Dr. At 17,591, Club and Big Swing showed 36 and 51 EP, with three slots locked at 10, 20 and 30. Bonk required level 10 in Clubs and the character showed 13. Swapping Big Swing for Bonk at 17,712 changed Wookin's EP from 712 to 700. The later Double Slice hover was a preview. An intervening swap cannot by itself explain the subsequent 1,994 party EP and 74.78% estimate.

The playtester reported these outcomes on [one later visit to the caves](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=36-488).

| Moment | Observation | What it leaves open |
| --- | --- | --- |
| Three locked chests | Two sensing and reveal sequences showed locked red and gold chests. Both automatic attempts failed and the party moved on. A separate visible chest also failed. | Three failures cannot estimate the odds of opening a chest. The earlier sensing-only entries still have no identified outcome. |
| Floor 2 | Two fights showed Wookin's Bonk, Dizzy +7.0% for 5.4 seconds, then knockout. At 19,322 Bonk dealt 38 to Goblin 3. A subsequent Club for 34 finished it by 19,335. At 19,440 Bonk dealt 41 to Goblin 1 and the KO followed directly. | Two logged hits cannot establish a proc rate. They have different finishing blows. |
| Scrounge | Thieves Tools went from one use to two once and blue Restoration went from one to two twice around Scrounge. | These are replenishments from a nonzero balance. They leave the earlier empty-blue case unresolved. |
| Floor 3 | The player reported heavy Bee hits and withdrew between encounters with **23 items and 333 Dr**. | This is a separate settlement from the earlier **23 items and 291 Dr**. A matching item count does not identify a run. |

**Where the recording narrows that account.** Two foreground reveal, lock and failure sequences appear at 18,104–18,123 and 18,243–18,257. A visible chest remains in the distance during the second one, then another lock and failure appear at 18,289–18,296. The readable history has reveals at 1:21:45 and 1:21:54 and a sensing entry at 1:21:49. It cannot pair a sensing line with each chest. A further failure at 18,733 precedes a tool decrement at 18,758. Keep this separate from the three reported failures.

A further Bonk with 41, Dizzy +7.0% for 5.4 seconds and a KO is against a **floor 3 Bee** at 20,667. Tools change from one to two at 19,293–19,294. The blue count is one at 19,426 and next visible at two by 19,456. Clearer blue changes from one to two occur at 20,199–20,200 and 20,791–20,792. A change across an obscured interval cannot isolate the action that produced it.

After the Bees there is another Goblin and Hedgehog fight at 20,754. Traversal is visible by 20,823, the keep-all choice at 20,856 and the return at 20,920. The receipt shows 23 items, 333 Dr, 36 kills, 626 mastery, 03:20 and zero successes and failures.

### Plain Caves level 13 · Mimic and shrine

[Chest and Mimic encounter](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=37-512) · [Confident and the return to town](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=37-567)

The player supplied 21:25 and 21:26 times. Corresponding game log readings show 1:25 and 1:26 PM. Neither is elapsed video time. The third recording shows Plain Caves level 13, 2,047/2,000 EP and a 76.76% estimate at 21,436.

- **21:25:35–21:25:38.** A sensing entry preceded a chest, then a Mimic ambush. The sequence leaves the relationship between sensing and the chest unknown. Its portrait showed **Defeated 0/100** and question marks. Double Slice, Drain, Blitz+ and party-wide Spin Smash+ were visible. The observer never saw Spin Smash+ fire.
- **End of the fight.** Wookin's Bonk showed 44, Dizzy +7.5% for 5.4 seconds and a knockout. Loot showed one item and 5 Dr. The displayed effect and the KO do not demonstrate that Dizzy caused the defeat.
- **21:26:31.** The shrine log listed Confident +100% for 40 seconds on each member. Cracker's tooltip described +40% to all abilities' effectiveness and showed 33 seconds. The meaning of the two percentages is unresolved.

| Reading | Before | During Confident | After |
| --- | --- | --- | --- |
| Scrounge displayed per ally | +8 | +11 | +8 |
| Bonk panel, Power / Accuracy / Delay | No matched reading | 41 / 112 / 8.4 | 41 / 112 / 8.4 |

An unchanged ability panel cannot establish whether the resolved attack changed. These observations also give no rounding rule. After a Restoration use, blue reached zero. A later Scrounge displayed +8 while blue still showed zero. This second discrepancy still cannot establish a zero-use exclusion or a defect.

Following a Hedgehog ambush with blue exhausted, the player withdrew safely. The result showed **284 mastery, 18 monsters, 11 items, 161 Dr and 1:43**, with Plain Caves moving from level 13 to 14. Keep the level change, safe return and prior utility use as separate observations.

| Third recording frames | Evidence and limits |
| --- | --- |
| 21,580 / 21,599 / 21,620 | Chest, then Mimic ambush. The log shows sensing at 1:25:35 PM and the first recorded Punch at 1:25:38 PM. The second timestamp anchors an attack. The exact transformation instant is unverified. |
| 21,635–21,673 | The sparse portrait and ability hovers. The Spin Smash+ description references two hits against the party. A hover is insufficient to count any actual hits. |
| 21,736 / 21,775 | Bonk, Dizzy and KO, then the loot panel. The image reads **5 Dr**, despite an earlier study annotation of 8. No source annotation was overwritten. |
| 22,410 / 22,444 / 22,460 | The history shows Scrounge 8 at 1:26:26 PM and the shrine log five seconds later. The tooltip shows 33 then 31 seconds remaining. |
| 22,500 / 22,599 / 22,770 | Bonk panel with status icons, Scrounge +11, then the same panel without those icons. The Goblin sample at 22,668 shows 47/100 and +8% mastery. It still does not locate the breakpoint. |
| 22,825–22,874 | A cyan number appears near Cracker. Afterward Scrounge shows +8 at 22,852, with blue reading zero there and again at 22,874. The player attributed the earlier expenditure to Restoration. |
| 22,905–22,995 | A half-loss warning near the ambush, Hedgehogs, a full-retention prompt over victory, then the receipt at level 14. This return adds no success or failure. The purse reads 2,888 Dr. |

### A Mimic survives the first Bonk

[A second Mimic and the Dizzy icon in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=38-560)

On level 14, floor 1, a visible chest at 23,465 became a Mimic by 23,495. No corresponding sensing line was visible. This does not prove whether sensing happened. At 23,569 Bonk dealt 41 and the log listed Dizzy +7.5% for 5.4 seconds. This time the target survived. Its icon stayed visible from 23,569 through 23,610 inclusive, 42 frames or 2.8 seconds of playback at ×2. A nominal 5.6 seconds after scaling is close to the displayed duration. It does not measure exactly how long the enemy was prevented from acting.

At 23,611 the portrait showed the Mimic name, 1/100, +0 melee and unknown fields. The earlier sample at 0/100 used question marks. The log shows Double Slice, Drain and Punch, then a second Bonk for 41 at 23,632 followed by Dizzy and a knockout. The receipt at 23,649 lists one item and 16 Dr. These two Mimic payouts give no distribution or fixed reward rule.

### Level 14 · The number over a portrait and the amount gained

[Basin and first refill](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=39-584) · [Hedgehogs, second lock and withdrawal](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=39-639)

At the basin around the player's 21:28:45, compare the resources before and after the flash at 24,401. Each pair below is **Barrier / Life**. Only the differences in the last column follow from the resource readings.

| Member | Before | After | Floating numbers reported | Net increase |
| --- | ---: | ---: | ---: | ---: |
| Wookin | 14 / 37 | 22 / 37 | +11 / +18 | +8 / 0 |
| Apollyon | 17 / 13 | 19 / 13 | +10 / +6 | +2 / 0 |
| Cracker | 17 / 15 | 17 / 15 | +8 / +7 | 0 / 0 |

The last magenta digit over Cracker looks more like an **8** in the enlarged recording but overlaps the name. Preserve both readings. All three displayed members ended full. These changes are consistent with a cap, without identifying the formula that generated any label. In particular, no Life total increased.

| Reported time | Evidence from the third recording | Interpretation |
| --- | --- | --- |
| 21:28:39 | Tools show two at 24,300. A lock failure is visible at 24,330, four loot items still held, then one tool at 24,360. | A failed attempt and a consumed use coincide without an immediate loot increase. |
| 21:28:49–52 | At 24,465 Scrounge displayed +8 per member while tools still read one. At 24,495 tools returned to two **on the frame the bag changed from four items to seven**, with a three-item and 20 Dr receipt. | A delayed refill is possible. The simultaneous receipt prevents attributing it to one cause. |
| 21:29:36–41 | Two Hedgehogs ambushed the party at 25,205. Misses and blocks preceded Dirty Stab for 42, Dizzy for six seconds and KO. Chop then logged 35 and KO. | The player read +10.9%. The enlarged log at 25,241 reads **+19.9%**. This single encounter cannot estimate hit, block or status rates. |
| 21:30:16 | Two tools at 25,662, lock at 25,775, failure at 25,799, one use and three skill XP animations by 25,806. | XP animations can be visible after failure. They do not establish a successful unlock or the exact amount credited. |
| Later | Scrounge displayed +8 at 25,864. At 25,875 tools returned to two as the ore receipt added two materials, taking the count from 17 to 19. | This second example also mixes the possible refill with a pickup. |
| Withdrawal | Blue read zero through the victory at 26,247 and one at 26,248 alongside 17 Dr. The keep-all choice appeared at 26,250. The 26,280 receipt showed **27 monsters, 20 items, 209 Dr, 470 mastery and 3:10**. | The supply had been exhausted earlier. Its count had changed before withdrawal. There is no demonstrated cause for that change. |

### A later level 14 visit · Treasure Floor

[Treasure Floor observations and uncertainty in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=40-632)

The player reported a separate trip launched at Plain Caves level 14. **Floor 2** carried the **TREASURE FLOOR** label. During the player's observation the bag count rose from **9 to 25** as the party passed sets of three barrels, plants and chests. No fight was observed on that floor in this visit. This does not imply all treasure floors are free of enemies.

**Fourth recording, with its own frame numbering.** At frame 0, the party was already on floor 1 at cave level 14, with five items. The cave level read **15** by frame 576. A failed lock at 630 belongs to floor 1. On floor 2 the first reading was **8** at frame 810. A barrel receipt of one item and 24 Dr brought it to **9** by 880. The player counted a gain of 16 from that point. Measuring from the earlier banner gives 17.

| Observed state | What remains open |
| --- | --- |
| One reveal banner exposed a red and gold locked chest. The unlock attempt failed. | A reveal can precede a failed interaction. This one sequence cannot establish a reward guarantee. |
| A different reveal exposed three barrels. The receipt showed one item and 9 Dr. | The receipt is for the set. No individual barrel value was observed. |
| Another reveal exposed a plant node. The receipt showed three leaf-like items. | The shapes alone cannot establish an exact material name or drop table. |
| Both reported locked chest failures took Thieves Tools from two to one. Skill XP indicators appeared after each. | The skill icons were unlabelled. Their names, exact XP amounts and relationship to failure are unresolved. |
| The player saw Scrounge +9 followed by tools going from one use to two on several occasions without another chest in between. | The sequence supports replenishment from a nonzero count. The delay and any competing causes remain open. It does not resolve the empty-blue cases. |
| One visible tan and grey chest paid 6 Dr directly. | That appearance cannot predict the contents of other chests. |
| The exit showed Barrier / Life of 22 / 37 for Wookin, 21 / 15 for Apollyon and 19 / 17 for Cracker. The displayed utility counts were 2/2/1/1/2. | These are end-of-floor readings. Without matched entry values, they cannot establish how much was spent, recovered or prevented during travel. |

The first floor 2 locked chest showed two tools at 1,290, a lock at 1,305 and a failure at 1,334. One use and XP indicators were visible at 1,405. At 1,708 another red locked chest was visible under a reveal banner. An unlock failure followed at 1,740, with one use visible at 1,762.

| Sample with +9 visible | Last frame showing one use | First frame showing two uses | Interval from the +9 sample at 15 fps |
| ---: | ---: | ---: | ---: |
| 1,092 | 1,108 | 1,109 | 17 frames, about 1.13 s |
| 1,530 | 1,546 | 1,547 | 17 frames, about 1.13 s |
| 1,817 | 1,836 | 1,837 | 20 frames, about 1.33 s |

No chest was observed between each sampled +9 and the next reading of two tools. The first example predates both floor 2 lock failures. These are intervals from visible samples. The action's underlying activation time and any hidden use changes are unknown.

At 1,868–1,881, the later barrel reveal yielded one item and 9 Dr. The plant at 2,012–2,018 yielded three leaf shapes. The visible chest at 2,115–2,126 yielded 6 Dr. The exit readings held at the two paused samples, 2,250 and 2,535. Floor 3 is visible by 2,605. The subsequent Giant Bee belongs to the next floor.

### The first recorded Wurm victory

[Wurm fight and dungeon result](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=41-656) · [Exit warnings, hunt payment and E+ promotion](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=41-711)

These frame numbers continue in the fourth recording. The earlier Wurm quest counter and this enemy's bestiary are separate displays. A counter of **0/1** in a quest log and **0/100** on a portrait have different denominators and cannot prove the state of the other record.

| Frames | What the player could see | Limit |
| --- | --- | --- |
| 6,167–6,299 | A red skull was visible while paused, followed by the approach and a DEVASTATING encounter banner. The party faced one Wurm, with a purple chest in view and 39 items in the bag. | One telegraph does not establish a rule for every skull or the safety of leaving during the approach. |
| 6,345–6,389 | The Wurm card showed 0/100 and hidden details. Bonk showed power 24, accuracy 127, delay 8.8 seconds. Punch showed 22, 141 and 2 seconds. | These are move previews. Neither damage nor hit chance can be derived directly. |
| 6,576–7,609 | Apollyon's Barrier/Life went from 0/13 to 10/13 to 0/11. Later, level 8 was visible at 0/15, then 0/17 and 21/17 as the Wurm remained alive. Red still showed two uses at 7,290 and first showed one at 7,502. | These changes overlap level, combat and recovery events. Their causes cannot be separated by reading the bars alone. |
| 7,728 and the history at 7,989 | All three survived a prolonged battle with repeated misses. The history shows Wurm Bonk with “(1) Blocked”, then Apollyon's Dirty Stab for 64, Poison for 12.7 seconds, Weak for 19 seconds and a knockout. | The KO does not reveal how long either condition would have lasted on a surviving enemy. No hit rate follows from this fight. |
| 7,735–7,806 | First 10 Dr, then a purple chest and a separate receipt for 10 items and 208 Dr. Bag 39 → 49. | Keep the encounter reward, chest and overall dungeon settlement separate. |
| 7,961 | **One success, zero failures, 930 mastery, 38 monsters, 49 items, 795 Dr, 00:10:04.** The wallet showed 3,892 Dr and the cave was level 15. | It started at level 14 and already displayed level 15 before the Wurm. The settlement alone cannot attribute the level change to the kill. |

**The cost of leaving.** The player reports that Dragaea's combat dialog warned of losing half of the items and Dr obtained during the trip if the party left prematurely or was wiped out. The between-fight dialog offered full retention. The clearest comparison is in **visit three** at 3,215 and 3,308. The Wurm encounter in **visit four** ended in success. No deduction was exercised in that fight. ANEMOIA's manual escape remains penalty-free.

The same half-loss wording appeared in the fourth recording at 10,364–10,390 during a later Giant Bat ambush. The player closed the warning. Victory was visible at 10,485. A separate between-fight prompt at 12,704–12,716 offered full retention. The castle settlement at 12,735 showed zero successes, zero failures, 86 mastery, five kills, two items, 70 Dr and 3:27. This corroborates both prompt variants without testing a deduction.

**Town reward.** The Wurm hunt showed **2,000 Dr and 100 RP**. Guild rank advanced **E → E+**, with **five guild upgrade points** and **E+ quests** available. The wallet change matches the hunt's quoted price. The RP reading is the posted reward. It is separate from the remaining points shown for the next rank. This visit cannot establish that every hunt grants a promotion or that every promotion has the same benefits.

| Fourth recording | Evidence |
| --- | --- |
| 8,147 / 8,189 | The map shows Sanguir Castle at level 0 and 5,000 EP. The later Squeakin panel lists Pack Mentality reducing party ability delays by 4% and Sampler giving a 25% chance on a critical hit to use a random equipped utility without spending a use. These are descriptions of passive abilities, separate from active Scrounge. No observed refill is assigned to them. |
| 8,868–8,871 | At rank E with 90 RP remaining, two repeatables were available. The bulk claim changed the wallet from 3,892 to 4,992 Dr before the hunt claim. |
| 8,883–8,897 | Wurm 1/1 displayed 2,000 Dr and 100 RP. Four Headed Wurm remained a separate 0/1 objective. The purse rose from 4,992 to 6,992 Dr across 8,889–8,890. A completion stamp followed. |
| 8,893–8,984 | E+ showed 390 RP remaining. The promotion notice at 8,911 named five guild upgrade points and access to E+ quests. The E+ board was visible at 8,984. |

**Two later tooltips worth comparing.** At frame 13,081 the Woolkin card lists Resilient as a 10% chance to take one damage instead of the full amount. This offers another explanation to test for small hits. The earlier “(1) Blocked” text does not identify a Resilient activation. At 13,230 Dirty Stab describes “either” Poison, Weak or Dizzy with 50% each. Earlier logs showed every pair of these conditions together at least once. The description alone cannot resolve the chance model.

### Same opponent, different return timing

[Second Wurm comparison and castle prompts in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=46-704)

Another Plain Caves fight in the fourth recording provides a comparison. The Wurm portrait now showed 1/100 around 19,221. A 62 appeared at 20,198, victory at 20,199 and a 10 Dr receipt at 20,214. With that receipt still visible, the player opened and accepted a keep-all prompt at 20,232–20,243. The party returned at 20,244. No separate purple chest receipt appeared before this return.

| Visible result | First Wurm, frame 7,961 | Later Wurm, frame 20,249 |
| --- | ---: | ---: |
| Encounter victory | Yes | Yes |
| Wurm payment | 10 Dr | 10 Dr |
| Separate chest payment seen | 10 items and 208 Dr | None before leaving |
| Dungeon successes / failures | 1 / 0 | 0 / 0 |
| Mastery / monsters | 930 / 38 | 716 / 34 |
| Items / Dr | 49 / 795 | 32 / 408 |
| Reported duration | 00:10:04 | 00:07:49 |

The second return was headed “Dungeon Complete” and showed Plain Caves level 16 and a purse of 9,670 Dr. Its counters recorded neither success nor failure. The two runs differed in more than exit timing. The observed difference does not establish that a chest is required, that an awarded item was taken away, or that the later chest would have matched the first one. A useful return screen would state separately whether the enemy fell, whether the journey counted and what was actually received.

### Last bestiary checks in visit four

The later Wurm result raises a practical question for the interface. Can a returning player tell which progress they kept? On the next encounter the portrait showed two defeats even though the previous dungeon summary showed no successful clear. Those displays answer different questions.

| Frame in visit four | Visible state | What remains open |
| --- | --- | --- |
| 2,670 and 26,469–26,471 | Giant Bee went from 6/100 with +0 Agility and hidden attributes to 16/100 with +1 Agility for the guild, Expedition Power 533, maximum Life 68 and maximum Barrier 1. | The first count where each field or bonus appeared is unknown. |
| 26,582 | Goblin at 86/100 showed +16% Dagger Mastery for all guild members. It displayed Expedition Power 445, level 2, maximum Life 41, maximum Barrier 1, melee attack 14, melee accuracy 114, Agility 118, physical defense 16 and magical defense 13. Fields through Reflect were readable. | The earlier 17/100 and 24/100 snapshots and this one cannot establish the formula or the next milestone. |
| 26,940–26,999 | Another DEVASTATING encounter began. At 26,979 and on the final frame, Wurm showed 2/100 defeated, +0 Maximum Life for the guild and hidden statistics. | The recording ends during this third encounter. Its result, the next reveal and the exact instant that a defeat is credited remain unknown. |

## What the prototype can test now

[ANEMOIA route comparison in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=29-517)

An initial comparison in the ANEMOIA simulator held the cup for a gift and ran one trip per configuration. All 216 combinations of eight places, three leaders and nine lens ranks were tried once for each trail with no prior family bonus. Auto cleared 180, Spring cleared 184 and Lantern cleared 190. These are deterministic outcomes for an equally weighted grid of starting conditions. They do not estimate the win rate among players.

In this grid Lantern rescued all ten cases in which switching trails changed defeat to victory. Spring also rescued four of the ten, with no unique rescue. Test whether players see a reason to choose the spring when they can see the coming threat. Compare the concrete heal, the guard remaining at the first enemy strike and who survives. Before changing the values, test whether having a choice is enjoyable even when the automated party would win.

Two examples make the next playtest concrete. With Venn leading at rank zero, Salt walker exhausted the party on Auto and Spring. Both retained two finds worth 30 brass. Lantern finished with Nella at 60 HP and 75 brass earned. In a different trial, Copper with a rank-eight lens cleared Bristleback in 11.4 simulated seconds. A single run then ends before the 12.5-second seal, leaving no gift. Repeating the route permits all three ripples. Check whether a faster team should be able to stay for the final ripple without committing to another fight.

### What happens if the player looks away?

[Escape checks and recent-event duration in Figma](https://www.figma.com/design/wuGJQZbMg5H62gSPBNIYc4/ANEMOIA?node-id=34-464)

The [presence test](../web/tools/expedition/presence.mjs) compared two exits at **each live simulation tick** in 648 trips. It varied the destination, leader, lens rank and first trail with the three-run limit, 43 starting brass, an unused cup and no previous wins. One copy left immediately. Another held for 240 simulated ticks before leaving. Both returned and claimed once. All 5,662,580 checks across 2,831,290 active ticks preserved prior progress, new clears, earned finds and brass. The original party continued without interruptions. A full nine-find bag ends the trip automatically and therefore has no active exit tick. This test cannot measure button reachability, save failures or human response times.

| Measured span | Cases | Fastest to slowest at ×1 | Fastest to slowest at ×4 |
| --- | ---: | ---: | ---: |
| Start to first guardian on Auto, when route selection locks | 216 | 6.62–24.43 s | 1.65–6.11 s |
| Spring outcome among the three recent events | 216 | 1.37–2.45 s | 0.34–0.61 s |
| Lantern outcome among the three recent events | 216 | 1.37–2.45 s | 0.34–0.61 s |

These spans convert ticks at 60 per simulated second. In the fastest case, someone who looks away for half a second can miss the outcome even though the recent events panel remains visible. A useful follow-up would keep a separate summary of the last trail's actual benefit visible throughout the fight. Ask returning players who received aid and how much, then compare their answers with the simulation. No player study has measured recall yet.

**What a player might miss.** During the first visit, three later victories lasted 15 frames each and loot stayed up for 30 frames at 15 fps. One message could be covered by an information panel. During the next visit a short shrine message left three status icons visible. The recording shows screen changes, not whether the player noticed them.

## ANEMOIA design decisions to test

1. Let the party complete a route by default. A player who opens the notes or looks away should never have to dismiss a choice to keep moving.
2. Offer a fork before the guardian. A present player can choose a spring to restore missing health or a lantern for guard. Both options resolve at a known point. Explain the expected effect before commitment and the actual change afterwards.
3. Keep **Escape** accessible while the party is moving or held. Preserve already earned finds, pending brass and family progress. Clearly distinguish a return from a guardian victory. Let the player collect on their own time.
4. Keep three recent events visible, including through the journal. Retain the last claimed result with its place and reason. Test if the player can explain a tactical effect after a distraction at ×4.
5. Show exactly which encounter count reveals a behavior and which unlocks a bonus. Trial milestones are **1** for scout targeting, **3** for the guardian tactic and **6** for two extra damage against that family. Counts refer to encounters won in that family. They are ANEMOIA tuning values.

The potion, Scrounge, monster and quest examples belong to the reference game. No claim is made that those specific systems exist in ANEMOIA. See the [playtest guide](expedition.md) for mechanics under test and omissions.
