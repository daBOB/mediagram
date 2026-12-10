# Kopfnuss Worlds and Bumper Films Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give every step of the Kopfnuss show its 3D world (ten new worlds, the evening hall, the hill of cubes), play each guest round as cards over its world with one beat per question, and make all thirteen bumper films with the host's voice.

**Architecture:** Each world is a set in the Blender stage kit (`tools/kopfnuss-arena`), baked to one atlas and exported as its own GLB with a short `Beat` animation; the TV's arena loads the world of the running step and the next one, picks it from the show step's title, and plays the beat when the guest round's counter moves. In the show the guest layer drops its felt and the round screens read as cards. The bumper kit (`tools/kopfnuss-bumpers`) builds each film in its round's world, with the host DiMario calling the name.

**Tech Stack:** Blender 5.x (Cycles on CPU), Python stage and bumper kits, three.js TV client (TypeScript/React, bun tests), ElevenLabs, ffmpeg, Rust game crate (unchanged rules).

**Spec:** `docs/superpowers/specs/2026-12-10-kopfnuss-worlds-and-bumpers-design.md`

## Global Constraints

- Base: `feat/kopfnuss-sim` (Spieltisch 0.220.0). Branch `feat/kopfnuss-worlds`, worktree `../mediagram-kopfnuss-worlds`. Merges after the power plays, Gipfelsturm and the simulation.
- Spieltisch 0.221.0 in all five manifests, bumped by pattern.
- **Amended 2026-12-10 after the first renders** ("the stages are mostly ugly as hell. we are in a TV studio arena. for example the hot seat stage is awesome", then "yes much better", "yes looks good go on"): the eight guest stages (Desk, Orchard, Billboard, Border, Council, Depot, Mirrors, Darkroom) are sets in the TV studio arena built on `kn_studio.py`: one giant prop on a riser with a glowing ring, footlights, the house in the dark; Chamber, Evening and Pyramid stay as first rendered. Where the next line describes a place, the approved prop stands for it.
- The worlds (first proposal, "is correct"): Doors and Quiz as now; Desk (Kritzelei, its bumper place); Chamber (Gleich und Gleich, Der Reihe nach: "place all characters in a chamber where little pieces flying around and chamber is connected to huge pipes"); Evening (Stammpublikum's votes: the door hall in the evening, title boards, runners); Orchard (Spruchreif: glasshouse, proverb halves hang like fruit and drop when ripe); Billboard (Poster-Raten: billboard wall at night, a paste-up crew pastes strip by strip); Border (Grenzfall: customs booth, barrier boom, the country shape on the barrier); Council (Letztes Wort: horseshoe of desks, the chair moves seat by seat, a wall clock without hands); Depot (Preisfrage: the article rides in on a conveyor in its opened box); Mirrors (Eulenspiegel: funhouse mirrors, an owl on a frame); Darkroom (Im Bilde: red light, the picture rises in the developing tray); Pyramid becomes the hill of cubes stacked over its corner, 20 steps; Winner as now.
- "1. beat per question": one short move per new question, picture, set or proverb; content stays on the cards; the 3D carries no other game state.
- Stammpublikum: votes in Evening, questions in Quiz.
- Avatars stand in every world where the cards leave room.
- No world baked or filmed before the user's word on its render (approach "A").
- 30 fps floor on the funstation with the round's screen on top; the TV box falls back to the flat screens; one world (plus the next) held at a time.
- Bumper voice: ElevenLabs DiMario `DQ4rTqXxHr077oQgsA9D`, `eleven_v3`, `language_code` `de`, `{"stability": 0.5}`, no audio tags; "Fragerunde" becomes "Qual der Wahl"; the walnut says the name with his mouth moving, then swallows it. Say so before spending more than 1,000 ElevenLabs credits.
- "3. yes": worlds and card screens ship when measured; a round whose film is not final shows its name card.
- Stage kit rules: no `bmesh.ops.create_uvsphere` (use `kn_common.add_sphere`); geometry QA (`qa_sets.py`) before any render is shown; renders opened at full size and judged first. Cycles on CPU only.
- No copyrighted picture, film or sound in git; films and sound takes stay in `assets/game-night/kopfnuss-bumpers/` (ignored). No device takeover on the funstation or a TV without the user's go.
- Files under 200 lines; never `cargo fmt` the game crates; a shell hook refuses commands containing `node_modules`, `dist`, `build`, `vendor` or `target` (run builds from scratchpad scripts).

## Review Focus

1. A show step whose world has not finished loading: the TV keeps the last world (or the plain background) and never shows a black or half-built set (Task 3 `a_world_not_yet_loaded_keeps_the_last_one`).
2. The beat on a round's first item and on a reconnect: a TV that joins mid-round does not replay a beat for every item already played (Task 4 `a_tv_joining_mid_round_plays_no_old_beats`).
3. A guest screen over a bright world (Orchard, Evening) or a dark one (Darkroom, Billboard at night): every text stays readable (Task 5 contrast check per world).
4. Two shows in one evening: the second show finds its worlds already loaded and loads none twice (Task 3 `a_world_loads_once_per_evening`).
5. A release with only some films final: the missing rounds show their name card and the release is not refused (Task 8 test).

---

### Task 1: Renders of every world for the user's look (stop for their word)

**Files:**
- Create: `crates/mediagram-game/tools/kopfnuss-arena/kn_set_{desk,chamber,orchard,billboard,border,council,depot,mirrors,darkroom}.py`; `qa_sets.py` (the `blender-asset-qa` checks on one set's collections: clipping, holes, floating parts, z-fighting, flipped normals; prints each finding, exits 1 on any; `blender -b kopfnuss-stages.blend --python qa_sets.py -- <Set>`)
- Modify: `kn_set_doors.py` (an `evening` variant: night light, lit title boards, red runners), `kn_set_pyramid.py` (the hill of cubes, 20 steps, from `tools/kopfnuss-bumpers/cube_hill.py`; `ClimbSpot_1`…`ClimbSpot_20`), `build_arena.py` (`SETS` and `STAGES` for every world; a `--preview <Set>` that renders one still from the set's stage camera without baking)

**Interfaces:**
- Produces: sets named `Desk, Chamber, Evening, Orchard, Billboard, Border, Council, Depot, Mirrors, Darkroom` (plus `Doors, Quiz, Pyramid, Winner`); each with collections `COL_<Set>_{Rig,Baked,FX,Cameras}`, a camera `Camera_<Set>` (a `STAGES` entry keyed by the set's name, so `kn_lighting.camera("Camera_" + stage, …)` names it) framed for 16:9 with the round's cards in mind, and player spots `<Set>Spot_1`…`<Set>Spot_8`.
- Produces: a beat for the nine guest worlds and the hill only, keyed as an action `Beat_<Set>` on props in `COL_<Set>_FX` (0.8–1.6 s, ends where it began): Desk a fresh sheet slides under the lamp, Chamber a burst of pieces from a pipe, Orchard a fruit drops, Billboard a strip is pasted, Border the barrier swings, Council the chair moves a seat, Depot a box rides in, Mirrors a mirror wobbles, Darkroom the tray ripples, Pyramid a cube glows. Doors, Quiz, Evening and Winner get none (*ruling:* Kopfnuss's own steps already move through their own cards; the spec's beats are the guest rounds' "next one").
- Sphere geometry only through `kn_common.add_sphere` / `kn_common.ball`.

- [ ] **Step 1:** Build each new set (geometry, materials from `kn_library`, lights, world) so `blender -b --python build_arena.py -- --preview <Set>` renders `~/.cache/kopfnuss-arena/worlds/<set>.png` at 1920×1080 in under 5 minutes.
- [ ] **Step 2:** Run `qa_sets.py <Set>` on every new set and the hill. Expected: exit 0, no findings (fix and rerun until so).
- [ ] **Step 3:** Render all eleven stills (the nine new sets, Evening, the hill) and a contact sheet `~/.cache/kopfnuss-arena/worlds/sheet.jpg`; open each at full size and judge it first.
- [ ] **Step 4:** Commit the kit (`feat(arena): eleven new Kopfnuss worlds for the look check`), then **stop**: show the user the sheet and the stills. Redo and show again any world they reject. Record their words verbatim in the ledger. Nothing in Tasks 2–9 starts before their word.

### Task 2: Bake the sets, one GLB per world

**Files:**
- Modify: `tools/kopfnuss-arena/kn_export.py` (`export_world(path: str, set_name: str)`: one GLB per set, with its `Beat_<Set>` action where it has one), `build_arena.py` (`--bake` writes `client/public/kopfnuss/world-<set>.glb`, set name lower-case, for every set; the old `kopfnuss-arena.glb` goes)
- Test: `client/tests/kopfnuss-arena-assets.test.ts` (today reads `kopfnuss-arena.glb`)

- [ ] **Step 1: Change the asset test first:** for each of the fourteen sets, `world-<set>.glb` exists, holds `Set_<Set>`, its camera(s) and `<Set>Spot_1…8` (the four old sets keep their old camera and spot names), `world-pyramid.glb` holds `ClimbSpot_1…20`, and the ten sets with a beat carry an animation named `Beat_<Set>`. Run `bun test tests/kopfnuss-arena-assets.test.ts`. Expected: FAIL (files missing).
- [ ] **Step 2:** `blender -b --python build_arena.py -- --bake` (whole build; later `--rebake <Set>`). Expected: fourteen `world-<set>.glb` files, each under 3 MB, atlases WebP as today; the asset test passes.
- [ ] **Step 3:** Render Doors, Quiz and Winner from their baked files and compare with `~/.cache/kopfnuss-arena/stage-renders-2026-11-24/`: no visible change (the Pyramid is the new hill, so it has nothing to match).
- [ ] **Step 4:** Commit `feat(arena): every Kopfnuss world baked into its own file`.

### Task 3: The TV shows the world of the running step

**Files:**
- Modify: `client/src/tv/kopfnuss/arena-view.ts` (the world per step), `arena-engine.ts` (load per world), `arena-cast.ts` (spots per world, 20 climb spots)
- Test: `client/tests/kopfnuss-arena-view.test.ts`, `client/tests/kopfnuss-arena-worlds.test.ts`

**Interfaces:**
- Produces: `type ArenaSet = "Doors" | "Quiz" | "Pyramid" | "Winner" | "Evening" | "Desk" | "Chamber" | "Orchard" | "Billboard" | "Border" | "Council" | "Depot" | "Mirrors" | "Darkroom"`; `ArenaView` gains `set: ArenaSet`, `camera: string` (the camera object's name: `Camera_<Stage>` for the six existing stage kinds, `Camera_<Set>` in the new worlds), `beat: number` (Task 4), `next: ArenaSet | null`.
- Produces: `worldOfPart(part: string, stage: KopfnussStage["stage"]): ArenaSet | null` from `KopfnussScene.part` (Qual der Wahl → Doors for pick/resolve, Quiz for question/reveal; Stammpublikum → Evening for pick/resolve, Quiz for question/reveal; Kritzelei → Desk; Gleich und Gleich, Der Reihe nach → Chamber; Spruchreif → Orchard; Poster-Raten → Billboard; Grenzfall → Border; Letztes Wort → Council; Preisfrage → Depot; Eulenspiegel → Mirrors; Im Bilde → Darkroom; Gipfelsturm → Pyramid; `fact`/final → Winner); `null` during a bumper (the film covers the screen, the last world stays).
- The next world: the TV knows no show order; a `bumper` stage names the coming step in its `title`, so `next = worldOfPart(bumper.title, "pick")` while a bumper plays, and the engine starts its fetch then (5.8 s ahead).
- Produces: `class WorldCache { want(sets: ArenaSet[]): void; get(set: ArenaSet): THREE.Object3D | null }` loading `/kopfnuss/world-<set>.glb` at most once per page, holding the running world and the next one and disposing the rest (`disposeTree`).
- Produces: `canvas.dataset.fps`, the frames drawn in the last whole second, updated once a second (Task 6 reads it).
- The hill: 3D climbers stand on `ClimbSpot_<step>` for steps 1–20 (no `slabOf`); the 2D fallback keeps `slabOf`.

- [ ] **Step 1: Write the failing tests**

```ts
test("each step of the show plays in its world", () => { /* worldOfPart for all 14 titles; Stammpublikum's vote → Evening, its question → Quiz */ });
test("a bumper names the next world", () => { /* bumper titled "Spruchreif" → view.next "Orchard", view.set unchanged */ });
test("the hill stands on its own 20 steps in 3D", () => { /* hill climber on step 13 → spot "ClimbSpot_13", set "Pyramid" */ });
test("a world not yet loaded keeps the last one", () => { /* WorldCache with a pending load: get("Orchard") null; the engine keeps drawing the last shown set */ });
test("a world loads once per evening", () => { /* want(["Orchard"]) twice → one fetch; want(["Border"]) then disposes neither the running nor the next */ });
```

- [ ] **Step 2: Run, expect FAIL** — `cd crates/mediagram-game/client && bun test tests/kopfnuss-arena-view.test.ts tests/kopfnuss-arena-worlds.test.ts`.
- [ ] **Step 3: Implement** per the Interfaces.
- [ ] **Step 4: Run** the tests and `bun run typecheck`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(client): the Kopfnuss TV plays each step in its world`.

### Task 4: One beat per question

**Files:**
- Create: `client/src/tv/kopfnuss/arena-beat.ts`
- Modify: `arena-view.ts` (`beat` from the guest scene), `arena-engine.ts` (play `Beat_<Set>` once per new beat)
- Test: `client/tests/kopfnuss-arena-beat.test.ts`

**Interfaces:**
- Produces: `beatOf(scene: KopfnussScene): number` — in a `guest` stage the guest scene's `round` (quiz, poster, tap_set, letztes_wort, preisfrage, buzz_round) or `turn` (kritzelei); in the `hill` stage its `round`; 0 otherwise. `class BeatPlayer { next(beat: number): boolean }` — true when the beat moved forward since the last call, false on the first call (a TV that joins mid-round plays no old beats) and when it falls back to a lower number (a new round starts quietly).

- [ ] **Step 1: Write the failing tests**

```ts
test("a new question is one beat", () => { /* BeatPlayer: next(1) false (first look), next(1) false, next(2) true */ });
test("a tv joining mid-round plays no old beats", () => { /* first next(5) false, then next(6) true once */ });
test("each guest kind counts its own items", () => { /* beatOf for a guest scene of each kind (round or turn) and for the hill (round); 0 for a question step */ });
```

- [ ] **Step 2–4:** Run to fail, implement (the engine plays the GLB's `Beat_<Set>` clip once with `THREE.AnimationMixer` when `next` is true, never under reduced motion), run to pass.
- [ ] **Step 5: Commit** `feat(client): each Kopfnuss world moves once per question`.

### Task 5: The round screens as cards over their world

**Files:**
- Modify: `client/src/tv/kopfnuss/kopfnuss.css` (`.kn-guest` without felt), a `kopfnuss-guest-cards.css` with the show-only card rules for each guest screen root (quiz, poster, tap set, Letztes Wort, Preisfrage, buzz round, Kritzelei)
- Test: shots on the dev host

- [ ] **Step 1:** With the dev host jumping to each guest step (a look-only `KOPFNUSS_FROM`, never committed, as for Gipfelsturm's look), shoot every guest round over its world at 1600×900.
- [ ] **Step 2:** Check each shot: every text readable (contrast at least 4.5:1 against what is behind its card), no card over an avatar's face, nothing cut at the edges. Fix and reshoot.
- [ ] **Step 3:** The same games played on their own keep their felt (shoot one standalone Spruchreif).
- [ ] **Step 4: Commit** `feat(client): guest rounds play as cards over their worlds in the show`.

### Task 6: Frame rate on the funstation (needs the user's go)

- [ ] **Step 1:** Ask the user for the funstation sitting; without their go, stop here and go on with Task 7.
- [ ] **Step 2:** With the go: install the branch build, play each world with its round's screen on top for a minute, reading `canvas.dataset.fps` (Task 3) every few seconds. Expected: at or above 30 fps everywhere.
- [ ] **Step 3:** A world below 30 fps: halve its atlas, cut its geometry or its effects, rebake, measure again. Put the funstation back on its former build afterwards.
- [ ] **Step 4:** Ledger the numbers per world; commit any slimming as `perf(arena): <world> holds 30 fps on the funstation`.

### Task 7: Thirteen bumper places, the host's voice, drafts (stop for their look)

**Files:**
- Create: `tools/kopfnuss-bumpers/place_{gleich_und_gleich,der_reihe_nach,stammpublikum,spruchreif,poster_raten,grenzfall,letztes_wort,preisfrage,eulenspiegel,im_bilde}.py` (each builds its film's place from its world's `kn_set_<world>.py`)
- Modify: `bumper_rounds.py` (all thirteen films; `questions` → "Qual der Wahl"; `hot-seat` stays in `ROUNDS` but out of the show's thirteen), `bumper_sound_takes.py` (the host's voice; the request also sends `language_code: "de"`), `bumper_timeline.py` (`talk(t: float, said_s: float) -> float`, the jaw's opening 0–1 while the name is said), `bumper_film.py` (keys the jaw from `talk` before its own lunge keys; `said_s` from the take's length in `sound/manifest.json`), `place_climb.py` (the hill from the stage kit's Pyramid)
- Test: `tools/kopfnuss-bumpers/test_bumper_rounds.py`, `test_bumper_sound_takes.py`, `test_bumper_timeline.py`

- [ ] **Step 1: Write the failing tests**

```python
def test_every_film_of_the_show_has_a_round_and_a_place(): # the 13 `film` names of kopfnuss_show.rs SHOW (read from the file), each in ROUNDS with a place module that exists
def test_the_question_rounds_are_called_qual_der_wahl(): assert ROUNDS["questions"][0] == "Qual der Wahl"
def test_the_name_is_called_in_the_hosts_voice(): assert (VOICE_ID, MODEL, SETTINGS) == ("DQ4rTqXxHr077oQgsA9D", "eleven_v3", {"stability": 0.5})
def test_the_mouth_moves_while_the_name_is_said():
    assert talk(VOICE_S - .1, 1.0) == 0                                   # VOICE_S = 1.87 s
    assert max(talk(VOICE_S + i / 30, 1.0) for i in range(30)) > .3
    assert talk(VOICE_S + 1.0 + .2, 1.0) == 0                             # shut again before the lunge
```

- [ ] **Step 2–4:** Run to fail (`cd tools/kopfnuss-bumpers && python3 -m pytest -q`), implement, run to pass.
- [ ] **Step 5:** Make the thirteen voice takes (`uv run --with faster-whisper python bumper_sound_takes.py <film> --again` for the three old films): whisper must hear each name. Expected cost well under 1,000 credits; say so first if not.
- [ ] **Step 6:** Render all thirteen drafts (`make-bumper.sh <film>`, 540p) and a reel; judge them first; commit the kit (`feat(bumpers): every round's film in its world, named by the host`).
- [ ] **Step 7: Stop:** show the user the reel. Finals (Task 9) start after their word.

### Task 8: A release ships the films that exist

**Files:**
- Modify: `scripts/stage-kopfnuss-bumpers.sh` (`FILMS` lists all thirteen; a missing film is skipped with a line on stderr, a film that exists must pass `check_bumper_films.py`)
- Test: `tools/kopfnuss-bumpers/test_bumper_film_files.py`

- [ ] **Step 1: Write the failing test** `test_a_release_with_some_films_ships_those_and_skips_the_rest`: a films folder with two of the thirteen → the script exits 0, copies those two, names the eleven missing on stderr; one broken film → exit 1.
- [ ] **Step 2–4:** Run to fail, implement, run to pass.
- [ ] **Step 5: Commit** `feat(release): a Spieltisch release ships the Kopfnuss films that are final`.

### Task 9: Final films overnight, version, changelog

- [ ] **Step 1:** `make-bumper.sh <film> --final` for the thirteen (1080p, about an hour each, run overnight in the background); `check_bumper_films.py` on each; they go to `assets/game-night/kopfnuss-bumpers/films/` (not git).
- [ ] **Step 2:** Spieltisch 0.221.0 in the five manifests; changelog entry: the worlds, the cards, the beats, the thirteen films, the release rule.
- [ ] **Step 3: Run** `cargo test -p mediagram-game`, client `bun test` and the build script, the kit's `pytest`. Expected: all pass (the line-limit test only on files the branch did not touch).
- [ ] **Step 4:** Update the progress report (pictures of the worlds and a still of each film) and copy it to the share.
- [ ] **Step 5: Commit** `chore(game): Spieltisch 0.221.0`.
