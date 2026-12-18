# Kopfnuss intro stage

The show opens with the approved 30 s intro film, then cuts to the live studio, where the players walk in one at a
time after Walter Nuss.

User, 2026-12-18 23:02: "now build the intro stage in the game". The two answers:
- walk-in set: "New staircase set": the film's staircase, portal and rings rebuilt as a baked 3D world. The user
  sees renders before it goes in.
- entrance: "Sven calls the avatar": Sven's line naming the avatar, the typed name big on screen, a band sting
  and a cheer, and the portal lit in the player's colour.

Earlier decisions (spieltisch memory `kopfnuss-stage-overhaul-mockups`): the players walk in one by one after the
walnut; the audience sits only behind the cameras; Sven is the announcer; "boing" and cartoon sounds are out.

Branch `feat/kopfnuss-intro-stage`, worktree `~/Workspace/mediagram-kopfnuss-intro`.

## Flow

```
show start ─► Intro: film 30 s ─► walk-in (one player per beat, seat order) ─► hold ─► practice/announce/step 0
```

- The host times everything (`Stage::Intro { walk_from, ends_at, order }`). The TV never holds the show up.
- Phones: "Schaut auf den Fernseher" (as under a bumper).
- TV, before `walk_from`: `/kopfnuss-intro/intro.mp4` full screen, through the bumper's film player and its rules:
  a page that comes in late, or cannot play the film, shows a "Kopfnuss" card instead of a cut-off film.
- TV, from `walk_from`: the arena in the new `Entrance` world. The walker appears in the portal (lit in their
  colour), runs down the stairs (`Run_03`) to their ring and cheers (`Cheer_With_One_Hand_Up`); the players who
  already came in stand on their rings (`Idle_15`). Walter Nuss hovers beside the foot of the stairs, above the
  heads. HTML card under the rings: "Und hier kommt …" plus the typed name, edged in the player's colour.
- Sound per walker: Sven calls the avatar ("Und hier kommt … der Fuchs!", 22 lines), the band sting, the cheer.

## Phases

- [x] 1 Set: `kn_set_entrance.py`, baked `world-entrance.glb` (camera moved back and down after the first live
      shots cut the rings off). The user's verdict comes on the live shots of phase 6, not on a Blender still.
- [x] 2 Host: `Stage::Intro`, config `intro_ms`/`walk_ms`/`walk_hold_ms` (0 = no intro), protocol, phone view,
      tests
- [x] 3 TV: intro film part, Entrance world in the arena (view kind `entrance`, walk choreography, portal glow,
      host place), name card
- [x] 4 Sound: Sven's 22 avatar lines (ElevenLabs, whisper-checked), sting + cheer reused from the bumper/intro
      takes; played on the TV at each walker's beat
- [x] 5 Shipping: film and sounds in `assets/game-night/kopfnuss-intro/` (outside git), staged into the app by
      `scripts/stage-kopfnuss-intro.sh` (run by the release); Spieltisch 0.245.0; `scripts/check.sh`
- [ ] 6 Look in the real game (preview page, a room of 6), screenshots for the user; merge to main when approved

## Not in scope

No walk clip for the avatars (`Run_03` slowed is the jog); no skip button; no new music (bigband stays in the film).

## Results (2026-12-18)

- Walk beat 4.5 s (`walk_ms`), the sound's length: hit at 0, Sven from 0.25 s, the cheer from 2.6 s, faded by 4.5 s.
  Six players: 31.5 s for the film (30 s, and time for a TV still loading the worlds to start it) + 27 s walk-in + 2.5 s hold.
- Look page (no host, frozen clock `?t=<ms after the film>`): `~/.cache/kopfnuss-arena/walk-in-2026-12-18/look/`
  (`bun serve.mjs`, `shoot.sh <out> <t>...`). Shots in the session scratchpad, `walk2/`.
- Not yet seen: the real TV box (frame rate of the staircase with six runners), the sound on the TV, a real game
  from the lobby.

## Sound provenance

- Sven's calls: ElevenLabs, voice `Tsns2HvNFKfGiNjllgqo`, `eleven_v3`, made by
  `~/.cache/kopfnuss-arena/walk-in-2026-12-18/make_calls.py`, each checked by Whisper (`check_calls.py`);
  bodybuilder and samurai retaken in normal case after Whisper misheard the shouted takes.
- Hit: the first 0.55 s of `bumper-pilot-2026-12-06/sound/sting-show-2.mp3`. Cheer: `intro-2026-12-13/sfx/cheer.mp3`.
- Mix: `mix_walk_in.py` there, -16 LUFS.
