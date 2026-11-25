# Lebensweg: the cards

Status: draft for the user's review · 2026-11-21 · Phase 4 · follows the 2021 edition (F0800), see `../plan.md`

## The decks

| Deck | Cards | A card carries |
|---|---|---|
| Aktion | 55 | title, one-sentence story, effect, picture |
| Beruf | 20 | title (the job), salary, bonus salary, "Nur mit Studium" on 10 of them, picture |
| Haus | 11 | title, price, selling price on red and on black, picture |
| Geldanlage | 4 | one per car colour, our six pay-out levels (10K, 20K, 20K, 30K, 40K, 50K; the original has five); no picture yet |
| Entscheidung | 10 | not a card: the two pictures of each life-decision screen (Start, Hochzeit, Nachwuchs, Lebensmitte, Vorruhestand), square; see `fields.md` |

**The card list is one file:** `crates/mediagram-game/tools/lebensweg-cards/lebensweg-cards.json`
(id, deck, title, story, effect, scene). The same file drives the pictures, so a card's text and its picture cannot
drift apart. All 86 titles, stories and scenes in it are a first draft the user has not reviewed.

## Rules for the texts

As for the fields (`fields.md`): title up to 3 words; story one sentence, at most 56 characters, no numbers (the TV and
phone add the effect line from the rules). Our own texts and motifs throughout, none the original's; warm, set on the
mountain. Checked by script on 2026-11-21: all 86 pass.

- **Aktion:** card *n* has the effect of row *n* in `../research/spiel-des-lebens-2021-ending-and-cards-from-photos.md`
  (amounts as read from the photos: unscaled, not yet checked against full-size crops; the rules phase sets them).
  "Stift" is written "Mitfahrer".
- **Beruf:** named by the job (user, 2026-11-22: "name the card to the job itself not to the place"; my first draft
  named the place), in the masculine form the original's cards use. Salary and bonus are the original's, card by card;
  the ten with the scroll ("Hochschuldiplom erforderlich") have `degree: true` and show **Nur mit Studium**. Checked by
  script against the photo transcription on 2026-11-22: 20 of 20 match.

  | Ours | Original | Gehalt | Bonus | Studium |
  |---|---|---|---|---|
  | Arzt | Arzt | 80.000 | 160.000 | ja |
  | Anwalt | Anwalt | 80.000 | 120.000 | ja |
  | Astronom | Wissenschaftler | 80.000 | 100.000 | ja |
  | Ingenieur | Ingenieur | 80.000 | 90.000 | ja |
  | Bürgermeister | Politiker | 70.000 | 140.000 | ja |
  | Tierarzt | Tierarzt | 70.000 | 110.000 | ja |
  | Pilot | Pilot | 70.000 | 90.000 | ja |
  | Steuerberater | Steuerberater | 70.000 | 80.000 | ja |
  | Meteorologe | Astronaut | 60.000 | 120.000 | ja |
  | Lehrer | Lehrer | 50.000 | 100.000 | ja |
  | Uhrmacher | App-Entwickler | 60.000 | 100.000 | – |
  | Koch | Koch | 60.000 | 80.000 | – |
  | Bergretter | Polizist | 60.000 | 70.000 | – |
  | Radiomoderator | Vlogger | 50.000 | 90.000 | – |
  | Skilehrer | Sportler | 50.000 | 70.000 | – |
  | Bergführer | Influencer | 50.000 | 60.000 | – |
  | Musiker | Musiker | 40.000 | 80.000 | – |
  | Holzschnitzer | Model | 40.000 | 80.000 | – |
  | Schauspieler | Schauspieler | 40.000 | 60.000 | – |
  | Schneider | Modedesigner | 40.000 | 50.000 | – |
- **Haus:** our own eleven houses on the original's price ladder.

## The pictures

User, 2026-11-21: "there we will create our game cards with images" (flux1.ai), then, from a rendered pilot sheet of
three styles and six models: **"A , nano banano 2 + board as template"**.

- **Look:** a macro photo of a model-railway diorama, with a Blender render of our Lebensberg as the reference
  picture, so trees, ground, road and light are the board's. Not picked: a painted 1950s postcard, a picture book.
- **Format:** 3:2 landscape (the picture on the card's front in `event-card-reveal-mockup.html`), 1264×848.
- **No words in a picture.** Title, story and effect are drawn by the game, so they stay sharp and can change.
- **Made with** `generate-card-images.mjs` beside the card list: model `nano-banana-2`, 10 credits a picture. The
  key is `FLUX_API_KEY` in the Spieltisch `.env`. The user's rule: stop when the balance would go under 1,000 credits;
  the script checks the balance before every request.
- **Where:** originals and `manifest.json` (prompt hash, generation id, credits) in `~/.cache/lebensweg-cards/pictures/`,
  out of git. The service deletes its copies after 30 days. Pilot: `~/.cache/lebensweg-cards/style-pilot-261121/`,
  sheet `../reports/lebensweg-card-pictures-style-and-model-pilot.jpg`.
- **Source of every picture:** AI-generated (Nano Banana 2 through flux1.ai) from our own scene texts; no third-party
  artwork. A store's AI-content question is answered from this line.

Found on the way: with the board render as reference the model copied game pieces into the cards (field discs, a STOP
disc with its word). The style text now forbids them by name. "No text" alone did not stop words on shop signs;
"signs show a picture only" did, mostly: three cards still came with a word and got "no signs" in their scene.
The reference also brings the Lebensberg itself into some backgrounds (the terraces, the palace on the summit): kept.

**State, 2026-11-21:** 86 of 86 pictures made and looked at one by one on the sheets
`../reports/lebensweg-cards-{aktion-01-20,aktion-21-40,aktion-41-55,beruf,haus}.jpg`. 14 were made twice (game pieces,
words, a car shaped like a real make). Credits: 147 for the pilot, 1,000 for the cards; 8,742 left of 9,889.
2026-11-22: Astronom, Meteorologe and Radiomoderator made again with the person in front (user: "yes redo the three with
the person"); Astronom twice (the first had a sign with a letter; it is kept in `~/.cache/lebensweg-cards/backup-before-job-names-261122/`).
40 credits; 8,702 left.

## Open

- [ ] The user's review of the 86 titles, stories and pictures (sheets in `../reports/`).
- [ ] Cars in the pictures can resemble real makes (model-railway cars do): Zaun umgefahren, Reise ans Meer, Moped verkauft, Schlösschen. To look at before release.
- [ ] Our own names for careers and houses on the original's numbers: proposed here, question 2 of the rules plan.
- [ ] Pictures for the fields that are not Aktion cards (STOPs, Baby, Zwillinge, Haustier, Zahltag) and the back of each deck.
- [ ] The card itself at TV and phone size: frame, type, where title, story and effect sit (phase 4's rendered sheet).
- [ ] Into the game: WebP at the size the TV shows, under `crates/mediagram-game/client/public/`.
