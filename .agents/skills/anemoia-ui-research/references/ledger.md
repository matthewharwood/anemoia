# Review ledger and specialist journals

The Python 3.10+ helpers use the standard library. They check the sequence, scope, evidence fields and numbers supplied. Mira or the specialist still has to do the research, inspect evidence and test claims. The helpers never launch models, edit the game or contact Linear.

## Start or resume a full review

Only Mira writes a surface ledger. From the repository root use the same run name across sessions. Keep experiments and private evidence below `output/ui-research/`. Preserve existing histories. If missing, recover protections from tests, earlier findings and Linear before editing.

```powershell
$py = "$env:USERPROFILE\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe"
if (!(Test-Path -LiteralPath $py)) { $py = "python" }
$review = ".agents/skills/anemoia-ui-research/scripts/review.py"
$run = "first-light"
$dir = "output/ui-research/$run"
if (!(Test-Path "$dir/inventory.json")) { & $py -B $review $run seed }
# Inspect inventory.json and expand it from the running interface before approving anything.
if (!(Test-Path "$dir/ledger.json")) { & $py -B $review $run start }
& $py -B $review $run status
```

`seed` discovers First Light panels, grouped journeys, overlays and stress cases. For other surfaces create a separate directory and UTF-8 `inventory.json`. The following example shows the shape. Replace it with the complete dependencies and states of the selected client.

```json
{
  "surface": "First Catch browser",
  "inputs": ["web/src", "web/public", "web/index.html", "web/package.json", "web/package-lock.json", "web/vite.config.ts"],
  "states": {"jar-loan": "Receive, select and cancel the jar from every eligible entry"}
}
```

Include rules, shaders, content, shared sources and relevant untracked work. Exclude generated output, saves and evidence. The build fingerprint covers those paths. Record the executable version, platform and test conditions separately. Keep removed IDs as absence checks. Use `refresh` for external revisions, changed discovery or revised research methods. Preserve earlier goals and history. Check all protected floors before dispatch. For Mira's own UI edits use `change` instead.

## Dispatch one role

When `status` names a role, get the current assignment. A pending receipt, changed inputs, a revised method or required remeasurement takes precedence.

```powershell
$brief = & $py -B $review $run brief | ConvertFrom-Json
$brief.header
if ($brief.read.skill) { Get-Content -Encoding UTF8 -LiteralPath $brief.read.skill }
if ($brief.read.project) { Get-Content -Encoding UTF8 -LiteralPath $brief.read.project }
Get-Content -Encoding UTF8 -LiteralPath $brief.read.research
```

Role 07 dispatches `$calvin-game-designer` from the active Codex home, normally `~/.codex/skills/calvin-game-designer/SKILL.md`. Read the relevant guide linked by Calvin and apply `read.project` for Anemoia’s systems review. The local `$anemoia-systems-designer` entry still works for focused requests and existing study IDs. A revision to Calvin’s instructions or research invalidates the previous method while retaining earned floors.

If `missing_skill` names Calvin, do not credit a substitute. Return the brief header with `kind` set to `review`, empty `checks`, an explicit `gaps` entry per eligible ID and `evaluation` of `{"outcome":"gap"}`. If every ID is frozen, use the normal frozen result instead. Continue the remaining roles. Recheck from 01 once his skill is available.

Apply the linked practice, evaluation and surface notes. The brief contains only the current role, header, method revision, inventory context, eligible states, frozen IDs, decisions, goals and any unfinished checkpoint. Include the actual test environment and the relevant evidence locations. Use the same header for parallel checks on this snapshot. Join all results before changing the ledger. Compare returned headers and review evidence yourself. Recheck any work affected by new information.

Every specialist event takes the exact fields from `header` at the **top level** of a JSON object along with `kind` and its data. These fields are `round`, `role`, `build`, `skill` and `ticket`. The ticket expires after **any** recorded event. Get a fresh brief before more work. For `change` keep the last pre-edit header. Never paste a new ticket over outdated evidence. Administrative events use the current `round` and `role` from `status` and no specialist header.

Write one object to `$dir/event.json` and run the following command. A rejected event leaves the ledger intact.

```powershell
& $py -B $review $run record "$dir/event.json"
```

### Specialist events

Use nonempty text for descriptions, checks on a change, evidence paths and other prose. Use arrays of state IDs for `states`. A hold accepts `options` as one string or a list of two or more distinct strings with consequences. The `checks` on a role review are a map keyed by state ID.

| Kind | Additional data and effect |
| --- | --- |
| `checkpoint` | `states`, `finding`, `evidence`, `next`. Save a mid-role observation and the next discriminating test. Does not approve any state. |
| `hold` | Unique `id`, `states` including dependencies, `question`, `evidence`, `options` with consequences and `recommendation`. Freeze a single root decision. |
| `goal`, `trial`, `bracket`, `limit`, `reopen` | Use the [same experiment fields](#experiment-fields) as a standalone skill. Do not fork a second journal for the same improvement. |
| `change` | After one verified improvement, supply `states`, metric ID as `goal`, verified Linear URL as `target`, public-safe `before`, `after`, `why`, `checks`, `evidence` and `results` for **all** metrics. Changes the build fingerprint, restarts at role 1 and queues a comment. |
| `review` | Submit a [role evaluation](#return-a-role-evaluation). Advances exactly one role. |

### Return a role evaluation

Give `research` with precise source and transfer limits, `creative`, `craft`, `science`, `counterexample`, and two objects `checks` and `gaps`. Map each eligible ID exactly once to an actual observation with evidence or a missing test and next action. Use empty objects when appropriate. Never fill a map with automatic passes.

Include `evaluation`. Use `outcome` equal to `tested` when all eligible IDs have evidence, `gap` if any lack it. For a completely frozen assignment return only the header, `kind`, empty maps and `evaluation` of `{"outcome":"frozen"}`. A hold always prevents full approval.

```json
{
  "outcome": "tested",
  "criterion": "Return to the initiating item after a stable sort with no second command",
  "control": "An intentional row-index substitution sends focus to the neighbor and the test detects it",
  "challenge": "Move the same item across a page boundary on another wearer",
  "result": "The initiating item owns the first actionable frame in both fixture paths",
  "evidence": "round-2/returns.csv rows 17–18 and the corresponding frames",
  "next": "Change the filter while detail is open"
}
```

This is a hypothetical nested object, not an actual finding. Use a measured goal for any proposed gain. A qualitative judgment needs anchored comparisons and a disconfirming case.

### Administrative events

| Kind | Required data and effect |
| --- | --- |
| `receipt` | Run `& $py -B $review $run comment`, follow [Linear verification](linear.md), and record `marker` and `comment_id` from the actual readback. Check the marker before retrying. |
| `refresh` | Give the `reason` for external drift, renewed review or revised coverage. Restarts at 1. |
| `verify` | Supply `results` on the refreshed integrated build for every goal when `needs_remeasurement` is true. Cannot excuse a regression or replace a change. |
| `answers` | After role 30, `& $py -B $review $run form` generates `decisions.md`. Present once after exhausting independent work. Record `answers` with every ID mapped to the user's decision or JSON null for deferral. If all are deferred keep the existing form. Any answer restarts the loop. |

Role 31 is the checkpoint after the final role. Only **Full unchanged pass** is eligible for sign-off, subject to evidence review. Resume with `status`, outstanding goals, decisions and the last checkpoint. A change to the linked specialist methods invalidates prior approvals even when the game is identical. An older empty seed can issue its first brief without erasing its inventory.

## Independent specialist journals

For an extended standalone evaluation use one private UTF-8 JSON Lines file per skill and study. Maintain one writer per journal. Save each proposed event in a separate JSON file and use `--record` to check it before appending. An invalid check leaves the journal intact and the rejected event available for diagnosis. Without `--record` the command only replays the current journal. A single advisory answer may describe proposed tests without a journal. A rehearsal never counts as game evidence.

```powershell
$challenge = ".agents/skills/anemoia-ui-research/scripts/challenge.py"
$study = "output/ui-research/skill-lab/returns.jsonl"
& $py -B $challenge $study --record "output/ui-research/skill-lab/returns-01.json"
& $py -B $challenge $study
```

The first line must identify the specialist by its registered `skill` name. Include `kind` and metric `id` on **each** line. Omit Mira's header. This fictional start and two follow-ups would raise the ambition to 1,000 and protect 100.

```jsonl
{"kind":"goal","skill":"anemoia-ux-designer","id":"caller-return-v1","states":["gear","detail"],"measure":"Distinct caller histories restoring exact context","direction":"up","baseline":10,"expected":10,"creative":"Return attention to the selected object","craft":"One focus marker throughout","science":"One fixed criterion across distinct histories and a withheld wearer","evidence":"baseline.csv"}
{"kind":"trial","id":"caller-return-v1","approach":"Return by stable identity","value":100,"safe":true,"evidence":"candidate.csv"}
{"kind":"protect","id":"caller-return-v1","holdout":"Independent replay on withheld wearer","results":{"caller-return-v1":{"value":100,"safe":true,"evidence":"fresh.csv"}}}
```

`protect` promotes a safe improvement reproduced on an independent holdout. `verify` only checks existing floors. It cannot promote a partial result or bank a new win. Record stronger observations as trials and reproduce them on fresh evidence. Both commands take `id`, `holdout` and all `results`. An open metric still needs proof of its limit or reproduction of its best outcome. Maintain a separate study when measuring the specialist's diagnosis quality versus the game's behavior.

`--record` stamps the journal with the active role and shared method revision. If `needs_comparison` is true, the method changed or the journal was written without a stamp. Recheck the same held-out sample under both methods. Record a `verify` with extra text field `bridge` naming the evidence for that comparison. Preserve the old floor. If the old instrument is unavailable or the units no longer agree, retain the earlier result, keep the gap explicit and study the new measure separately. Never update a stamp by hand.

## Experiment fields

Use the following event data with either runner. Apply [the evaluation rules](evaluations.md) separately to every meaningful KPI. Keep a stable question, conditions, unit, resolution, guardrails and denominator in the evidence.

| Kind | Required data and effect |
| --- | --- |
| `goal` | Unique `id`, distinct `states`, `measure`, `direction` (`up` or `down`), nonnegative `baseline`, positive `expected`, `creative`, `craft`, `science` and `evidence`. Define a new version if the protocol changes. Keep earlier protections. |
| `trial` | `id`, `approach`, numeric `value`, boolean `safe` and `evidence`. Keep misses. Mark safe only when repeatable and all guardrails hold. Reaching the target advances the ambition tenfold from the actual result. |
| `bracket` | When a harder value is proved unreachable on an ordered scale, include `id`, `excluded`, positive `resolution`, an `order` argument for monotonicity and the proof fields below. The helper suggests an interior `next_probe`. Keep testing and narrow the exclusion with evidence. A failed design alone never narrows it. |
| `limit` | `id`, numeric `bound` equal to the best demonstrated safe result, `next_stricter` explaining why no better result survives and the proof fields below. Preserve the original ambition. |
| `reopen` | `id`, `reason` and `evidence` of a changed constraint. Keep the floor and history. |

Both `bracket` and `limit` require `constraint`, `alternatives`, `evidence`, `independent_check`, `confirmed` set to true and `proof` of type `contradiction`, `measured-bound` or `exhaustive`. Test distinct approaches at the current ambition. Two misses alone prove nothing. If using a bracket, tighten the exclusion or raise the best result until no interior value remains and `next_probe` becomes null. Supply the proof before closing. For nonmonotonic designs test alternatives and breakpoints directly. A demonstrated zero on a nonnegative lower-is-better scale ends that scale. Verify it and seek other meaningful challenges.

`results` maps every metric ID to a measurement such as `{"value":500,"safe":true,"evidence":"round-2/release.csv"}`. Use a distinct file or row for every trial, promotion and later recheck of a metric. Reproduce the best safe improvement on fresh evidence. For an unexpected new maximum or minimum supply a separate `replication` reference confirming it. Reject any regression or failed guardrail across the set. Limit frozen metrics to checking unchanged behavior. Leave a shared candidate out if it cannot be isolated.
