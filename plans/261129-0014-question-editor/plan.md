# Question editor (Redaktion) for the quiz packs

User, 2026-11-29: "for our quizzes and used question and answers we need an editorial system" → "just dive in".

## Shape (my calls, unchallenged)

- **Editor runs on the dev box and edits the repo files** in `crates/mediagram-game/questions/`.
  The packs are compiled into the host (`include_str!`), so a copy edited on the host would
  shadow every later release; git stays the one source of truth and its history. Edits reach
  the TV with the next Spieltisch release, as today.
- **"Used" = drawn for a game at a night, recorded across nights.** The host already keeps one
  in-memory set per night (`Night.used`); every new key is now also appended to
  `question-history.jsonl` beside the game log, served at `/question-history`. The editor shows
  per question how often and when it was last asked.
- **Validation is the crate's own tests** (`Prüfen` runs the pack tests), no rules duplicated in JS.
- Editorial marks per entry: `note` and `checked` (date), optional fields serde ignores.
- Packs in the editor: allgemein, matratzensport, fakten, letztes-wort, sprichwoerter,
  sags-doch-einfach. Not laender (outline geodata, not text).

## Steps

- [x] Host: `question_history.rs` — `Asked` (tonight's set + history file), guard appends new keys on drop; `/question-history` route
- [x] Wire through `game_factory`, `Night`, `QuestionSupply`; tests
- [x] Editor: `tools/question-editor/` (Bun server + page): list, search, filter, edit, add, delete, note/checked, usage column, Prüfen
- [x] Formatter keeps each file's layout (round-trip self-check: unchanged file → identical bytes)
- [x] Version bump (Spieltisch line), check, review, commit

## Skipped

- ~~Preferring least-recently-asked questions across nights~~ → done in 0.199.0, see below.
- Flagging a question from the phone during a game.
- Editing on the host / any device on the LAN (needs auth + sync back to the repo).

## Review (2026-11-29)

- Browser-tested on a scratch copy: list, search, category, filters, edit, geprüft (local date), note, add, delete (two clicks), save (one line changes, temp file + rename), stale save 409, unknown file 404, unreachable host (list shows at once, usage marked unreachable), broken history line skipped, missing pack skipped, foreign Host header 403. Prüfen ran 15 pack tests green on the real repo.
- `scripts/check.sh`: all checks passed (after trimming `server.rs` back to the 200-line limit).
- Code review: re-draws after a pack starts over under one lock count once a night (most games) → documented, not fixed (six drawing helpers; the first draw each night and "never used" stay right). Draws ≠ shown (Kopfnuss deck counts whole) → editor says "verwendet". Fixed: missing pack, broken history line, serialized + atomic saves, Host check, film key prefixes.
- Open: nothing records whether a drawn question was actually shown; preferring least-used questions when picking.

## Follow-up: nights continue each other (0.199.0, 2026-11-29)

User: "keep going". The history now drives the games too: a pack starting over appends the keys it forgets (`cleared`), and `Asked::new` replays the file, so a new night starts with each pack's cycle where the last night left it. No drawing helper changed (7 call sites keep their own start-over rules). Preisfrage keeps its own per-run set (live article list, not in the history).

- [x] Tests: replay restores the set, cut-short line skipped, cleared keys written, Letztes Wort across two "nights" with all but four prompts drawn first (fails without replay, verified)
- [x] Docs, changelog, Spieltisch 0.199.0, `scripts/check.sh` green
- Watch: the file only grows (~100 lines a night); a reworded question leaves its old key in the set (harmless). Deleting the file on the box gives a fresh start and loses the editor's counts.
