# Phase 08 — Device walk, version, merge

**Priority:** last. **Status:** todo.

Spec: § Tests → Device, § Build order 5. Versioning: CLAUDE.md § Versioning, Spieltisch line. Finished work goes to `main` (the user's standing rule).

---

### Task 1: Install everything

- [ ] **Step 1:** Spieltisch: `scripts/release-spieltisch.sh --no-publish`, then install the APK on the funstation through the host's WayDroid (not adb), as the funstation notes in `.trail/learnings/` describe.
- [ ] **Step 2:** Android controller: debug build on the phones, each install pinned with `ANDROID_SERIAL`. iOS: xtool build and install on the iPhone (re-sign first).

### Task 2: The walk (at least one Android phone and one iPhone, more if at hand)

- [ ] **Step 1:** Lobby: a browser phone blocks Spielwiese with its name; an app phone without a gyroscope (if one exists) does too; app phones with one start it.
- [ ] **Step 2:** Each pad: the screen does not rotate when tilting 60° or swinging; rumble feels right on hits, bumps, crashes, throws.
- [ ] **Step 3:** Krähenschreck from the couch and from a side seat: after corners and centre, the cursor lands where the phone points; "Ecken neu" after changing seats fixes the side seat.
- [ ] **Step 4:** Seifenkiste: holding the phone either way round steers the same way.
- [ ] **Step 5:** Hufeisen: a gentle and a hard swing land differently; nobody needs to let go.
- [ ] **Step 6:** A phone locked mid-minigame stands still and resumes on unlock.
- [ ] **Step 7:** Delay through the real WayDroid path (temporarily show the phase 01 readout): compare with `reports/phase-01-delay.md`.
- [ ] **Step 8:** Write `reports/phase-08-walk.md`: what held, what was tuned (dead zone, throw scale, rumble), what is left. Fix what fails, re-walk that part.

### Task 3: Version, docs, merge

- [ ] **Step 1:** Bump the Spieltisch line one minor from whatever `main` holds then (by pattern, not by exact string): `crates/mediagram-game/Cargo.toml`, `crates/spieltisch-core/Cargo.toml`, `crates/mediagram-game/client/package.json`, `android/spieltisch/build.gradle.kts` `versionName`, `ios/controller/Info.plist` `CFBundleShortVersionString` and its derived `CFBundleVersion`; `cargo update -w` for `Cargo.lock`.
- [ ] **Step 2:** `docs/project-changelog.md` entry; Spielwiese's status in `/home/andre/Workspace/spieltisch/design/game-brief.md` (playable with four minigames, board still to come).
- [ ] **Step 3:** `scripts/check.sh` → PASS; `trail check` → no conflict (or the reason in the merge message).
- [ ] **Step 4:** Merge `feat/controller` into `main`; mark this plan's phases done in `plan.md`.

## Success criteria
The walk report shows every check holding on real phones; `main` carries the work at the new version.
