# Phase 05 — Look and avatar clips (user gates)

**Priority:** any time; must finish before phase 07 builds scenes. **Status:** todo.

Spec: § Decided by the user (avatars; *"nano banano 2 + board as template"*), § The four minigames → Avatar moves. Three user gates in this phase; nothing is spent or built past a gate without the user's answer.

Background: avatars are made in Meshy (`.trail/learnings/2026-11-08-game-night-3d-avatars-made-in-andre.md`), live in `assets/game-night/avatars/<id>/`, and reach the TV through `game/tools/make-ceremony-avatars.mjs` (clip `KEEP` list at `:30`) and `game/tools/slim-avatar-for-tv.mjs`; the funstation serves them from `android/spieltisch/src/main/assets/game-avatars/` (generated) via `GamePageClient.kt:27`. The TV loads them with `loadAvatar` (`game/client/src/tv/ceremony/ceremony-avatar.ts:64`). Zündstoff's clip work and its skeleton-size fix are the precedent: `docs/superpowers/specs/2026-11-15-zuendstoff-3d-design.md`, `game/client/src/tv/zuendstoff/zuendstoff-circle.ts:19`.

---

### Task 1: Look images (gates 1 and 2)

- [ ] **Step 1 — Gate 1:** ask the user which board is the template (e.g. Grand Allee's golden-hour board, the Lebensweg board, Kopfnuss's stage) and get a screenshot of it.
- [ ] **Step 2:** Write one image prompt per minigame (Wiesenlauf, Krähenschreck, Hufeisen, Seifenkiste): the board screenshot as the reference image for style and light, the scene from the TV camera's view, avatars in place, no text. Show the prompts and the cost (Nano Banana 2 image-to-image, 4 images, plus any retries) and wait for the yes.
- [ ] **Step 3:** Generate with Nano Banana 2; save to `plans/261122-0006-motion-controller-spielwiese/reports/look/` with the prompts beside them.
- [ ] **Step 4 — Gate 2:** show the images; the user picks or asks for changes. Record the pick and their words in `reports/look/README.md`.
- [ ] **Step 5:** Commit `docs(plan): Spielwiese minigame look`.

### Task 2: Run and sit-and-steer clips (gate 3)

- [ ] **Step 1:** In Meshy's animation library (`meshy_list_animations`), pick one run cycle and one seated steering/driving loop; note their action ids.
- [ ] **Step 2 — Gate 3:** show the two picks and the cost: 22 avatars × 2 clips × 3 credits ≈ 132 credits (check the current balance and price). Wait for the yes.
- [ ] **Step 3:** Animate each avatar's existing rig with both actions; download.
- [ ] **Step 4:** Merge the clips into each avatar's master, game and TV copies the way the Zündstoff clips were added; add both clip names to `KEEP` in `make-ceremony-avatars.mjs`; regenerate.
- [ ] **Step 5:** Check every avatar plays both clips without the skeleton-size fault Zündstoff hit (feet on the ground, arms out of the body); a contact sheet in `reports/clips/`.
- [ ] **Step 6:** Commit `feat(spieltisch): avatars can run and steer a cart` (assets as the repo already tracks them).

## Success criteria
The user has picked a look; all 22 avatars carry the two new clips and pass the contact-sheet check.

## Risks
- Credits: never re-create a Meshy task after a timeout without checking `meshy_list_tasks` first.
- A seated clip may float above the cart seat; fix by the avatar's hip offset in the TV scene, not by editing every GLB.
