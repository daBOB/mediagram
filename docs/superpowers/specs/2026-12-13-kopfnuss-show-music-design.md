# Kopfnuss show music

## Why

Kopfnuss should sound like a TV show. Today it has stings, ticks, the walnut's lines, the studio
audience and the round films, but no music. The user wants instrumental tracks made with Krea, relaxing
ones and tense ones, each for its moment of the evening.

## Decided by the user (2026-12-13)

- **Music at certain moments only** ("A"), quiet in between, so the walnut and the stings stand out.
  Music all evening was ruled out.
- **The moments** ("yes"):

| Moment (show step) | Feel |
|---|---|
| Announcement, while everyone reads how the round goes (up to 45 s) | calm, light |
| Category pick | playful |
| Answer clock | thinking music with a pulse, fades out as the clock closes; the 3-2-1 ticks stay |
| Standings | short, upbeat |
| Hot Seat | heavy tension |
| Gipfelsturm finale | big, building tension |
| Stand-by pause (the stand-by picture) | lift music, the joke |
| End ceremony | fanfare |

- Made with Krea (ElevenLabs Music), instrumental.

## Non-goals

- No music under round films, fun facts or guest rounds (they bring their own sound).
- No music on the phones.
- No vocals.

## Constraints

- The repo is public: tracks stay out of git, in `assets/game-night/kopfnuss-music/` beside the walnut's
  lines, with a manifest recording model, prompt, take and date for each, staged into the client at release.
- The TV box: music plays through an `<audio>` element, as the board games' music does (decoding minutes of
  music into Web Audio holds ~77 MB on the box).
- The TV settings' music slider sets its level; the walnut's voice ducks it; a film stops it.

## Approaches

- **Chosen:** tracks made on Krea, picked by ear, played by the TV from the show step it already knows,
  through the existing music player. One sensible way here.
- Ruled out: decoding the music into the Web Audio engine (memory on the box); cues sent by the host (the TV
  already derives every sound cue from the step, so the host has nothing to add).

## Claude's calls (change any)

- Two takes per moment on a numbered listening page beside `sounds.html` in the progress report; the user
  picks by number before anything goes into the game.
- Model: ElevenLabs Music v2.5 with `force_instrumental`; open-ended moments (announcement, stand-by,
  Hot Seat, finale) get a seamless loop cut afterwards; answer-clock tracks run longer than the longest
  clock and fade at its close.
- All takes levelled to one loudness, matched to the board games' music, so the slider means the same in
  every game.
- The walnut ducks the music to about a third while he talks.

## Left to the builder

The exact mapping from show steps to moments, fade lengths, the loop points.
