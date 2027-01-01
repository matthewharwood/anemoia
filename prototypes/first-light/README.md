# ANEMOIA · First Light

A playable Windows chapter. You start alone as a Warrior. There’s light in the window of a house that hasn’t been built. Follow the light through Lantern Wood, build the house and find out who saw it. Bring something spare back to the water.

[Sela’s material lookbook](lookbook/index.html) pairs the rain-drake costume with twenty studies of texture and form. It works locally. The private photographs stay outside the build, and the captions and source links work without them.

## Play

The dated playtest notes describe earlier builds. Their links to local evidence, recordings and packaged builds require the original review files. A fresh checkout includes the chapter, its assets and automated tests.

**From a portable build** extract the whole ZIP to a writable folder and open **FirstLight.exe**. Leave the adjacent `content` and `assets` folders in place. Read [Read first.txt](Read%20first.txt) for a one-page guide.

**From the repository** open `prototypes\first-light\Play.cmd`, or run the following in PowerShell from the repository root. Use the same Rust toolchain, MSVC build tools and graphics driver as the native campaign. The first build compiles Bevy. Once compiled the game runs locally without private media, generators or online services.

```powershell
Set-Location prototypes\first-light
cargo run --release --locked
```

`Play.cmd` builds the locked release into this prototype’s own target directory and then opens it. The native executable for a source build is `.\target\release\first-light.exe`. Use that path in place of `.\FirstLight.exe` in the portable examples below.

**Display.** The resizable window starts at 1440 × 900. Maximize it or use `--size 3440x1440` for the ultrawide layout. A shared conversation sits between the two speakers. Party sheets and the route viewer expand into the extra width. Windows play uses Bevy’s 3D camera with a final copy to the game window. This avoids the long presentation stalls measured on the test desktop. The window targets 60 updates per second while focused and refreshes less often in the background. A capable graphics driver is still required. If you prefer Bevy’s standard swapchain, launch with `--direct`. Compare `.\FirstLight.exe --timing` and `.\FirstLight.exe --direct --timing` on your machine. Both close the preview after a short sample without saving.

**Choose a journey.** New Game (**N**) starts a separate numbered `saves\dawn-0001-visit.ron` or the next unused number. Continue (**E**) appears below New Game only for a readable journey. The newest readable visit is first. Use **Z / X** or **LB / RB** to browse them. Opening and closing the title writes nothing. When moving builds, copy your existing files into the new `saves` folder without replacing anything. Continuing a `grove-`, `wood-` or `light-` file imports into a new numbered journey. The older file is never saved over. Unreadable files stay in place and cannot be selected for play. A visit saved during the older three-fight walk can finish it. New trips from the stair use the growing forest. Use `.\FirstLight.exe --profile second` to separate another group of journeys. Avoid opening the same numbered journey in two windows.

**Autosaving.** Each save contains the current card and entry, progress, people, party, gear, running activities, return records and random streams. Reopening puts your feet back at the saved card’s entrance. Camera pose and open menus are temporary. Close with **F1 → Save and close** or the window close button. Pending family arrivals and construction crews use the wall clock. A return waiting on the pond bank stays there until you pick it up. Climbing, practice and conversation only run while the game is running.

## Play with a controller

Xbox button names refer to positions on a standard gamepad. Touch a stick or button to switch prompts. Move the mouse or press a key to switch back.

| Situation | Gamepad |
| --- | --- |
| In town | Left stick walks. Hold RT or the left stick button to run. Right stick looks. A interacts or starts the guided walk. D-pad or right stick click brings up the hand. B puts it away or cancels a walk. |
| Menus | D-pad moves between targets. Left stick steers the hand. The right stick scrolls lists and records where available, otherwise it also steers. Hold the left stick button for precision. LT and RT switch sections. LB and RB turn pages. Press A to select, hold A to drag and release over a destination. B backs out. Start opens controls. |
| Wishing pond | RT throws and LT drops. Aim over the pond to throw with A. Use A to collect a return or recover a miss. B goes back. |
| At home | Y opens the city. A on the dialogue or LB reveals the line. Press again to advance. Use X to recruit when offered or to toggle Auto where shown. X on a formation card begins a move. |
| On the stair | D-pad left, up and right choose a path while the fork is open. A jumps at the branch. X catches. LT follows the light or gathers. RB strikes or continues. RT parries. LB primes Flash. Y changes speed. Start pauses or resumes. View opens the field guide. B reviews retreat and a separate confirmation keeps the pack. |
| Report | LT and RT switch between Kept and Lost. A on Battle log opens the log. B there goes back to the report. B on the report reviews returning and B again keeps reading. A on Return goes home and stops any repeat. |
| Equipment | LB and RB cycle the wearers and LT and RT switch bag categories. A on a spare selects it. Choose a finger for a ring, then confirm. You can also hold A and drag the piece onto its slot. |

## Lantern Wood

The small sun or moon shows your computer’s local time. Day runs from 6 AM up to 6 PM. This clock keeps its own time at every battle speed. Enemy appearances are independent of it.

At any fork you can press **Space** or controller **Start** to read the signs at your own pace. The rock and leaf icons show which materials the party will gather. Choose a direction to keep walking or resume the countdown to let Auto choose.

The party turns to the deposit or plant and works it in three strokes. Gathering runs on its own. Tap **E** or **LT** once per gold beat for a chance at more. There is no tool to buy. At a fallen branch, **E** or **A** jumps for one extra brass. On straight outdoor paths, watch the lead runner spin off the trunk. Wait and the party gets past it safely. Light the lantern on gold to give each standing traveller up to **8 Guard**. Guard absorbs damage before HP, up to 60 per traveller. Check the actual gain under each portrait. The progress bar waits on the encounter pip while you fight. Each enemy has its own health and attack turn. A hit can finish one opponent. Extra damage never jumps to another. Catch the last opponent while it’s weak. A whole encounter still pays one reward. Check the route map to retrace the wooded foothills and the tower. Highlight a symbol in the key to find matching stops.

**Window roads** open on the next climb after you return from floor two or higher. Over 36 streets, the wood brings back pieces of a town reflected in the pond. Read the line at a fork. The three directions each have a response and a benefit for that clearing. You can leave it to Auto, or use **H**, **Space**, controller **Start**, or **Pause to read** on the fork. Picking a path from that paused screen continues the walk. The optional goal changes every three crossings. Meet it to earn an extra benefit for the current encounter. When nobody has enough MP to cast, the fork offers a different benefit in place of one that needs a special. You can see the exact effect before choosing.

Clear a fight or catch its resident to save that answer. A return or a defeat before the clear lets you try that crossing again. To read earlier answers and see the landmarks, open **Field guide → Journal → Window roads**. Use the triggers to browse streets. The wood still climbs after the last story. Familiar visitors can return for capture and mastery.

## First visit

1. **The Meadow.** Wait for the window in the water. Press **E**, click its glint, or walk there. A fork stays open for 4½ real seconds at every speed. Choose **1 / 2 / 3** or **← / ↑ / →** for left, straight or right, or let Auto turn. The first and third paths stop for supplies. Ore lies to the left, mint to the right and both along the straight way. Watch for the ore, mint and branch symbols. **E** acts on the marked beat. The next floor opens after three victories. Press the report with the mouse or **A** to hold it open, even after releasing. **Space** pauses or resumes and **E** continues. With no input, the party carries on until it falls. There’s no bag limit. On return, inspect the haul, press **P** for performance, **M** for your route or **L** for the log.
2. **A house for the light.** Clear the first floor. Even if you fall on the next one, you have **3 wood and 2 stone**. Press **E** on the report to return to the meadow. Walk into the gold light by the pond or use **E** again to follow it. Check the exact costs before building. Keep your brass and wax for the workshops. If you left the forest early, go back for the missing materials.
3. **Make a wish.** Step into the light at the shore or press **P** outdoors at home. The basket starts with one piece of junk. Check **Throw** and **Drop** before you act. At the edge, a throw can bounce into the water while a drop stays on grass. Click to throw or right-click to drop at your pointer. **E** throws and **D** drops at the moving diamond. Collect the return with **E** or a click. A dry miss pays no brass and spends no wish. Pick up the same items and try again. See the table below for shortcuts and what stays safe.
4. **Bring both travellers home.** After building, return to Lantern Wood. Win the first fight to clear a path for the two travellers. Come home by retreating or continue climbing. If you leave before winning, try again. Older visits with a populated house keep the people already there. Look inside by the fire for Nella, a Cleric. Venn, a Knight, waits outside with her map. Use **E** to approach, **H** to meet the other traveller when offered, or **Tab → People**. Ask what brought them here. Press **Enter** to finish the current line, then again to advance. See how they react to your replies. **R** invites one companion at 2 trust. Clear floor one with her. If you took Venn, bring the blue flame to Nella. If you took Nella, bring the missing turn to Venn. **N** and **V** walk you to them in the yard. Each has her own trust and a different reason to come along. Listen to the traveller who stayed behind before asking her to join.
5. **Prepare a party.** Open **Tab → Party**. Drag between the six spaces, or choose a card and use **G** to move it. **F** swaps with the leader, **B** changes reserve status and **E** opens that person’s equipment. The first living fighter usually takes the hit. Select a card and choose **X** for a two-sided comparison. In Equipment, choose the wearer. Drag to Hand, Head, Coat, Boots or either ring slot, or select a spare and confirm. **F / G** previews which ring to replace. An old piece returns to the shared bag. Equip the reed wrap on your front fighter. **T** on the Party screen opens expeditions. Inspect the route at the lantern. Use **L** at home to walk to a building plot. The workbench lists recipes by workshop and shows materials. Build the glassworks, equip the viewing glass on Nella and visit the Orrery twice. Follow the fern path and star bridge. Watch what changes on the dial.
6. **Grow Lantern Ward.** After proving the path, check the Copper field plot. If you need brass, the pond can fund the difference. Build the tinker’s house, then win a fight in Lantern Wood and return to bring Sela home. A new resident and a recruit are separate milestones. One crew handles longer builds. The apiary and orchard send goods on trips with a victory. The weavery, herbary and stable strengthen future parties.
7. **Climb further.** At the market, watch for the snare prompt. A catch travels in your pack until the run ends. Compare a retreat before the cistern with an unattended return. **J → H** opens past returns. Use the workbench to cut a second rim. The field case lets you fit a creature to a tool. Flash can help against the tortoise.
8. **Between visits.** Talk again, give a keepsake, plan a date or build a bedroom. A recruited adult resident at maximum trust can discuss a family. An arrival takes ten real minutes and the companion can still climb. Welcome the new arrival, open the growth table and practise their class. Mastery lets you switch deliberately. One route starts with the Warrior and Nella, then uses the Bard with Venn. Follow the sluice to the Flooded School when ready.

## What to do with loot

| Find | Use |
| --- | --- |
| Junk · Window pebble, chime chip, bent key | In water, each pebble earns at least 3 brass, each chip 2 and each key 4. Landing on the lit window adds 1 per piece. |
| Equipment · Reed wrap | Grants 3 Defense. Pierce bypasses up to 2 Defense. At least 1 damage gets through Defense before Guard applies. After building, check second clearings for more gear. |
| Material · Lantern mint | Press 4 into Fern polish at the glassworks. Select mint in the bag to review that recipe once the workshop is open. |
| Ores · Iron ore | Forge a Rain blade or Keeper’s cuff, or cut a second rim. The pond never takes ore. |
| Building · Wood and stone | Raise the house. The pond accepts only junk. |
| Brass, wax and keepsakes | Build, craft or give. The entire stack stays safe at the pond. |

The report starts with Kept. Each badge shows the quantity kept or lost on the selected tab. Select a tile to compare At home, Found, Lost, Kept and Bag now. In the bag itself the small circle shows the current count. The bag tabs separate junk, equipment, ore, building supplies and other finds. Stored counts can change after a trip as you craft and equip things.

The first victory on every route packs two each of the pebble, wrap and ore. Even a half return keeps one of each. Subsequent clearings have their own rewards. At the pond each piece that reaches the water counts as one wish. Silver adds 2 brass. Gold adds 5 brass and brings a favourite item only when a resident is eligible. Check the base odds and the countdown before you toss. If the basket guarantees any Gold draws, the pond shows how many. The basket leaves the bag at launch. An accepted offering fixes its payout immediately. Collecting the pile adds it to your bag exactly once. If you leave or close the game, return to the shore to finish the pickup.

## Controls

| Where | Action |
| --- | --- |
| Throughout | Click a visible command or use its printed key. **I** or the purse opens the shared bag. During a trip this holds play and keeps trail finds distinct. In a menu use the arrows or Tab to move focus and Enter to select. Esc goes back. F1 opens controls. |
| Town | WASD moves, left Shift runs, arrows or right-drag look. E interacts or walks to the highlighted destination. Moving or pressing Esc cancels a guided walk. P stops automatic replies if they are running. H at rest opens the most recent battle log. |
| After the house | Tab opens the city menu. L shows the city plots and their building sites. T opens expeditions at home or streets elsewhere. M opens the visit map. J opens the field guide. J, M, B and H switch between the journal, map, bestiary and expeditions. Each clear or catch adds a mastery step up to six. The guide holds combat and preserves an existing pause. |
| Pond | P from the yard, city menu or storage. U selects one piece, Z and X adjust the count, number keys toggle whole stacks, F selects all junk. L, S and H select low, skip and high arcs. Click or drag from the hand to throw, or right-click to drop. E throws and D drops at the moving diamond. E or a click picks up a return or a miss. M toggles the water sounds. Q returns to shore. H after a wish offers a visit. |
| Gifts | After a reply, B offers 3 brass once per person for +1 trust. G gives a favourite for +2. Both are optional. |
| Lists and conversation | Enter finishes a line or advances when offered. Numbers select a row or reply. Wheel or right stick scrolls paged lists. Z and X turn pages where shown. A starts or stops an automatic conversation when available. |
| Climb | Space pauses. V changes climb speed. Live countdowns show time at that speed. B toggles repeat. E jumps a branch, follows a lantern for guard, tries for extra supplies, strikes once per encounter or gathers wax. A timed Strike hits harder. Check the last foe’s catch range first. An early Strike can leave a catch open where a stronger hit ends the fight. D parries an incoming attack as the rings meet. The separate action bars show normal and special timings. C attempts a catch while vulnerable. Gold improves the odds. Watch MP under HP. Stand firm costs 2 MP. F primes a fitted Flash when available. |
| Finds | On routes that offer a choice, choose 1, 2 or 3 before the timer expires. Otherwise Auto takes one at random. Space freezes the offer in place. On return, + shows the gain, Bag now the resulting stock. |
| Return | R opens retreat review during a climb. Confirm for a full return. Defeat brings home half of each stack rounded down. **Only defeat** rolls a separate 50% loss risk on each new catch. Stored and fitted creatures stay safe. K and D on the report show Kept and Lost. B on the keyboard toggles Repeat when offered. Esc reviews returning home. A return home ends Repeat. |
| Study | Wait for Auto or press E when the ring closes. After mastery select Switch explicitly. Q can leave practice early and keep proficiency. |
| Authoring | With no active climb, receipt, practice or automatic conversation, press F5 to validate and replace all six RON files together. An invalid edit leaves the running data in place. |

## Jump into a scene

These commands open **controllable rehearsals** from a seeded playthrough. They cannot overwrite your visits. Close the window and start a normal visit to keep progress. Rehearsals use the shipped chapter’s names and timing. If you change the progression, update `src/scenario.rs` and the associated checks too.

```powershell
.\FirstLight.exe --preview meadow
.\FirstLight.exe --preview pond
.\FirstLight.exe --preview approach
.\FirstLight.exe --preview deeper
.\FirstLight.exe --preview wood-creature
.\FirstLight.exe --preview kit-venn
.\FirstLight.exe --preview clearing
.\FirstLight.exe --preview nella
.\FirstLight.exe --preview party
.\FirstLight.exe --preview catch
.\FirstLight.exe --preview loot
.\FirstLight.exe --preview risk
.\FirstLight.exe --preview battle-log
.\FirstLight.exe --preview pair
.\FirstLight.exe --preview waiting
.\FirstLight.exe --preview iris
.\FirstLight.exe --preview counter
.\FirstLight.exe --preview venn
.\FirstLight.exe --preview roll-call
```

Other useful options are `--size 1280x720` and `--seed 7`. A seed applies to a new visit. A saved visit resumes its own streams. Use `--walkthrough` for a deterministic playthrough, `--replay evidence/run.ron` to replay it, `--proof all` for stills and `--exercise` or `--exercise-venn` for the native input checks using the default test seed. `--exercise-pad` drives the game with synthetic Bevy gamepad events. `--exercise-reports` separates a held A across death, fresh A, B and Menu, then reopens the same log at home. `--exercise-equipment` earns a disposable test inventory first, then uses raw pad events from the title through equipping, travel, crafting and a mixed wish. Test hardware separately. `--exercise-copy <path-to-copy.ron>` checks continuation of a compatible home visit on a further isolated copy, including a held return. Add `--offscreen` to the input exercises or `--proof` for a run without a window, or to `--timing` to measure just the offscreen path. These write local evidence, never your normal profile.

## Keep, fork or discard

For a short rendered journal check, run `--offscreen --exercise-roads 0 --size 1280x720`. It starts from an earned second street, pauses a fork, reads a previous answer, makes a choice and reopens the isolated save. A positive number of seconds starts from the first three-person party with Repeat at ×1. After the timed watch it continues to an eligible fork on the second street or later for the same input checks. Read the exact timed interval from `roads.csv`. This test timer has no effect on ordinary play. [Fourth playtest checks](PLAYTEST-04.md) describe the scenarios and limitations.

This is a nested Cargo workspace pinned to Bevy 0.20.1. Its only repository dependency is the native library at `../..`. The production campaign, shader, browser bake, Studio and art are outside the prototype. The game never reads or writes the campaign save.

- Fork by copying this folder to a sibling under `prototypes`. Copy `src`, `tests`, `assets`, `content`, `build.rs`, both Cargo files, scripts, documentation and `.gitignore`. Leave out `target`, `saves`, `evidence` and `scratch`. The relative path to the production library still works.
- To try different content without recompiling, edit the RON in the copy you launched and press **F5**. Keep a backup of your profile for incompatible chapter changes.
- To pack a Windows copy from source run `.\Pack.ps1` in PowerShell here. It builds a new versioned folder in `target`, validates its local content and creates a ZIP with a SHA-256 checksum. It never includes your saves, test photos or scratch work.
- To retire this experiment, close the game, copy out any visits, recordings or builds you want to keep, then remove this one prototype folder. A portable copy extracted elsewhere has its own data.

See [Design and implementation](DESIGN.md) for the source map, Figma frames, what is provisional and how to replace a primitive with a GLB. [UI credit](assets/ui/CREDITS.md) and the [font licenses](assets/fonts/) travel with the build.
