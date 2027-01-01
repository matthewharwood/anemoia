# Gameplay research notebook

Start with a mechanic, then follow the evidence across recordings, games and builds. Keep one note for each question or claim. Give a separate entry to each observation that supports, challenges or helps explain it. A design decision can cite the same moments as a research finding.

## At each research checkpoint

Run from the repository root with Python 3.10+ and SQLite 3.38+ with JSON support. The CLI uses only the standard library. On this Windows machine the bundled interpreter also works from PowerShell.

```powershell
$researchPython = "$env:USERPROFILE\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe"
& $researchPython tools/research/notes.py sync
```

1. Refresh the existing player exports for the reviewed material. Run `sync` to index them, then search the notebook before writing a new summary.
2. Read the existing note and open its sources. Update the original JSONL line with the new evidence, limits and next check. Add a new note only if the question, scope or decision is different. Preserve counterexamples and changes between builds.
3. Run `sync --dry-run`, then `sync`. Run `review` and inspect related pairs. Rerun the query that motivated the change. With stable inputs the next sync should show zero inserts and updates.

```sh
python tools/research/notes.py sync
python tools/research/notes.py search "Scrounge"
python tools/research/notes.py search --tag inventory --kind question
python tools/research/notes.py show scrounge-empty-slot
python tools/research/notes.py show dragaea/2026-12-27-part-3/frame/6219
python tools/research/notes.py review
python tools/research/notes.py trends --tag quests
python tools/research/notes.py trends --metric dr_acquired
```

The local SQLite file is `output/research/gameplay.sqlite3`. Results are UTF-8 JSON, one object per line. Keep the source exports and `output/research/notes/*.jsonl` together when backing up. These private inputs, the database, footage and stills stay outside Git. The game, Studio and browser never open this database. A fresh clone can run the tests or import its own research without any recordings.

## How the records fit together

The [schema](../tools/research/schema.sql) keeps session context in one place. An evidence record belongs to one session. A note can draw on many sessions and each evidence record can appear in many notes through `links`.

| Record | Stable identity | What belongs here |
|---|---|---|
| `session` | Game and recording or study, e.g. `dragaea/2026-12-27-part-3` | Game, date, build, platform, player or report path and optional context such as save continuity or world settings |
| `evidence` | Session ID plus a local key like `/event/214`, `/route/66/floor` or `/frame/6219` | A timed observation, route, close-up or reference. Keep what was seen in `body`, interpretation in `reading`, controls and conditions in `context`, numeric quantities in `metrics`, and pointers in `sources` |
| `note` | A durable slug, independent of the title and date | A trend, question, hypothesis, proposal or decision. Record the scope, limits, tags and next check |
| `links` | Note ID and evidence ID | One of `supports`, `challenges` or `context`. Shared citations remain traceable from either end with `show` |

### Bulk input

Keep one UTF-8 JSON object per line in a local `output/research/notes/*.jsonl` file. This illustrative batch also works on its own with `python tools/research/notes.py --db output/example.sqlite3 upsert example.jsonl`. Multiple files or stdin (`-`) form one transaction. Use `sync` for the full study and local files.

```jsonl
{"type":"session","id":"example/visit-1","game":"example","date":"2026-12-27","version":"prototype","platform":"desktop","source":"visit-1/index.html"}
{"type":"evidence","id":"example/visit-1/event/12","session":"example/visit-1","kind":"event","seconds":12,"title":"Leaving after a fight","body":"The receipt showed three items.","tags":["return","inventory"],"context":{"combat":false},"metrics":{"items":3},"sources":["visit-1/events.csv"]}
{"type":"note","id":"exit-receipt","kind":"question","title":"Which items survive an exit?","body":"One post-fight receipt shows the item count. The bag before leaving is unknown.","next_check":"Compare the bag and receipt on both sides of a fight.","tags":["return"],"links":{"example/visit-1/event/12":"context"}}
```

- Use lowercase IDs with letters, digits and separators such as hyphens and underscores. Reserve slashes for session and evidence paths. Tags are case folded and deduplicated. `quest` and `quests` share the tag `quests`.
- Evidence kinds are `event`, `route`, `frame` and `reference`. Use recording-local seconds and zero-based frame numbers. A reference may omit seconds and must specify its basis as `documented` or `reported`. Timed evidence defaults to `observed`. Use `gap` for a discontinuity. Keep a game clock separate from the replay clock.
- Use explicit units in metric names. Omit unknown readings. Zero is a measurement. Keep previews, final balances, observed changes and estimates under separate names. Give a trend at least one evidence link. Include `"links":{}` for an uncited question.
- Each ID has one owning input record. Send the complete record on update, including all links, sources and tags. A repeat with identical data is a no-op. Conflicting copies in one batch, unknown fields, missing references or an equivalent title of the same note kind abort the batch. A corrected record with the same ID replaces the prior version. Preserve an independently observed change under its own ID.
- `review` suggests pairs that share evidence, wording or multiple tags. Compare scope and link roles before merging. Move the useful details and citations into the surviving line, update any links and remove the redundant source line. `sync` reports IDs outside the snapshot and leaves them intact, including direct imports from elsewhere. To remove a superseded note or evidence row from SQLite, preview `sync --retire OLD_ID --dry-run` and then run `sync --retire OLD_ID`. Retirement requires the ID to be absent from the files. Linked evidence is protected. Source files are never edited by the CLI.

### Recording imports

The [Dragaea reader](../tools/research/dragaea.py) indexes dated folders under `output/dragaea-study/` including `-part-N`. It reads the version from `study.js` as data. The Windows study uses 15 fps. `events.csv` supplies observations and `transitions.csv` supplies distinct operations, including returns and gaps. The generated Markdown, player and text inputs repeat those records. Index the exports once.

Optional return receipts and forecasts enrich matching events by recording and second. A model estimate stays in context beside the displayed percentage. Encounter sheets, reviewed pause intervals, floor-two payouts and the sales ledger contribute frame evidence. Overlapping frames retain the source pointers and complementary details. The corrected `pause-review/pause-indicator.csv` includes dimmed icons. The earlier bright-only table, motion samples and derived summaries are excluded. A visible pause measures the indicator. The player's attention remains unknown. Check for a clip edge before interpreting an interval as complete.

For a different game or new study format, use the same JSONL contract. Add a reader when an export repeats often enough to automate. Preserve upstream keys and add a small synthetic fixture to the [tests](../tools/research/test_research.py). No media files are copied into SQLite.

## Questions to ask

Use `python tools/research/notes.py sql "SELECT * FROM findings WHERE games > 1"` for cross-game notes. The SQL command opens the database read-only. The views also work in a SQLite client.

```sql
-- Which claims have counterexamples or still need a check?
SELECT id, kind, title, sessions, challenges, next_check
FROM findings WHERE challenges > 0 OR kind IN ('question', 'hypothesis');

-- Which observations bear on leaving, and what did the player actually see?
SELECT l.role, t.session, t.seconds, t.body, t.reading, t.replay
FROM links l JOIN timeline t ON t.id = l.evidence
WHERE l.note = 'exit-terms-by-combat-state' ORDER BY t.date, t.session, t.seconds;

-- Compare receipts with and without an observed entry.
SELECT session, json_extract(context, '$.entry_recorded') AS saw_entry,
       count(*) AS receipts, min(value) AS low, max(value) AS high
FROM measurements WHERE metric = 'dr_acquired' AND basis = 'observed'
GROUP BY session, saw_entry;
```

Topic coverage divides tagged observations by **all observed event entries in that session**. Routes, references, gaps and close-ups stay out of the denominator. A zero means the sampled notes never used that tag. Sampling density varies, so the percentage describes notebook coverage. It cannot measure play time or population frequency. Numeric trends report only available measurements, grouped by session, evidence kind and basis. A count of supporting links can include two frames from a single action. Check the distinct session and game counts before generalizing.

Run `python -m unittest discover -s tools/research` to verify a clean database, atomic updates, duplicate handling and trend queries without private inputs.
