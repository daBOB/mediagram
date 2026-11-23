# Code review: the card picture generator (2026-11-22)

Reviewer: `code-reviewer` agent, reading and running offline only (a stand-in for the API; no credits spent).
Scope: `crates/mediagram-game/tools/lebensweg-cards/generate-card-images.mjs`. The real batches (94 pictures) had
already run without fault; the findings are paths those runs did not take.

| # | Finding | Done |
|---|---|---|
| 1.1 | A `--dry-run` after a killed run dropped keys of requests already sent; the next run paid them twice | Dry run never writes the manifest, never polls |
| 1.2 | Flags were matched by hand: a flag in the wrong place ran for real, a typo was ignored, an empty `--floor` meant 0 | `parseArgs`, strict; floor must be digits; leftovers refused |
| 1.3 | Spending elsewhere (web app) during a run could take the balance up to 50 under the floor | Requests on their way count against the floor; a run may stop a few pictures early |
| 1.4 | A charge above the catalogue price was printed, not acted on | The run stops |
| 1.6 | A failed but unrefunded request got a new key, a second debit | Only rejected or refunded failures get a new key |
| 1.7 | The manifest was rewritten in place; a kill could empty it | Written to a temp file, then renamed |
| 2.1 | A kill or failed download left "succeeded" without a file; every rerun then crashed | Such entries are fetched again |
| 3.1 | A lost connection was not retried; one worker's error killed the others mid-request | Retried like a server fault; errors end the run cleanly with exit 1 |
| 1.5 | Two runs on one out-dir overwrite each other's record | A sentence in the header: one run at a time |
| 4 | Misleading comments (header, retry, the floor) | Corrected |

Not done: 2.2 (after a floor stop, paid jobs further down the list wait for a rerun), 2.3 (a key-only entry at the floor
may be paid), 3.1(c) (a 4xx on a POST blocks that job until its entry is removed). All need a rerun or a hand edit, and
spend nothing.

Checked after: self-check; dry run over the 94 jobs finds nothing to make; `--flor 1050` is refused; a `--dry-run`
written between the paths still is a dry run. Backup of the earlier version: `~/.cache/lebensweg-cards/generate-card-images.before-review-fixes.mjs`.

Keep out of a commit: `.claude/` and `production/` in the tool folder (made by hooks, not by the tool).
