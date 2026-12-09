# Kopfnuss simulation: design

Date: 2026-12-10. Decided with the user; his words are quoted where they set something. *My call* marks a
proposal of mine he has not ruled on yet.

## Intent

"we neec to simulate the complete game": the whole Kopfnuss show, all 14 steps from the lobby to the
ceremony, played many times by bots. It answers "if the game works out, how long, the scores works out, identify
dead ends, edge cases": does a show reach its ceremony, how long does an evening take, do the points make
sense, where can it get stuck or crash, and which unusual situations break it. Kopfnuss has only a test that
runs the show once with players who do nothing but answer on the hill.

## Goals

- Play complete shows through the real room and the real games: lobby, start, every step, ceremony.
- Bots that read their phone the way a player does and act like people: with their own hit rate and speed, and
  some of them messy on purpose.
- A report per player count and bot mix: how many shows finish, how long, how the points come out, and every
  stuck spot or crash with a seed to replay it.
- A small seeded run in the test suite, so a change that breaks the show fails a test.

## Non-goals

- Tuning numbers. The simulation reports; the user decides what to change.
- The TV's and the drawing board's looks, sounds and films. The simulation reads the TV scene only to see
  whether the show moves.
- Games outside the show.

## Anti-goals

- A model of the show standing in for the real games: the user chose "A", the real game, because a model cannot
  find dead ends inside the guest games.
- Bots that peek at the TV or at other phones to act. A bot acts on its own phone screen, plus the right answer
  the sim is handed (below).
- A simulation that changes how the game plays. What is added for it (the answer and a seed, below) is read
  only by the sim; in real play nothing changes. Rule changes come only from fixing dead ends, below.

## Approaches (he picked A)

- **A. Player bots on the real game (chosen):** each simulated player reads what its phone shows and acts like a
  person. Every game hands the sim the right answer, so a bot can be right at its own rate. Some bots are messy
  on purpose. Whole evenings run through the real room on a fast-forwarded clock.
- B. Random tapping only: cheapest, finds crashes and stuck spots, but the scores mean nothing. It lives on as
  one of A's bot types.
- C. A model of the show (real votes, questions and Gipfelsturm; guest rounds as a random place and a typical
  length): quick, but blind to dead ends inside the guest games.

## How it works

### The table

*My calls:*
- The sim drives a real `Room` the way the host does: phone, TV and drawing-board connections send the same
  client messages a browser would (`hello`, `action`, `board`) and receive the same screens. The clock is the
  sim's own: the room is ticked every 100 ms of sim time, and nothing waits on real time, so an evening runs in
  well under a second.
- One leader picks Kopfnuss in the lobby and starts it, as a player would.
- Material as on the host: the general questions, the films and posters of a title list, the articles of an
  article folder, the Eulenspiegel pictures, the Sag's doch einfach pack, Outquizzed. The sim takes the same
  `--titles` and `--articles` the dev host takes. Without them, Poster-Raten and Preisfrage fall out, as on a
  real evening, and the report counts that.
- The drawing board is a bot too, connected or not by the run's mix. Present, it plays its part of Kritzelei.
  Absent, the show waits for it and drops Kritzelei, as built.

### The right answer

*My call:* a game can tell the sim, for one player, what a right action on the current screen would be: the
right answer key, the price, the estimate, the right taps of a set. It is one read-only method on the game
interface with a default of "nothing to tell", answered by the engines that have answers (the quiz, Preisfrage,
the tap sets, the hill's estimate and any others the builder finds). Kopfnuss passes it through to the step that
runs. Self-judged buzzer games (Eulenspiegel, Im Bilde, Folge and Vokale) need no help: there the bot decides
"Richtig" at its own rate, as a person judges themself. In Letztes Wort another player hosts and judges: a bot on
host duty judges a buzzed answer right at the buzzer's own rate. Where a game has no answer to give, a bot picks at
random.

### One seed per show

*My call:* a show's seed reaches every random draw: the bots and the games (the questions, pictures and
articles drawn, the Letztes Wort host order and its hidden clock, the hill's quiz by lot). Games take it as an
optional seed through the night; absent, as in real play, they draw at random as now. Only so can a stuck show
be replayed exactly, and the test's shows play the same material every run.

### Bot types

*My calls*, as one mix per run:

| Type | Behaves like |
|---|---|
| Sharp | right most of the time (around 75 %), quick (1–4 s) |
| Average | right about half the time, 2–8 s |
| Weak | right a quarter of the time, slow (4–12 s), sometimes lets the clock run out |
| Sleepy | an average player whose phone sleeps now and then for a minute or two and comes back |
| Leaver | an average player who leaves for good partway through |
| Latecomer | joins after the show has started |
| Fumbler | an average player who double-taps and taps keys that do nothing |
| Chaos | taps anything at any time, including screens it was never meant to touch |
| Silent | never acts at all |

Mixes: *normal* (Sharp, Average, Weak), *messy* (normal plus Sleepy, Leaver, Latecomer, Fumbler), *chaos*
(Chaos and Silent among normal players). Player counts 2 to 8; a Latecomer counts within the 8. Every mix has
players who answer: a whole table that never answers right is no real evening, and Gipfelsturm then never ends,
by the user's rule ("it ends when to first palyer reach the top").

**Power plays, "like people":** at a vote a bot throws at whoever leads and keeps about one in three, more often
towards the end of the show; on the hill it throws Ausrutscher at the leader and Bremsklotz at whoever stands
close behind. Example: Ana leads with 9,000, so Ben and Cem throw at her.

### Dead ends, crashes, edge cases

" Fix as found, in this build": what the simulation finds is fixed in this build, not only reported. A plain bug
(a crash, a screen that never comes, a broken rule) is fixed directly, with a test that failed first. A fix that
changes how a game plays goes to the user as a proposal before it is built.

Known before building, decided ("use proposal"): **Letztes Wort's host** gets 20 s to judge a buzzed answer.
When the time runs out, the round goes to the next player present and starts afresh, the same as when the
host's phone drops. Example: Ben hosts and Ana buzzes "Elefant"; Ben judges nothing within 20 s, so Cem takes
over with a fresh question. Today the host's verdict has no clock, and a host who stays connected but never
judges holds the show forever.

*My calls:*
- **Stuck:** the TV scene and every phone screen unchanged for 10 minutes of sim time while no clock on them
  runs, or a show past 6 hours of sim time. The report gives the seed, the step and the last scene.
- **Crash:** a panic anywhere in a show. It is caught, so the run goes on; the report gives the seed and the
  message.
- **Broken rules** the sim checks as it goes, each reported with its seed: a phone of a connected player left
  without any screen; a ranking at the end that misses a seated player or places someone twice; the hill
  ending without a player on the top step; points moving on the hill.
- **Replay:** any seed runs again alone, with a step-by-step log of what each bot saw and did.

### The report

Printed per player count and mix:
- shows finished, stuck, crashed;
- minutes for the whole evening and for each step: median, 90th percentile, longest; which steps fell out and
  why;
- the points: totals at the end; the share from questions, guest rounds and Stammpublikum; how far apart first
  and last stand before Gipfelsturm;
- Gipfelsturm: rounds to the top, guessings per hill, critical hits, power plays kept and thrown, and how often
  the winner started first, second and so on;
- every stuck show, crash and broken rule, with its seed.

### Where it runs

*My calls:*
- `cargo run --release -p mediagram-game --bin kopfnuss-sim -- [--shows 500] [--players 2,4,6,8]
  [--mix normal|messy|chaos] [--titles <file>] [--articles <dir>] [--replay <seed>]`, like the four simulators
  the crate already has.
- A test plays a handful of seeded shows of each mix, with the test material, and fails on any stuck show,
  crash or broken rule.

## Constraints

- The show to simulate is Gipfelsturm's: build on `feat/kopfnuss-gipfelsturm` (0.219.0, stacked on the power
  plays), or on main once both are merged.
- The answer method and the seed must not change any game's behaviour; every existing test stays green.
- The lobby's tempo is Normal unless a flag says otherwise; the length setting does not change the show.
- Files under 200 lines; never `cargo fmt` the game crates; Spieltisch's version line bumps in all five
  manifests; no plan references in code.

## Left to the builder

- The bots' exact numbers beyond the table above, and how each screen type is read (answer keys, the keypads,
  the tap sets, Letztes Wort's buzzer and host desk, Kritzelei's turn and the board's part).
- How a stuck show is cut short and how the report is laid out.
- Which engines answer the sim, as long as every game in the show either answers or is self-judged.
