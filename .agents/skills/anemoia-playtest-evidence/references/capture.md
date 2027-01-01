# Capture an actual frame

## First Light on Windows

From the repo root use PowerShell 7. Pass the launch JSON written when the isolated copy started. Its local fields are `pid`, `folder`, `sha256`, `profile` and `seed`. Use a fresh ignored path. The destination must not exist.

```powershell
$tools = ".agents/skills/anemoia-playtest-evidence/scripts"
$take = Join-Path $run "evidence/$issue/before-$([guid]::NewGuid())"
pwsh -NoProfile -File "$tools/Save-GameFrame.ps1" -Launch $launch -Destination $take -Phase before -State "Walk after Straight, paused before contact"
```

The helper checks the process, executable, foreground, visible client bounds and sampled occlusion on both sides of a single screen read. It creates `client.png` and `client.json`. Inspect the result yourself. A transient notification between sample points can still obscure a frame. If covered, wait for the player to return the game to the foreground. Never capture the desktop, move a player's window or send keys to uncover it.

For other surfaces use their own window or tab capture. For an unattended check, prefer a [matched native proof or exercise](../../anemoia-ui-research/references/surfaces.md) in an isolated copy. Check executable digest, exit code, named frame and actual pixels. Identify the difference between staged and installed binaries. Preserve time stamps for motion and state which controls were simulated. A frozen hard link may be read as a source after verifying the inventory and absence of writers. Never edit a source frame, clear read-only attributes or reuse any existing path as output. Follow the surface's evidence retention rules.

## Annotate

Open the full frame first. Use the original pixel grid and top-left origin. Choose one to three tight boxes with space for an outline and an adjacent numbered tag. Mark the problem, a state cue and a useful comparison when applicable. Describe the actual player consequence and a falsifiable check. Avoid inferring intent from a still. For the after view, name the visible improvement and remaining uncertainty.

Write a UTF-8 JSON plan beside the source. Substitute real values, including the full original SHA-256 from the capture record or `Get-FileHash`. All rectangles are `[left, top, width, height]` in original pixels. The unobscured inset accepts up to 802 × 190 source pixels. Choose a smaller crop for integral enlargement. Use one or more sheets for distant details.

```json
{
  "source": "client.png",
  "sha256": "<full source digest>",
  "label": "FIRST LIGHT   /   ARE-467   /   BEFORE   /   PLAYER WINDOW",
  "headline": "Pause guidance and the objective share two lines",
  "context": "Pass 5   /   Build 032A0FF79662   /   Seed 43   /   Straight",
  "marks": [
    {"box":[42,284,596,111], "title":"Competing text", "note":"The walking tip crosses the gold heading. Its second line runs through the objective."},
    {"box":[1150,32,154,79], "title":"Before contact", "note":"Pause reads 00:01. The opponent is still out of view."}
  ],
  "detail":[39,289,360,95],
  "check":"Repeat with Two Travellers active. Confirm one readable message while paused and the objective on resume."
}
```

```powershell
pwsh -NoProfile -File "$tools/Show-Evidence.ps1" -Plan "$take/plan.json" -Output "$take/before.png"
```

The script draws a labelled overview with numbered regions and a separate nearest-neighbor detail from the untouched source. It rejects hash drift, clipped notes, invalid rectangles and destination reuse. Inspect the rendered sheet and its thumbnail. Keep text out of the evidence. Adjust any tag that hides a relevant word, simplify the explanation and use a new filename. If the image includes unrelated private content, withhold it and recapture a clean game-only view.
