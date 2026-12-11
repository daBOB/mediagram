# Kopfnuss worlds and bumper films: design

Date: 2026-12-10. Decided with the user; his words are quoted where they set something. *My call* marks a proposal
he has not ruled on.

## Intent

"so the sim greenlights the game. lets start with building the 3d stages and bumper": the show plays, so now it
should look like a TV show from the first step to the last. Today four baked 3D sets carry Kopfnuss's own steps
(door hall, quiz studio, candy pyramid, winner stage); the ten guest rounds play on an opaque green layer with no
world, and four of the thirteen bumper films have a place. He asked for "everything whats missing and the new hill
of cubes".

## Goals

- A 3D world for every guest round, and the hill of cubes for Gipfelsturm.
- In the show, each guest round plays in its world: "1" — the opaque felt goes and the round's panels float as
  cards over the world, as Qual der Wahl's questions sit in the quiz studio.
- All thirteen bumper films of the show's order, each in its round's world.
- The round's name in every film called by the host's own voice: "we created the hosts voice. use the saved
  settings with elevenlabs".

## Non-goals

- Sound beyond the voice: the show sting stays as built ("the sound is fine", 2026-12-06).
- Worlds for games played on their own, outside the show: those keep their look.
- Hot Seat: not in the show's order, so no world and no film.
- Host lines during the rounds (another session's work).

## Anti-goals

- A world that drags the TV below 30 frames a second on the funstation: quality first, 30 fps is the floor
  (2026-11-07).
- A copyrighted picture, film or sound in git: the repo is public. Films and sound takes stay out of git, as the
  bumper kit already keeps them.
- Silently changing an approved look: the four sets, the walnut and the places approved before stay as they are.

## The worlds ("is correct", 2026-12-10)

**Amended the same day, after the first renders.** The first worlds were built as literal places and rejected: "the
stages are mostly ugly as hell. we are in a TV studio arena. for example the hot seat stage is awesome." The rule
since then: every guest round's stage is a **set in the TV studio arena**, in the Hot Seat stage's language: a dark
floor that takes light, ONE giant prop on a round riser with a glowing ring in the round's colour, one hard spot,
footlights, the house beyond as aisle lights in the dark. Approved as rendered ("yes much better", then "yes looks
good go on"): Kritzelei the pencil drawing on a sheet (mint), Spruchreif a potted pear tree with two tagged pears
and a basket (green), Poster-Raten the half-pasted billboard (blue), Grenzfall the barrier with its country sign
(red), Letztes Wort the speaker's chair beside the clock without hands (gold), Preisfrage the opened parcel on a
roller conveyor (amber), Eulenspiegel the wavy mirror with the owl (pink), Im Bilde the developing tray under a
safelight (deep red). Kept from the first renders: the chamber, the evening hall, the hill of cubes. The table
below is the first proposal; where it describes a place, read the prop named above.

| Step | World |
|---|---|
| Qual der Wahl | the door hall and the quiz studio, as now |
| Kritzelei | the desk with paper and lamp from its bumper ("looks good", 2026-12-06) |
| Gleich und Gleich, Der Reihe nach | his chamber: "place all characters in a chamber where little pieces flying around and chamber is connected to huge pipes" (mockup v2, verdict open) |
| Stammpublikum | the door hall in the evening (mockup, verdict open) |
| Spruchreif | a glasshouse orchard: the proverb halves hang like fruit and drop when ripe |
| Poster-Raten | a billboard wall at night: a paste-up crew pastes the poster strip by strip |
| Grenzfall | a border crossing: customs booth, barrier boom, the country shape on the barrier |
| Letztes Wort | a council chamber: horseshoe of desks, the chair moves seat by seat, a wall clock without hands |
| Preisfrage | a parcel depot: the article rides in on a conveyor in its opened box |
| Eulenspiegel | a hall of funhouse mirrors, an owl on a frame |
| Im Bilde | a darkroom under red light: the picture rises in the developing tray |
| Gipfelsturm | the hill of cubes stacked over its corner ("B is better", 2026-12-06): 20 steps |

In every world the players' avatars stand where the round's cards leave room, as in the quiz studio (my call; part
of what he approved).

**A beat per question ("1. beat per question"):** each world does one short move whenever its round brings the next
question, picture, set or proverb: a fruit drops, a strip is pasted, the barrier swings, the chair moves a seat, a
box rides in, a mirror wobbles, the tray ripples, a cube glows on the hill. The content itself stays on the round's
cards; the 3D learns only "the next one has come" (from the round's own scene, which already counts its items) and
carries no other game state, as the stage kit's rule says. Poster-Raten's card keeps revealing its poster in pixel
blocks; the paste-up strip is the world's beat beside it.

**Stammpublikum ("2. your pick"):** its votes play in the door hall in the evening, a second baked copy of the door
hall with the mockup's title boards and runners; its questions play in the quiz studio, as Qual der Wahl's.

## How it gets built (he picked "A": renders first)

1. **Renders for his look.** One quick still per world not yet seen: the seven new worlds, the chamber, the hill of
   cubes and the evening hall. Built in the stage kit with the TV's camera framing, 2–3 minutes
   each, shown together. Nothing is baked or filmed before his word on them; a world he rejects is redone and shown
   again.
2. **The sets.** Each approved world goes into the stage kit (`tools/kopfnuss-arena`, one `kn_set_<world>.py`) and
   is baked like the four sets: one atlas, drawn unlit, with the arena's light effects. The hill of cubes replaces
   the candy pyramid set and gets a climb spot on each of its 20 steps.
3. **The TV.** The arena shows the world of the step that runs: a guest round's world while the guest plays, the
   hill during Gipfelsturm. In the show only, the guest layer drops its felt; each of the ten round screens gets
   card styling that reads over a busy world. The same screens outside the show stay as they are. The 2D fallback
   hill (no WebGL) keeps its ten tiers.
4. **The frame rate.** On the funstation, every world with its round's screen on top: at or above 30 fps, measured
   before the films are rendered. A world below it is slimmed (geometry, atlas, effects) and measured again.
   *My call:* the funstation sets the budget, as the 3D games run there since 2026-11-15; on the TV box Kopfnuss
   falls back to its flat screens. The TV holds one world at a time, fetching the next before its step.
5. **The films.** Each world is the place of its round's bumper in the bumper kit (`tools/kopfnuss-bumpers`, one
   `place_<film>.py`): the same film move as the four drafts ("A carries", 2026-12-06), the walnut, the show
   sting. The name: the host's voice, ElevenLabs DiMario `DQ4rTqXxHr077oQgsA9D`, `eleven_v3`, German, stability
   0.5, no audio tags, checked by whisper as today. "Fragerunde" becomes "Qual der Wahl". Films render overnight
   (about an hour each at 1080p on this machine's CPU); the film check already built stays.
6. **Shipping ("3. yes").** The worlds and the card screens go out as soon as they are measured; a round whose film
   is not final yet shows its name card, as today, and each film joins the release once it passes the final check.
   The release guard is changed to check the films that exist instead of refusing a release until all are there.

*My call:* the walnut says the round's name with his mouth moving, then lunges and swallows it, now that the voice is
his (no objection when proposed).

## The thirteen films

`questions` (Qual der Wahl), `kritzelei`, `gleich-und-gleich`, `der-reihe-nach`, `stammpublikum`, `spruchreif`,
`poster-raten`, `grenzfall`, `letztes-wort`, `preisfrage`, `eulenspiegel`, `im-bilde`, `climb` (Gipfelsturm): the
`film` names of the show's steps. Places exist for `climb` (cube hill), `questions` and `kritzelei`; the other ten
are the new worlds.

## Constraints

- Builds on the show as it stands on `feat/kopfnuss-sim` (Spieltisch 0.220.0), stacked on Gipfelsturm and the power
  plays; merges in that order once main is free.
- Stage kit rules from before: no `bmesh.ops.create_uvsphere` (it numbers faces differently each run), rebake one
  set with `--rebake <Set>`, geometry QA before showing (clipping, holes, floating, z-fighting), renders opened at
  full size and judged before he sees them.
- Cycles runs on the CPU here (no GPU, no EEVEE in background).
- Texture formats the funstation decodes in hardware; avatars stay KTX2 UASTC.
- ElevenLabs: say so before spending more than 1,000 credits.
- Files under 200 lines; never `cargo fmt` the game crates; Spieltisch's version in all five manifests.

## Left to the builder

- Each world's layout, camera, light and where the cards and the avatars sit, within the approved idea.
- How the round screens become cards (panels, shadows, legibility over each world).
- How the arena loads the worlds (one file or several, when each is fetched).
- How each bumper's letters arrive in its world.
