# Nachtwache — Real-Time Hosted Horror Board Game

Branch `feat/nachtwache` (worktree `mediagram-nachtwache`, from `main` @ `8a9a5769`, Spieltisch `0.195.3`).
Origin inspiration: *Atmosfear: The Gatekeeper* (2005 DVD German edition, photographed in `/home/andre/Downloads/Nachtwache/`) and *AtmosFear – Der Herr der Schlüssel* (1991 VHS).
**Zero third-party IP**: own name (**Nachtwache**), own board art, own 6 realms, own 6 playable characters, own Host (**Der Nachtwächter**), own card texts & artwork.

## Core Decisions (user, 2026-11-22)

1. **Dedicated worktree**: `mediagram-nachtwache` on `feat/nachtwache` (keeps `mediagram-lebensweg-board` untouched).
2. **Two Editions on one shared rule engine & board graph**:
   - **Jugend-Edition (12+ · *Spuknacht*)**: Classic gothic-campy horror like the physical board game — moody moonlit crypt, eerie glowing runes, fun spooky monster archetypes, theatrical host.
   - **Erwachsenen-Edition (18+ · *Blutnacht*)**: Visceral survival-horror overhaul — blood-stained ritual ossuary, grotesque/creepy original creatures, darker & gorier card art/flavor, harsher Host taunts & decay stages.
   - Both editions share the exact same 86-stone board graph and core rules; the Edition selector swaps board textures/lighting, 6 playable characters, card art/flavor, and Host look/voice lines.
   - Both editions sit behind `Kids::Barred` (never shown when *Nur für Kinder* is active).
3. **Digital-First Adaptive Countdown Clock**:
   - Instead of a brittle hardcoded 49-minute linear DVD track, the Rust host drives an adaptive countdown clock that scales to Spieltisch's lobby **Dauer** (`Kurz`: 30 min · `Normal`: 60 min · `Lang`: 90 min) and **Tempo**.
   - **Zeitkarten** store relative time windows (`pct_start..pct_end` or `at_pct`), automatically formatted as real `MM:SS` countdown times on each player's phone.
   - Keeps the best **living-room social cards** (*Schrei „STOPP!“*, *Irres Kichern*, *Zahlen-Ablenkung*, *Fluch weitergeben*) with fast one-tap phone claim/confirm buttons, plus clean digital triggers for everything else.
4. **Concept-First Parallel Build**:
   - Research transcription → Characters (Teen + Adult) + Board topology/3D look + Card decks (JSON + Rust loader) → Interactive browser preview → User art-pilot sign-off → Card/Character artwork → Blender 3D board → Full Rust game loop + TV/Phone views.

## Reused Spieltisch Components

| Subsystem | Existing Module | Reuse in Nachtwache |
|---|---|---|
| Host, rooms, seats, absent house bot | `src/room.rs`, `src/host.rs`, `src/catalogue.rs`, `src/ask.rs` | 2–6 players, `Kids::Barred`, `Dauer` + `Tempo` scaling, `house_at` grace for absent phones |
| 3D TV Table & Lifecycle | `client/src/tv/table/` (`TvTableShell.tsx`, `table-shell.ts`, `stage-host.ts`, `tv-sound.ts`, `hud-label.ts`) | WebGL stage host, settings overlay, audio clock scheduler, zero HTML over canvas rule |
| 3D Thrown Dice | `client/src/tv/grand-allee/grand-allee-dice.ts` | Supports 1-die or 2-dice choice per turn (plus single-die duel / gravestone / Black Hole escape rolls) |
| Phone Controls | `client/src/phone/` (`ChoiceScreen.tsx`, `PhoneSheet.tsx`, `CardsDesk.tsx`) | Private key rack (hidden from TV!), private hand of Zeitkarten & kept Schicksalkarten, timed Host obedience (*„JA, MEIN WÄCHTER!“*) with unique `opens_at` per ask |
| Board Graph Pattern | `src/lebensweg/board.rs` | Typed tile graph in Rust (`src/nachtwache/board.rs`) |
| Card Single Source of Truth | `src/lebensweg/cards.rs` + `tools/lebensweg-cards/generate-card-images.mjs` | One JSON (`tools/nachtwache-cards/nachtwache-cards.json`) drives both Rust rules and Flux1/Nano Banana 2 card & character art |
| Blender 3D Board Pipeline | `tools/lebensweg-board/` + `blender` MCP | Procedural/sculpted circular 6-realm ritual stone board with PBR textures & Teen/Adult lighting rigs |
| Host Voice & Presence | Kopfnuss 3D/TTS showmaster pattern + ElevenLabs/Gemini TTS | State-driven short clips & 3D/portrait Host in the central Gate rather than a single linear 1-hour video |

## Phases

| # | Phase | Deliverables | Status |
|---|---|---|---|
| 1 | **Research & Photo Transcription** | [research/atmosfear-2005-from-photos.md](research/atmosfear-2005-from-photos.md): 86-stone board map, rules, 6 characters, all photographed Fate & Time cards | done |
| 2 | **Concept: Characters, Board & Cards** | [concept/characters-and-editions.md](concept/characters-and-editions.md), [concept/board.md](concept/board.md), `src/nachtwache/{board,cards}.rs` + tests, `tools/nachtwache-cards/nachtwache-cards.json`, [concept/nachtwache-preview.html](concept/nachtwache-preview.html) | done (ready for user review) |
| 3 | **Visual Style Pilot & Art Generation** | 17/17 Character & 4-stage Host portraits + 200/200 Card artworks (4 backs, 50 Fate × 2, 48 Time × 2) complete via `nano-banana-2` (balance `6,332`, floor `1,000`); contact sheets in `reports/` & wired in `concept/nachtwache-preview.html` | done |
| 4 | **3D Board Build (Blender + Three.js)** | Refined dual-edition Blender 5.3 boards (`visible_zf: 0`, 86/86 tiles, 6 per-realm shrines, sculpted emblems, gothic lancet tracery / fused Giger spine-ribcages) + Cycles-baked WebP unlit runtime GLBs (`board-teen.glb` 3.9 MB / `board-adult.glb` 5.5 MB, 4 draw calls each) wired into `client/src/tv/nachtwache/` | done |
| 5 | **Rust Game Loop & Host Director** | Full state machine (`rules.rs`, `host_director.rs`, `bots.rs`, `live.rs`, `live_config.rs`), `nachtwache-sim` Monte Carlo balance check across 2–6 players & Kurz/Normal/Lang, escalating Fear-draw finale, adaptive Time Card scheduler | done |
| 6 | **TV & Phone Views + Host Audio** | Three.js TV board (`TvNachtwache.tsx`, `nachtwache-stage.ts`, `nachtwache-hud.ts`) + central Gate 4-stage Host hologram + 3D dice + `PhoneNachtwache.tsx` private 6-color key rack, adaptive `MM:SS` Time Card hand & urgent obedience prompt | done (optional: German TTS voice clips) |
| 7 | **Catalogue Wiring & Playtest** | Registered `GameKind::Nachtwache` (`Kids::Barred`, 2–6 players, Dauer/Tempo scaled), moved from `UPCOMING` to `PLAYABLE` on the shelf, all Rust + TS tests & Vite production bundle passing | in progress (ready for live browser/phone playtest & version bump) |

## Open Checkpoints for User Review

1. **Character names & vibe**: Review the 6 Teen (*Spuknacht*) and 6 Adult (*Blutnacht*) characters + Host in `concept/characters-and-editions.md` (and `concept/nachtwache-preview.html`).
2. **Board topology**: Verify the exact 86-stone layout (49 outer + 18 spoke + 18 inner + 1 threshold) in the interactive preview.
3. **Card decks**: Confirm the curated Fate & Time card mix (including which living-room social cards to keep/tweak) before generating artwork.
4. **Art budget**: Approve a small style-pilot batch (e.g. 2 characters + 2 cards per edition) before generating full deck art.
