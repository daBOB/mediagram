# Controller build: review, fixes and every call made (2026-12-11)

Branch `feat/kopfnuss-controller` (worktree `../mediagram-kopfnuss-controller`), Spieltisch 0.222.0, on top of
`feat/kopfnuss-worlds`. Ten of ten plan tasks done. Rust suite 1114 passed, client suite 414 passed, clippy and
tsc clean. Nothing was seen on a real phone or in either app.

## Independent review

One fresh reviewer read the whole branch (0b6a8b53..fdd90d59). No critical finding. Six important ones and one
plan question, all fixed, each with a test that failed first:

| Finding | Fix | Test |
|---|---|---|
| A browser page held upright was sized in `vh`: its right end (the answer keys) lay under a phone browser's toolbar | sized by the visible window (`dvh`) | `a turned page is as long as the window that is visible` |
| Tapping on through the last ice could lock an answer the player had not read | taps in the 0.4 s rest count for nothing, also not as half a double tap | `tapping on through the last layer answers only with two taps made after the rest` |
| The apps lost the sideways hold after a trip to the background, and dropped it on every screen | one shared hold that is retaken when the page shows again | `the hold on the screen is taken again when the app comes back` |
| Keys under ice stayed in their dark, unlit colours | the kept ice sheet follows the key's colours | `a key that lights up gets a new sheet of ice` |
| The grip read "0 Punkte" through nine of fourteen steps (a guest round counts from zero) | the grip shows the show's total | `the_grip_keeps_showing_the_show_total_through_a_guest_round` |
| The TV's practice round still taught "a power play before every question" | new line, see rulings | none (a sentence) |
| Plan question: a seated player whose phone slept at the deal got no power play for the round | everyone at the table is dealt to; who joins later waits | `a_phone_that_is_away_at_the_deal_still_gets_its_power_play` |

## Calls that change what players see or do

Each is the builder's, not the user's. Cost if wrong in brackets.

1. The frame is fluid, not a scaled picture: grip and answer block keep their share of the width on any phone. (a rework of the frame's CSS if the exact 820 × 378 ratio is wanted)
2. A buzz round shows the round buzzer and a small "Passe" key under it, because the game offers both. (one line of CSS)
3. Under a power play the four keys leave a little more room between them (2 % instead of 1.5 %) and are drawn as plain boxes with one touch layer over them. (nothing)
4. A freed key's rim lights up under every power play, not only in the dark. (nothing)
5. The goo stands still except for its drips; the reference page's slight wobble is gone, to keep phones fast. (the wobble)
6. Ice smears the answer by shrinking and enlarging the key's picture, since iPhones before iOS 18 cannot blur a canvas. (a few lines)
7. Practice round and vote wording: Eiszeit reads "Eis auf jedem Knopf"; the practice says to tap the ice eight times a layer and to cut the ropes one after the other. (a wording change)
8. The practice round's line on the TV now reads "Jede Quizrunde bringt dir ein Power-Play. Wirf es vor einer Frage auf jemanden oder heb es dir auf." (one sentence)
9. The simulation's bots throw at one vote in three. (figures in the simulation's report)
10. Rearranged for the wide glass: lobby (a guest's token and name hidden, the grip shows both), Gleich und Gleich, Der Reihe nach, the number keypads, Letztes Wort, the card desk. (CSS per screen)
11. Flüchtig and Nachtwache are not rearranged; they scroll inside the glass. (their players scroll on a low screen)
12. Stick and wheel pads play on the glass beside the grip; the wheel's three words are smaller. Aim and throw stay upright without a frame. (a touch mapping if a pad game is ever allowed in a browser held upright)
13. The phone vibrates shortly on a tap on ice, a broken layer and a cut rope, through kinds both apps already know. (nothing)
14. Everyone at the table is dealt a power play, also a phone that is away at that moment. (a player who left for good holds one nobody throws)
15. The grip shows the show's total through a guest round; the round's own screens keep the round's score. (one field on the wire)
16. Three empty bag slots and "Punkte" show on the grip in every game, also those without power plays or real points. (hide them per game)
17. A vote's 12 seconds now hold up to three taps (category, power play, target). (a rushed throw if too short)

## Calls about how the code is built

None changes behaviour. Cost if wrong: a file to move or a test to add.

- Test placement: the dealing rules are pinned in `kopfnuss_tests.rs` and `kopfnuss_picks_tests.rs`; `kopfnuss_power_tests.rs` and `kopfnuss_hill_tests.rs` needed no change.
- File splits for the 200-line rule: `kopfnuss_votes.rs`, `PhoneScreens.tsx`, `choice-screen.css` + `choice-keys.css`, six `phone-frame-*.css` files, `power/lifted.ts`.
- `useLandscape(pad)`: a pad holds the phone itself; the earlier `screenKey` argument was wrong and is gone (review).
- The frame's tests check its pure parts, since the client has no component-rendering tests; Task 9 added no unit test (stylesheets, checked by picture).
- `Ice.tap` takes where the tap fell, `Ice` has `hits()` and `broke()`; `DoubleTap` got `wasTap` and `forget`; one rope a stroke is kept by a set of touches that have cut; `PowerState.cutAt`; `cracksFor` starts at the tap; canvas units for rects, answer-area units for ropes; the slime's field on a grid 192 wide.
- In Task 5 the old painters drew the ice as a flat cover so the suite stayed green until Task 6 removed them.
- `hint()` and `how()` are the plan's "hints"; the bots' vote is `throw` and `at_whom`.
- Looks were taken in the real game with two phone pages and in a stand-in page, at 820 × 378 and 667 × 375.
- The reference pages are on main (b931c4e5); the report's six other screens are the lobby (667 wide), Der Reihe nach, the price keypad, Letztes Wort twice and a card desk.

## Deferred minors (not fixed)

- A cancelled touch counts as a lift under a power play (inherited).
- A Stammpublikum that falls out for lack of material still deals its power play.
- The answer seen through one layer of ice is one unwrapped line without its mark; 20 characters or more are cut.
- On a turned browser page the grip can sit under a camera cutout; no notch was tested.
- 30 frames a second on a phone is unproven (3.9 ms a frame on the dev machine only).
- Up to 40 ice sheets (about 1 MB each) are kept across questions.
- Dead and repeated code: `turned`, `.frame-glass`, `keyGrid().rows`, four copies of one small random generator.
- No fallback where container query units or canvas `roundRect` are missing (iOS 15, Firefox before 112).
- In the frame the banner and the toast share one spot.
- The planned whole-show test (every bag at most three at every vote) is covered by a narrower one.
- Dreifelder, Letztes Wort and Zündstoff keep their score off their outcome screens, and the grip shows it anyway.

## Owed

- A sitting with real phones: both apps holding sideways across lock and unlock, an iPhone in Safari held upright, a notch, Glibber with Lichtkegel for frame rate, the join form with a keyboard, the pads with the grip under the thumb, scrolling on a turned page.
- The user's word on how the goo looks.
- Host voice takes or films that may speak the old dealing rule: check when the voice work lands.
- Merge, in order: power plays, Gipfelsturm, simulation, worlds, controller. The main checkout has uncommitted changes to files this branch touches (`PhoneApp.tsx`, `PhoneScreen.ts`, `protocol_phone.rs`, `room_views.rs`, `game.rs`, the manifests): expect conflicts.
