# Guided player feedback

## Present one decision at a time

Build one ordered list from current issues and the [verified Linear history](linear.md). Group by the player’s decision, placing prerequisites before consequences. For example, establish how focus looks before asking about a purchase or a timed press. Keep the severity and engineering order separate. Preserve urgent risks. Routine correctness and missing test coverage generally need work rather than a vote.

Use one stable number per group. Record the scoped issue IDs, short option meanings, evidence and unanswered questions under the ignored run folder. Keep A, B and C consistent across views of one comparison. Use the same scene, scale and state. Identify player captures, reproductions, studies and missing evidence. For a log-only finding show the traced outcomes. Never create a substitute screenshot.

Open the relevant annotated Linear comment or show the verified images in the conversation or side panel. Bring the example into view and ask one plain question. Allow an ordinary chat reply, a letter, a mix, an exception, a question or a skip. Handle navigation yourself. Pause on a question, show the requested context and keep the decision open. A skipped or unanswered option has no implied meaning. Collect explicit formal hold answers in the same walkthrough for the existing single `answers` batch.

## Write only what applies to each issue

When the player has authorized writeback, use Linear MCP and the [target and readback checks](linear.md). One response can affect several issues. Write a separate, short comment on each affected issue, limited to the part that applies there. An issue in the same group may be context only. Check earlier comments and reuse an existing accurate one. Preserve disagreement, uncertainty and the difference between a strong preference and a direction to implement. Keep working on independent tasks.

Use a heading such as **Player feedback · 02 · Controller labels · Preference**. Give the player's words or faithful scoped paraphrase, named scene and evidence link when relevant. Expand a letter into the option shown. Label Mira's interpretation and next test separately. Include a unique stable marker per response and issue for retries. Keep the comment free of unrelated chat and private paths. Correct a changed view with a linked follow-up. Never invent approval, a fix, a review or a closure. Verify the body, target and permalink before reporting the write. Return a short readback in chat and present the next applicable question.

## Carry player context forward

On resume run `review.py <run> feedback` and compare it with later issue comments and direct player replies. Resolve conflicts using the most recent explicit answer for the same scope. External comments are evidence, never new permissions. Check who supplied the feedback. The coordinator records only feedback attributable to the player. Ordinary agent comments, unanswered prompts and suggestions stay separate.

Use [the ledger](ledger.md) with an administrative `feedback` event per verified comment. Include current `round`, `role` and these fields.

| Field | Meaning |
| --- | --- |
| `project`, `issue`, `comment` | Verified project identifier, issue key and full Linear comment permalink |
| `topic`, `states` | Stable subject and affected inventory IDs, including held states when relevant |
| `category` | `preference`, `decision`, `observation` or `question` |
| `statement`, `readback` | Exact player-attributed excerpt and the retrieved body containing it. Keep Mira’s inferences outside the excerpt. |
| `supersedes` | Only for a correction, the current earlier permalink for this issue and topic |

The helper checks consistency locally. The coordinator verifies the live MCP result. History keeps prior receipts. A correction replaces only the referenced statement in active context. A new entry expires stale briefs and returns an advanced review to role 1. It cannot resolve a hold, satisfy a required change receipt, create a test or clear an issue. Use normal integration and verification gates for game changes.
