# First Light · Lantern Ward

A proposed endgame collection of 36 adult women, 36 featured classes and 80 creature subjects. This project is a stand-alone authoring and reading edition. It leaves the playable chapter, game saves and Figma files unchanged.

## Start reading

The **Roster** and **Monsters** tabs in Google Sheets are the two wide registers. Use a filter view or sort an entire table together. Hover on a header for the type and meaning. Frozen columns preserve each identity. The pale gold selectors control four reading pages.

| Google Sheets tab | Start here | Read the result |
|---|---|---|
| Profile | C5 picks a woman. C6 sets a First Light level from 0 to 60. | Nella at level 10 has 112 HP before gear. Her tabletop starting HP is 10. |
| Pair finder | C5 and C6 select two classes in either order. | Warrior with Cleric teaches Bard. Warrior with Mage teaches Spellblade while its chapter family result is Paladin. |
| Field card | C4 chooses a creature. | Cistern tortoise connects the Rain Arcade, the walking market in the guide, an Expedition guardian and Pia’s field specialty. |
| Keeper | C4 and C5 pick a pair. | Fern snail and Lamp louse have a weighted draw. Morning cat and Glasswing flight invite Aster and keep both witnesses. |
| Route costs | Choose a route and read column M. | Count repeated root specimens, then compare the first-try requirement and the average with retries. |

The Field guide and Bestiary notes tabs link to the relevant tables and studies. Follow an original plate or icon link to inspect its Figma frame. Some links require project access. The reading copy recalculates its selectors. Changes you make in Sheets stay there. The checked authoring files and compiled database have their own version history.

### Files in the download

- Open **edition/Lantern Ward.html** in a browser after extracting the ZIP. The HTML file also works on its own. It contains all 120 original plates, three studies for every class symbol, character profiles, relationship links and diagrams. External source links require a connection.
- **guides/Women of Lantern Ward.pdf** has a clickable index, the class graph, family rules, the relational and entity models, a distance chart, one page per woman and annotated references.
- **guides/Creatures of Lantern Ward.pdf** has eight families, 80 cards, a type chart and all eight visitor diagrams on pages 21–28. Solid branches spend specimens. Dotted branches keep the witnesses.
- **edition/csv/roster.csv** and **edition/csv/monsters.csv** are the flat imports. They have stable machine headers. For a fresh spreadsheet, import each as a separate tab with comma separator and UTF-8. Turn automatic text conversion off when preserving identifiers, fractions and fictional birthdays. Use the native Sheet for typed columns, rich text, filters and live lookups.
- **edition/LanternWard.sqlite3** contains the populated SQLite database. **edition/schema.sql** creates the empty schema. **examples.sql** contains 14 read-only queries. **edition/relations.mmd** is a Mermaid graph of every foreign key, including composite keys.
- **edition/column_types.json** describes each data column in the 44 strict tables, 15 views and 11 analysis reports. The CSV set includes all source tables, 12 views and 11 reports. The database supplies the other three views, `pair_lookup`, `keeper_lookup` and `companions`.
- **edition/ecs/** has the strict TypeScript declarations, content, reference systems, tests and compiled JavaScript. **source/** has the generators, editable files, reference art and print inputs. **REVIEW.md** records the studio decisions and checks. **SHA256SUMS** covers the rest of the package.

## Why eight roots fan into 36

If every distinct root pair produced exactly one class, eight roots plus 28 pairs would fill all 36 positions. That would leave no space for Bard plus Knight to teach Paladin. Mira’s recommendation retains depth and makes learning, family history and joining the company independent.

| Stage | Size | How it works |
|---|---:|---|
| Roots | 8 | Cleric, Knight, Warrior, Ranger, Rogue and Mage continue from the chapter. Monk and Druid are new. |
| Hybrids | 16 | Every root has four early partners. The pair explains two different contributions. |
| Advanced | 8 | Each pairs one hybrid with a root. |
| Endgame | 4 | Gravekeeper, Siege Engineer, Chronomancer and Summoner each combine two advanced studies. |

```mermaid
flowchart LR
  W[Warrior · Sela] --> B[Bard · Ida]
  C[Cleric · Nella] --> B
  B --> P[Paladin · Althea]
  K[Knight · Venn] --> P
  C --> L[Warlock · Umber]
  M[Mage · Ysra] --> L
  L --> N[Necromancer · Dolma]
  M --> N
  N --> G[Gravekeeper · Hester]
  P --> G
```

Ida carries the strike and the healing pulse into a charged hit. Althea takes that reach and Venn’s protection to the whole group. Hester adds Dolma’s sensitivity to a departure. At the first allied knockout she protects the survivors and restores some HP. She cannot bring the fallen person back.

The six active seats can draw on a complete register of 36 adults. A woman has a street, a meeting, a personal task and a change on return. She can join without a birth. Learning depends on mastery of the two sources, followed by practice. A family arrival receives a separate ID. The 36 original unordered family pools are preserved, including same-class choices. Eight of the 28 signature studies differ from their ordinary family pools. The optional guided path requires both masteries and an eligible invitation.

Nella, Venn and Sela are resident recruits in the chapter. Perrin, Rill, Ysra and Ida are already named workers whose enrollment is proposed. The other 29 are new. Sela is the rain-drake tinker. Kiva is another Warrior in the wider chapter, outside this one-woman-per-class collection. The Orc kin reading for Nella and Venn is a proposed interpretation of their tusks. It implies no family connection. New birthdays, home histories and personal details are authoring choices. Keep private material such as secrets out of the player UI until witnessed.

### A fair comparison of two stat systems

The Level 0 First Light record has HP, MP, Speed, Physical and Magic, plus gains for each, starting Guard, armor and derived values. The level preview adds level times gain to each base. The attack interval is at least 48 ticks and otherwise 170 minus five times Speed. Values exclude gear, town effects and talents. The eight existing jobs preserve chapter input data. The other 28 are design proposals.

The tabletop record uses the six-score standard array and one +2 and one +1 occupational bonus, with no ancestry bonus. Each kit borrows the hit die and two saves of one of twelve D&D traditions. All 18 skills have trained or untrained totals. Tabletop HP starts at the hit die maximum plus Constitution modifier. Technique DC, pace and the hybrid mappings are local design choices. These are comparison builds, without a claim of rules-legal tabletop characters. For the reference and the boundary of each adaptation see [the character creation rules](https://www.dndbeyond.com/sources/dnd/br-2024/creating-a-character), [class references](https://www.dndbeyond.com/sources/dnd/br-2024/character-classes) and the 25 rows in `research.csv`. The `design_trials` table gives a competing idea, a decision and a boundary test for every job.

## From a cell to components

```mermaid
flowchart LR
  P["person · person_id"] -->|class_type| J["class · class_type"]
  J -->|stat_id| S["base_stats · stat_id"]
  St["study · class_type"] -->|both parent classes| J
  F[story and daily_life] -->|person_id| P
  A[adventurer] -->|person_id| P
  B[bond] -->|source_id and target_id| P
  M["monster · name"] -->|ward_class| J
  MS[monster_stats and monster_cues] -->|name| M
  MP[field_plate] -->|name| M
  ML[monster_lineage] -->|name and two sources| M
  KR[keeper_rule] -->|two names| M
  KS[keeper_slot] -->|two parent names| KR
  KS -->|offspring| M
  M -->|element and secondary| E[element]
```

The key in Roster column A is `class.class_type`. In this featured set, `person.class_type` is unique. A larger cast would keep `person_id` as the permanent ID and use an explicit featured-person association instead of that uniqueness constraint. Roster J2 holds `fl_cleric` in the original order. Match this key to `base_stats.stat_id`. Roster K2 holds `lw_nella` and links independently to her story, tabletop build and bonds. The first two ties lead to Venn and Sela. The 72 directed bonds form one connected network in which each woman can reach all 35 others.

The database binds each key once and derives wide views. In memory, `Ward` maps the saved person ID to an entity handle. Story, daily life, design cues, adventurer data, bonds and social progress use that handle. Classes and stats are shared resources. `atLevel` reads them. `recordChapter` records discoveries. `studyPair` checks mastery. `recruit` checks availability, the conversation, trust and the applicable quest or chapter flags. The embedding campaign supplies verified availability, trust and road events. The example does not run battles or change a campaign save.

Monsters column A is `monster.name`. A spelling change is a key migration. A separate `monster_key` records the underlying game or atlas identifier. `Catalogue` resolves names, slots and elemental shifts. `Keeper` creates a new specimen ID per capture and holds inventory, equipment, ancestry, visits and discoveries separately. A preview ticket rechecks two owned, unfitted, distinct IDs before settlement. Invalid input, a discarded ticket and a repeated confirmation cannot alter inventory. The parent records survive a successful cross. The acyclic featured route and a repeatable species draw answer different questions.

### Types and rich text

| Address in the export | Logical value | Storage and meaning |
|---|---|---|
| Roster!A2 | ClassType | TEXT. The value Cleric is the class key. |
| Roster!C2 | RichText | TEXT. `rich_run` stores a bold lead. |
| Roster!J2 | StatId | TEXT. Matches the base record by key. |
| Roster!W2 | WardBirthday | TEXT. 11 December travels with separate integer day, month and year fields. |
| Monsters!I2 | RichText | TEXT. Bold from 0 to `monster_cues.bold_end`. |
| Monsters!M2 | Int | INTEGER. 77 is the proposed HP rating for Lamp louse. |

`cell_types.csv` covers Roster A2 through FY37. `monster_cell_types.csv` covers Monsters A2 through BN81. They enumerate 11,796 body cells, including genuine nulls. The keys still identify each value after sorting. The A1 coordinates describe the original export. Rich text uses plain content with zero-based, half-open UTF-16 ranges. SQL type checks and TypeScript unions apply before publication. Sheets table types guide editing. The export includes dictionary ownership, meaning and nullability for each field. CSV cannot store formatting or enforce a type by itself.

## The creature census

| Evidence | Count | Counting rule |
|---|---:|---|
| [Book I](https://www.figma.com/design/fA048uzIZu2B91LC4rkmJA/anemoia?node-id=0-1) | 39 | Forty observations. The Lamp louse at 111 returns on the saucer at 185. |
| [Book V](https://www.figma.com/design/fA048uzIZu2B91LC4rkmJA/anemoia?node-id=1-223) | 8 | A giant, its anatomy, warning, contact and aftermath belong together. All eight also have an Expedition guardian. |
| [Book VI](https://www.figma.com/design/fA048uzIZu2B91LC4rkmJA/anemoia?node-id=1-275) | 8 | Each dragon has its own anatomy, bargain, treasure and roost. |
| First Light | 29 | Twenty-eight combat candidates and Lantern snail. Four coincide with the 55 field-book leads. |

The four overlaps are Lamp louse, Fern snail, Cistern tortoise and Blue absentee. The union has 80 subjects. The whole set preserves 120 proposed field plates and the original chapter values wherever present. First Catch’s Copper butterfly remains a guide and ally. Training labels are recorded separately. Folio crab is a species. Folio is a named dragon.

Each primary element grants one rule. Secondary affinity modifies incoming damage. Against both affinities, add shifts and clamp between −1 and +1. Multiply by 2/3, 1 or 3/2 and round down. Each build assigns 112, 93, 77, 61, 46 and 31 once each. All total 420. The stat-order codes H, A, D, M, W and S stand for HP, Attack, Defense, Special Attack, Special Defense and Speed. The separate chapter HP, attack, ticks, hit sequence, talents and trick retain their existing meanings. See the [six-part rating reference](https://www.pokemon.com/us/play-pokemon/about/video-game-glossary), [synthesis reference](https://eu.store.square-enix-games.com/dragon-quest-monsters_-the-dark-prince) and all nine decisions in `monster_research.csv`.

### Costs and outcomes

Twenty-four roots lead to 24 first crosses, 16 second crosses and eight behemoths. Eight named dragons visit when presented with two witnesses. These visits keep both. Each family has three roots, three first crosses, two second crosses, one behemoth and one visitor. Parent names can come from another family.

- `monster_lineage` gives each of 48 offspring one featured route, plus eight visitor routes. The 51 cross recipes include all five existing rules and 46 proposals. Two of the five existing recipes serve as featured routes. The remaining three are alternate ways to obtain familiar species.
- `keeper_index` includes all 3,240 possible unordered pairs with self-pairs. `keeper_odds` aggregates repeated slots. `chapter_draws.csv` keeps 19 slot-level combinations. For Lamp louse and Fern snail, two slots give Lantern snail and one gives Brass moth. Each has two possible talents. Lantern snail with Mend therefore has a joint probability of 1/3.
- `route_costs.csv` and `root_requirements.csv` follow the featured tree from the bottom. A root needs one specimen and zero crosses. For success probability `p` at a cross, mean root requirements equal the sum of both parents’ mean requirements divided by `p`. Mean crosses add one to the parents’ sum before division. A visit adds neither retries nor a cross. First-pass probability multiplies every draw in the tree, including repeated ancestors.
- Aster needs Morning cat and Glasswing flight. On a perfect run that takes 12 root specimens and 10 crosses. A weighted Lantern snail step raises the means to 13 and 10.5. The chance of first-pass success is 2/3. These figures assume independent draws and set alternate results aside. They exclude capture probabilities, time, direct catches, alternate recipes and sharing between goals.

## Checking distinctness without losing the setting

The women share the same eight districts, 36 Window Roads, weather, sky, language and obligations. Their 72 story ties give each a reason to interact with two others. There are 32 ancestries, ages 19–214, 36 birthdays, 36 birthplaces, 36 personal flowers and 36 preferred gemstones. The eight planets each recur four or five times. Repeating a meaningful tradition can strengthen the setting.

The distance analysis keeps identifiers and dependent numbers from increasing scores artificially. Read `field_coverage.csv` for populations, repeated values and equality rates across all 247 columns. `equality_pairs.csv` records the exact shared fields for all 3,790 pairs. Both values must be present to compare a cell. A null does not count as similarity or separation. The literal test includes unique IDs. It is a completeness audit and is never used to rank the characters.

### Women

The structured measure uses 53 inputs in ten equally weighted groups. Categories use equality, ordinary numbers use scaled gaps, set values use symmetric difference over union and birthdays use the shortest arc on a 365-day circle. Ward Cant contributes no distinction. A separate TF-IDF screen checks shared words across 38 descriptive fields. `pair_distances.csv` includes the component scores and text overlap. `sensitivity.csv` removes one block at a time. `distance_history.csv` compares three revisions.

Across 630 unordered pairs the minimum rose from 0.455 to 0.610. The median decreased from 0.705 to 0.694. Given this cast, coding, weights and the top two priorities for each build, Venn and Sela set an upper bound. All 24 × 24 lower-priority allocations for this pair give at most 18/42 on abilities. Their calendar already contributes its maximum. The published minimum reaches that conditional ceiling. A different set of authored cues or weights would change the result. Removing calendar leaves them closest at 0.567. With only story and tactics, Zehra and Asha are closest at 0.638.

### Creatures

`beast_comparison.csv` compares all 3,160 pairs. Each quarter of the individual score measures one of body, habits, role and reach, or stat profile. The last uses the sum of six absolute differences divided by 288. The search held the two top ratings fixed, compared twelve restarts and favored the 360 same-family pairs. Each of the 80 final orders is distinct. The minimum rose from 0.207 to 0.523 overall and from 0.557 to 0.611 within families. `creature_prose.csv` independently checks original field descriptions, effects, lures, moves, sites and counters.

The second lens uses 68% individual distance, 16% difference in primary element and 16% mismatch in the eight defensive responses. Medians inside and between families are 0.628 and 0.800. Without elemental terms they are 0.859 and 0.835. Family cohesion comes from the designed rules and labels. These numbers do not demonstrate that an observer could infer the family from shape or habits alone. `nearest_kin.csv` and `family_distance.csv` keep the comparison open to inspection.

## Rebuild and verify

Use Python 3.10+ with SQLite 3.37+ for STRICT tables. Run with assertions enabled. The main build uses the Python standard library. A fresh directory keeps older generated CSVs out of the comparison. The example paths below start at the extracted package root.

```sh
python source/build.py --out rebuilt
python source/test_identity.py
python source/contracts.py rebuilt
python source/contracts.py edition --new-database check.sqlite3
node source/test_event_orders.cjs edition
node edition/ecs/compiled/verify.js
node edition/ecs/compiled/verify_keeper.js
```

To recompile the new edition when TypeScript is on PATH, use `tsc -p rebuilt/ecs` and point all three Node checks to `rebuilt` instead of `edition`. The shipped verification used Python 3.12.16, SQLite 3.55.0, Node 24.24.0 and TypeScript 7.1.2. Nothing requires a running game, network connection or sign-in.

**Restoring CSVs.** The restore command creates a new database, loads only normalized source tables, checks integrity and foreign keys, compares all exported views, and refuses to overwrite an existing destination. `--edited-tables` skips comparisons against earlier report values. It preserves the existing SQL constraints and does not regenerate computed content. For a full refresh, edit the authoring files and rerun the build. The compiled comparisons, print guides and Sheets edition are snapshots.

**Authoring.** Pipe-delimited UTF-8 records live under `source/data`. Change the person, daily life, customs, traits, bonds or studies there. Keep permanent person and stat IDs explicit. The frozen chapter and creature JSON files supply the source snapshot. The build consumes fixed assignments and stat orders. Optional `optimise.py` uses NumPy and changes the people assignments only with `--write`. Running `creature_distance.py` as a script rewrites the creature orders. Keep trials in a separate copy.

**In the project.** Use `prototypes/first-light/roster` in place of `source`. From the repository root, `python prototypes/first-light/roster/build.py` writes to `output/first-light-roster/edition`. The two `snapshot*.py --check` scripts compare this edition with the checkout. Running them without the check switch refreshes the frozen inputs and requires editorial review. The package carries the exact 108 SVGs and 120 JPEGs used by the offline reader. In a clone without this optional artwork the database still builds.

**Print.** For new PDFs use ReportLab, a local copy of Segoe UI, Georgia and Consolas, and the supplied art. Set `--fonts` to the font directory if it differs from the Windows default. Pass `--sheet-url` to either generator to restore a link to a reading copy. The fonts are not distributed as standalone files. The PDF content check uses pypdf.

```sh
python source/field_guide.py --edition edition --icons source/pdf-art --out women.pdf
python source/beast_guide.py --edition edition --plates source/plates --out creatures.pdf
python source/verify_bestiary_pdf.py edition creatures.pdf
```

## Evidence and limits

The two source registers distinguish observations, proposed uses and limits, with links to each reference. They include [the job progression study](https://www.square-enix-games.com/en_AU/news/final-fantasy-tactics-tips-tricks), D&D, tactical and collection games, and methods for mixed-feature comparison. The field plates map to Books I, V and VI. All 120 titles and the five authored text fields on each were reconciled with the source materials. The icon index preserves the original meaning and Figma destination beside each proposed class mapping.

The acceptance checks cover SQL constraints, repeated identities, pair order, cross histories, earned skills and displayed values. They do not establish combat balance or visual recognition. The Google Sheets API supplied final values and selector results. Exported renders checked layout. A signed-in Sheets browser and a physical phone were not used. RustRover had another project active, so project search and LSP checks for this checkout were unavailable. Source searches, local Python, SQLite, strict TypeScript, Node and browser checks covered this isolated model.
