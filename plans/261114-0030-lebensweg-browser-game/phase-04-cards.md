# Phase 4 — Cards

Status: in progress · After phase 3

**2026-11-21, on the 2021 edition:** the decks are now 55 Aktion, 20 Beruf, 11 Haus (and 4 Geldanlage). First draft of
all 86 cards with a picture each: `concept/cards.md`, list in `crates/mediagram-game/tools/lebensweg-cards/`. The look
of the pictures is the user's pick (diorama, Nano Banana 2, our board as reference). The context and checklist below are
the 2000 edition's and stay until the rules are redone (phase 1).

## Context
`src/lebensweg/cards.rs`: 9 careers (perk, degree), 9 salaries (pay, taxes), 9 houses (price, insurance),
9 stocks (1–9), 25 + 7 life tokens (650,000 + 160,000). The values are fixed by the balance and the names are
ours; texts and looks are not done.

## Deliver: `concept/cards.md` and rendered card designs
- [ ] Career: name, its perk in one sentence a player understands at the table, degree mark, picture.
- [ ] Salary: pay and taxes.
- [ ] House: name, price, insurance, and the miniature that stands on the board once it is bought.
- [ ] Stock: the number it pays out on.
- [ ] Life token: achievement and value. Open: do the values stay hidden until the end, as in the original?
- [ ] Where each card shows: phone (own cards in the Sheet), TV (drawing, choosing between 2–3, swapping, stealing).
- [ ] One rendered sheet: one card of each kind at TV and phone size, opened; user picks.
- [ ] **Event card** (user, 2026-11-20: "many fields are where a get event cards. we need a screen to reveal that
      card during the game"): every field's title, story and effect (`concept/fields.md`) is a card the TV turns
      over when a car lands. **Second proposal (2026-11-22), on the 2021 deck, waiting for the user's verdict:** an
      Aktion field turns over the top card of the deck: the AKTION back lifts off the field, the front shows the card's
      picture beside its title, handwritten story and effect, then the card flies to the account. A card that needs
      someone moves aside: "von einem" (the player picks who pays, on the phone), "Dreh × 10.000" and "Rot oder
      Schwarz" (the approved spinner, the drawn row wins on the card), "alle drehen" (everyone spins on their own phone
      at once, the highest wins), A or B (the phone, like the decision screens). The phone shows the same card up
      close, and the question if it has one. `concept/event-card-reveal-mockup.html`
      (`?view=tv|phone&card=09|01|33|37|41|45&step=lands|open|act|booked`), sheets
      `reports/lebensweg-event-card-reveal-mockup.jpg` and `reports/lebensweg-event-card-reveal-cards-that-ask-mockup.jpg`.
      The first proposal (2026-11-20, a postcard with a crop of the board instead of a picture, before the 2021
      deck) was never picked; it and its sheet `reports/lebensweg-event-card-reveal-tv-mockup.jpg` are superseded,
      backup in `~/.cache/lebensweg-cards/backup-card-reveal-261122/`.
      A tie when all spin (user, 2026-11-22, shown card 42: "1, yes"): only the tied players spin again, until one is
      highest; `?card=41&step=act&tie=1|2`, sheet `reports/lebensweg-event-card-reveal-tie-mockup.jpg`; the tie
      screen approved ("yes, looks good").
      Open: a card that asks takes longer than the bots' 3 s (phase 5 measures it).
