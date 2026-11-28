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

- Preferring least-recently-asked questions across nights (picking logic in every game).
- Flagging a question from the phone during a game.
- Editing on the host / any device on the LAN (needs auth + sync back to the repo).

## Review (2026-11-29)

- Browser-tested on a scratch copy: list, search, category, filters, edit, geprüft (local date), note, add, delete (two clicks), save (one line changes, temp file + rename), stale save 409, unknown file 404, unreachable host (list shows at once, usage marked unreachable), broken history line skipped, missing pack skipped, foreign Host header 403. Prüfen ran 15 pack tests green on the real repo.
- `scripts/check.sh`: all checks passed (after trimming `server.rs` back to the 200-line limit).
- Code review: re-draws after a pack starts over under one lock count once a night (most games) → documented, not fixed (six drawing helpers; the first draw each night and "never used" stay right). Draws ≠ shown (Kopfnuss deck counts whole) → editor says "verwendet". Fixed: missing pack, broken history line, serialized + atomic saves, Host check, film key prefixes.
- Open: nothing records whether a drawn question was actually shown; preferring least-used questions when picking.
