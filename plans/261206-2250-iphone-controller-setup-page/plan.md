# iPhone Setup Page Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A row **iPhone-Controller** in Spieltisch's TV settings opens a guide that installs the controller app on a household iPhone plugged into funstation, and funstation keeps every installed device re-signed by itself.

**Architecture:** A Python user service on the funstation host (like the funstation doctor) watches usbmuxd, pairs, installs with `xtool install --usb`, keeps a device list and broadcasts a status JSON into Android. The Spieltisch app receives it (sender must hold `android.permission.DUMP`, so only root/shell), hands it to the TV page through a `@JavascriptInterface`, and writes a small heartbeat file (guide open, night running) the host reads with sudo. No port opens.

**Tech Stack:** Python 3.14 stdlib (host), libimobiledevice 1.4 + usbmuxd 1.1.1 (distro), xtool 1.24.0, Kotlin + Robolectric (Spieltisch app), React/TS + `bun test` (TV client).

**Spec:** `docs/superpowers/specs/2026-11-19-iphone-controller-install-on-funstation-design.md`

**Change 2026-12-06 (user, relayed by another session):** a new phone on the cable makes the lobby ask „Neues iPhone erkannt – Spieltisch installieren?"; OK opens the guide. The status gains `new_device` (any phone on the cable funstation has not installed on); `NewIphonePrompt.tsx` asks in the lobby only, once per plug-in. The install rules are unchanged: the guide, opened by OK, is still what allows a first install.

**Worktree / branch:** `~/Workspace/mediagram-iphone-setup`, branch `feat/iphone-setup` (create at execution with superpowers:using-git-worktrees).

## Global Constraints

- German on every TV string; copy from the spec's guide page verbatim.
- First install only while the guide page is open. Re-sign on every cable plug-in; never while a night runs unless the guide is open.
- No port opens. Host → app: `am broadcast` as root, receiver protected by `android.permission.DUMP`. App → host: file in the app's external files dir, read by the host with `sudo -n`.
- Both directions are untrusted input: size-capped, parsed strictly, anything else ignored without crashing.
- Apple ID password never in the repo, logs or the status JSON. The session lives only in `~/.config/xtool/data` on funstation.
- No new dependencies beyond distro packages (`usbmuxd`, `libimobiledevice`) and xtool 1.24.0.
- Bundle id `com.mediagram.controller` never changes.
- The row shows only when a fresh status exists (TV box, browser, service down: no row, no delay).
- Cable only. Wi-Fi refresh is built later, and only if Task 1 proves it with distro packages.
- Spieltisch-line **minor** bump in every Spieltisch manifest (CLAUDE.md § Versioning): next free minor at merge time (main is 0.209.1; check feat/kopfnuss-bumpers before picking).
- Code files under 200 lines; comments explain why, never plan labels.

## Contracts (shared by Tasks 2–6)

**Status JSON, host → app → page** (version 1; host broadcasts on every change and at least every 60 s):

```json
{"version": 1, "at": 1765059000, "signed_in": true,
 "guide": {"name": "Annas iPhone", "steps": ["done", "working", "todo", "todo"], "error": null},
 "devices": [{"name": "Annas iPhone", "days_left": 5, "plug_in": false}],
 "problem": null}
```

- `at`: unix seconds. `guide`: `null` unless the guide is open; with no device on the cable it is `{"name": null, "steps": ["working","todo","todo","todo"], "error": null}`. `steps[i]` ∈ `todo|working|done`; step 4 is always `todo` (instruction only). `error`, `problem`: German text or `null`.
- Broadcast: `sudo -n waydroid shell -- am broadcast -a com.mediagram.spieltisch.IPHONE_STATUS -p com.mediagram.spieltisch --es status '<json>'`. Max 16 KB.

**Heartbeat file, app → host:** `getExternalFilesDir("funstation")/iphone.json` = `{"at": <unix ms>, "guide": <bool>}`, rewritten atomically every 30 s while the game-night frame is shown and at once on a guide change, deleted when the frame goes away. Host path: `~/.local/share/waydroid/data/media/0/Android/data/com.mediagram.spieltisch/files/funstation/iphone.json`. Max 256 bytes. Fresh = `at` within 90 s. Night running = fresh. Guide open = fresh and `guide`.

**Host rules:** `RETRY_S = 300`, `FRESH_MS = 90_000`, `SIGN_DAYS = 7`, `days_left = floor((signed_at + 7·86400 − now) / 86400)`, `plug_in = days_left <= 2`. Problem priority: signed out → `"Apple-ID abgemeldet"`; `days_left <= 0` → `"<name> ist abgelaufen – einstecken"`; `days_left == 1` → `"<name> läuft morgen ab – einstecken"`; `failures >= 3` → `"<name> lässt sich nicht aktualisieren"`.

## Review Focus

- A phone plugged in only to charge, guide closed, never installed before: nothing is installed, ever. → Task 2 `test_unknown_device_without_guide_is_left_alone`.
- Spieltisch killed with the guide open (no clean close): after 90 s the host treats the guide as closed and first installs stop. → Task 2 `test_stale_heartbeat_closes_guide_and_ends_night`.
- An install that keeps failing: retried after 5 min, not every 3 s poll; the third failure shows in the lobby. → Task 2 `test_failed_install_waits_before_retry`, `test_three_failures_reach_the_lobby`.
- A heartbeat file or broadcast that is huge, not JSON or the wrong shape: ignored, no crash on either side. → Task 3 `test_bad_heartbeat_files_are_ignored`, Task 4 `rejects_oversized_or_broken_status`, Task 5 `sanitize drops bad shapes`.
- The service stops (crash, TV box): the row disappears within 3 min and the panel never waits. → Task 5 `stale status reads as none`.

---

### Task 1: Feasibility test on funstation (gate, manual)

Needs one household iPhone on funstation's USB cable. Prepared on 2026-12-06: usbmuxd installed, xtool 1.24.0 in `~/.local/bin`, the dev box's xtool session copied (same certificate, so the spec's test 2 cannot revoke anything), `.ipa` at `~/ios-controller/Spieltisch.ipa`.

- [ ] **Step 1:** Plug in, unlock, tap „Vertrauen“. Run on funstation: `idevice_id -l`, `idevicepair validate`, `ideviceinfo -k ProductVersion`, `ideviceinfo -k DeviceName`. Expected: one UDID, `SUCCESS: Validated pairing`.
- [ ] **Step 2:** Read the current profile expiry: `mkdir -p /tmp/p && ideviceprovision copy /tmp/p && for f in /tmp/p/*; do ideviceprovision dump "$f" | grep -A1 -E 'Name|ExpirationDate'; done`.
- [ ] **Step 3:** `xtool install --usb --udid <UDID> ~/ios-controller/Spieltisch.ipa`; open the app. Repeat step 2. Expected: the Spieltisch profile expires 7 days from now.
- [ ] **Step 4:** Install again; repeat step 2. Expected: expiry moved to 7 days from this second install. **If it did not move, stop and bring it to the user.**
- [ ] **Step 5:** `idevicedevmodectl list` and `idevicedevmodectl reveal -u <UDID>`. Record the exact output for "enabled" and "disabled"; Task 3's parser keys on it.
- [ ] **Step 6:** Wi-Fi with distro usbmuxd only: unplug, `xtool install --network --udid <UDID> ~/ios-controller/Spieltisch.ipa`. Expected: fails (cable only stays the design).
- [ ] **Step 7:** Append `## Test results (2026-12-xx)` to the spec: iOS version, each step's outcome, the devmode output strings, Wi-Fi verdict. Commit `docs: iPhone install test results on funstation`.

### Task 2: Host rules and status (pure Python)

**Files:**
- Create: `scripts/funstation/iphone/funstation_iphone/__init__.py`, `rules.py`, `status.py`, `store.py`
- Test: `scripts/funstation/iphone/tests/__init__.py`, `tests/test_rules.py`, `tests/test_status.py`

**Interfaces:**
- Produces:
  - `rules.Seen(udid: str, paired: bool)`; `rules.Known(name: str, signed_at: int, failures: int)`
  - `rules.Plug` (per-udid memory of the current plug-in): `signed: set[str]`, `failed_at: dict[str, int]`; `Plug.forget_gone(on_usb: set[str]) -> None`
  - `rules.Heartbeat(guide_open: bool, night: bool)`; `rules.read_heartbeat(raw: bytes | None, now_ms: int) -> Heartbeat` (None, > 256 bytes, bad JSON or shape → `Heartbeat(False, False)`)
  - `rules.due(now: int, usb: list[Seen], known: dict[str, Known], beat: Heartbeat, plug: Plug) -> list[str]` — udids to install, in `usb` order
  - `rules.to_pair(usb: list[Seen], beat: Heartbeat) -> list[str]` — unpaired udids, only while the guide is open
  - `status.days_left(signed_at: int, now: int) -> int`; `status.problem(signed_in: bool, known: dict[str, Known], now: int) -> str | None`
  - `status.guide(usb: list[Seen], known, plug, installing: str | None, devmode: dict[str, bool], error: str | None) -> dict` — steps for the first udid on the cable
  - `status.status_json(at: int, signed_in: bool, guide: dict | None, known: dict[str, Known], now: int) -> str`
  - `store.Store(path: Path)`: `load() -> dict[str, Known]`, `save(known: dict[str, Known]) -> None` (tmp + `os.replace`, like `funstation_doctor.status.History`)

- [ ] **Step 1: Write the failing tests** (`unittest`, values from Contracts):
  - `test_unknown_device_without_guide_is_left_alone`: `due(now, [Seen("A", True)], {}, Heartbeat(False, False), Plug())` → `[]`
  - `test_unknown_paired_device_with_guide_is_installed` → `["A"]`; unpaired → `[]` and `to_pair` → `["A"]`
  - `test_known_device_is_resigned_once_per_plug_in`: known, guide closed, no night → `["A"]`; after `plug.signed.add("A")` → `[]`; after `forget_gone(set())` and plugged again → `["A"]`
  - `test_resign_waits_while_night_runs`: `Heartbeat(False, True)` → `[]`; `Heartbeat(True, True)` → `["A"]`
  - `test_stale_heartbeat_closes_guide_and_ends_night`: `read_heartbeat(b'{"at": 1000, "guide": true}', 1000 + 90_001)` → `Heartbeat(False, False)`; at `1000 + 89_999` → `Heartbeat(True, True)`; `b"x"*300`, `b"{"`, `b'{"at":"1","guide":1}'`, `None` → `Heartbeat(False, False)`
  - `test_failed_install_waits_before_retry`: `failed_at["A"] = now - 299` → `[]`; `now - 300` → `["A"]`
  - `test_days_left_and_plug_in`: signed 5 days ago → 2, `plug_in` true; just now → 7; 8 days ago → -1
  - `test_problem_priority`: signed out wins over everything → `"Apple-ID abgemeldet"`; `days_left 1` → `"Annas iPhone läuft morgen ab – einstecken"`; `0` → `"Annas iPhone ist abgelaufen – einstecken"`; all fine → `None`
  - `test_three_failures_reach_the_lobby`: `failures=3`, 6 days left → `"Annas iPhone lässt sich nicht aktualisieren"`
  - `test_guide_steps`: no device → `["working","todo","todo","todo"]`; unpaired → `["working","todo","todo","todo"]`; paired + installing → `["done","working","todo","todo"]`; signed this plug + devmode on → `["done","done","done","todo"]`
  - `test_status_json_shape`: keys and order exactly as Contracts; `devices` sorted by name
  - `test_store_round_trip_and_broken_file`: save/load equal; a broken file loads as `{}`
- [ ] **Step 2:** `cd scripts/funstation/iphone && python3 -m unittest discover -s tests` → FAIL (`ModuleNotFoundError: funstation_iphone`)
- [ ] **Step 3:** Implement the interfaces above.
- [ ] **Step 4:** Same command → all PASS.
- [ ] **Step 5:** Add a step to `scripts/check.sh` after the doctor tests: `step "funstation iPhone tests"` + `(cd scripts/funstation/iphone && python3 -m unittest discover -s tests)`. Commit `feat(funstation): rules for installing and re-signing the iPhone controller`.

### Task 3: Host service (commands, loop, user service)

**Files:**
- Create: `scripts/funstation/iphone/funstation_iphone/phone.py` (every system command; nothing else touches the system, like `funstation_doctor/box.py`), `service.py`, `__main__.py`
- Create: `scripts/funstation/install-funstation-iphone.sh` (copy of `install-funstation-doctor.sh` with names changed; unit `funstation-iphone.service`, `Environment=PATH=%h/.local/bin:/usr/bin`)
- Test: `scripts/funstation/iphone/tests/fake_phone.py`, `tests/test_service.py`

**Interfaces:**
- Consumes: everything Task 2 produces.
- Produces: `phone.Phone` with `usb() -> list[Seen]` (`idevice_id -l` + `idevicepair -u X validate`; failure → `[]`), `pair(udid)`, `name(udid) -> str` (`ideviceinfo -u X -k DeviceName`, fallback udid), `devmode(udid) -> bool | None` (`idevicedevmodectl list -u X`, parsed on the strings recorded in Task 1; failure → None), `reveal(udid)`, `install(udid, ipa: Path) -> str | None` (`xtool install --usb --udid X ipa`, timeout 300 s; None = ok, else German error), `signed_in() -> bool` (`xtool auth status` contains `Logged in.`), `heartbeat() -> bytes | None` (`sudo -n cat <host path>`), `broadcast(json: str)`.
- `service.Service(phone, store, ipa: Path, clock)`, `tick() -> None` (one poll), `run()` (tick every 3 s; `signed_in()` re-read every 10 min and after a failed install).
- Install error words: output mentions auth/login/session → `"Apple-ID abgemeldet — am Rechner neu anmelden"`; device gone → `"Kein iPhone gefunden"`; ipa missing → `"Keine App-Datei auf der Funstation"`; else `"Installieren hat nicht geklappt – Kabel neu einstecken"`.

- [ ] **Step 1: Write the failing tests** on a `FakePhone` (scripted `usb()` results, records calls) and fake clock:
  - `test_charging_phone_is_never_touched`: unknown paired device, no heartbeat, 100 ticks → no `install`, no `pair` calls
  - `test_guide_installs_pairs_and_records`: heartbeat guide open; tick 1 unpaired → `pair` called; tick 2 paired → `install` called once, store has the device with `signed_at == now`, `failures == 0`; `reveal` called after the install
  - `test_broadcast_on_change_and_every_minute`: identical ticks broadcast once, then again after 60 s
  - `test_failed_install_counts_and_says_why`: install returns `"Kein iPhone gefunden"` → `guide.error` in the broadcast equals it, `failures == 1`
  - `test_bad_heartbeat_files_are_ignored`: heartbeat `b"\xff"*10` / 1 MB → no crash, guide closed
  - `test_unplug_forgets_the_plug_in`: device leaves `usb()` → next plug-in re-signs
- [ ] **Step 2:** `python3 -m unittest discover -s tests` → FAIL (`service` missing)
- [ ] **Step 3:** Implement `phone.py`, `service.py`, `__main__.py` (`ipa = ~/.local/share/funstation-iphone/Spieltisch.ipa`, store `~/.local/state/funstation-iphone/devices.json`), and the installer script.
- [ ] **Step 4:** Tests PASS; `bash -n scripts/funstation/install-funstation-iphone.sh` clean.
- [ ] **Step 5:** Commit `feat(funstation): the iPhone service pairs, installs and re-signs on the cable`.

### Task 4: Spieltisch app link

**Files:**
- Create: `android/spieltisch/src/main/kotlin/IphoneSetupLink.kt`
- Modify: `android/spieltisch/src/main/kotlin/TvGamesFrame.kt` (`GamePage`: `addJavascriptInterface(link, "SpieltischIphone")`; `TvGamesFrame`: `DisposableEffect` registers the receiver and starts the heartbeat, `onDispose` stops both)
- Test: `android/spieltisch/src/test/kotlin/IphoneSetupLinkTest.kt` (Robolectric)

**Interfaces:**
- Produces: `class IphoneSetupLink(context: Context, dir: File, clock: () -> Long = System::currentTimeMillis)` with `@JavascriptInterface fun status(): String` (last valid status or `""`), `@JavascriptInterface fun guide(open: Boolean)`, `fun start(scope: CoroutineScope)` (register receiver with `IPHONE_STATUS_SENDER`, beat every 30 s), `fun stop()` (unregister, delete the file); constants `IPHONE_STATUS_ACTION = "com.mediagram.spieltisch.IPHONE_STATUS"`, `IPHONE_STATUS_EXTRA = "status"`, `IPHONE_STATUS_SENDER = "android.permission.DUMP"` (same reasoning as `TvFunstationLink.kt` in ui-tv).

- [ ] **Step 1: Write the failing tests:**
  - `writes_the_heartbeat_and_the_guide_flag`: `start`, file = `{"at":<clock>,"guide":false}`; `guide(true)` → `"guide":true` at once
  - `stop_deletes_the_file`
  - `keeps_the_last_valid_status`: broadcast with a valid JSON object → `status()` returns it
  - `rejects_oversized_or_broken_status`: > 16 KB or not a JSON object → `status()` unchanged
  - `receiver_requires_the_dump_permission`: the registered receiver's permission is `IPHONE_STATUS_SENDER` (Robolectric `ShadowApplication.getRegisteredReceivers`)
- [ ] **Step 2:** `cd android && ./gradlew :spieltisch:testDebugUnitTest --tests '*IphoneSetupLinkTest*'` → FAIL (unresolved reference)
- [ ] **Step 3:** Implement; the file write goes to `<name>.tmp` then `renameTo`, matching the host's "skip .tmp" habit.
- [ ] **Step 4:** Same command PASS, then `./gradlew :spieltisch:testDebugUnitTest` all PASS.
- [ ] **Step 5:** Commit `feat(spieltisch): the TV page hears funstation's iPhone status and says when the guide is open`.

### Task 5: TV page — settings row, guide page, lobby line

**Files:**
- Create: `crates/mediagram-game/client/src/tv/settings/iphone-setup.ts`, `IphoneSetupPage.tsx` (styles appended to `tv-settings-panel.css`)
- Modify: `src/tv/settings/TvSettingsPanel.tsx` (row `iphone` labelled `iPhone-Controller`, pill `Einrichten ▶`, shown only when `useIphoneStatus()` is non-null; OK/▶ opens the page; while it is open the panel's key handler is off), `src/tv/lobby/TablePanel.tsx` (prop `iphoneProblem?: string`, rendered as a `table-note`, counted in `isCrowded`), `src/tv/TvLobby.tsx` (passes `useIphoneStatus()?.problem ?? undefined`)
- Test: `crates/mediagram-game/client/tests/iphone-setup.test.ts`

**Interfaces:**
- Consumes: Contracts' status JSON via `window.SpieltischIphone.status()` / `.guide(open)` (Task 4).
- Produces: `type IphoneStatus`, `sanitize(raw: unknown): IphoneStatus | null`, `readIphoneStatus(nowMs: number): IphoneStatus | null` (null: no bridge, `""`, bad JSON, or `nowMs/1000 − at > 180`), `useIphoneStatus(pollMs = 2000)`, `setGuideOpen(open: boolean)`, `deviceLine(d): string`.

- [ ] **Step 1: Write the failing tests** (`bun:test`):
  - `sanitize drops bad shapes`: missing `version`, `steps` of length ≠ 4, unknown step word, non-string `name` → `null`
  - `stale status reads as none`: `at = 1000`, `nowMs = 1_181_000` → `null`; `1_179_000` → status
  - `no bridge reads as none`: `window.SpieltischIphone` undefined → `null`
  - `deviceLine`: `{days_left: 5, plug_in: false}` → `"noch 5 Tage"`; `1, true` → `"noch 1 Tag · einstecken"`; `0, true` → `"abgelaufen · einstecken"`
- [ ] **Step 2:** `cd crates/mediagram-game/client && bun test tests/iphone-setup.test.ts` → FAIL (module not found)
- [ ] **Step 3:** Implement `iphone-setup.ts`, then `IphoneSetupPage.tsx` from the spec's mock: title `iPhone-Controller`; four steps with marks `✓` (done), `⟳` (working), the number (todo); texts verbatim:
  1. `iPhone ans Kabel stecken, entsperren, „Vertrauen“ tippen`
  2. `Spieltisch wird installiert …`
  3. `Entwicklermodus einschalten (Einstellungen → Datenschutz & Sicherheit → Entwicklermodus; das iPhone startet neu, dann „Einschalten“ tippen)`
  4. `Entwickler vertrauen (Einstellungen → Allgemein → VPN & Geräteverwaltung)`
  then `guide.error` (or `Apple-ID abgemeldet — am Rechner neu anmelden` when `signed_in` is false), a rule, one row per device `<name>  <deviceLine>`, hint `Zurück schließt`. Mount → `setGuideOpen(true)`, unmount → `setGuideOpen(false)`; it owns `window.tvBack` while open (Back returns to the panel).
- [ ] **Step 4:** Test PASS; `bun test` all PASS; `bun run typecheck` clean.
- [ ] **Step 5:** Screenshot evidence: run `bun run dev`, open the TV page with a stub `window.SpieltischIphone` (status with one device mid-install, one at 1 day) and capture the panel with the row, the guide page and the lobby line; save under `crates/mediagram-game/client/tests/evidence/iphone-setup-*.png` and open each at full size to check layout at 1920×1080.
- [ ] **Step 6:** Commit `feat(tv): iPhone-Controller guide in the TV settings and its warning in the lobby`.

### Task 6: Distribution and version

**Files:**
- Modify: `scripts/setup-funstation.sh` (new `step "the iPhone controller service"` after the doctor: `sudo pacman -S --needed --noconfirm usbmuxd libimobiledevice`; download `https://github.com/xtool-org/xtool/releases/download/1.24.0/xtool-x86_64.AppImage` to `~/.local/bin/xtool`, check a pinned `sha256sum` (compute once from the download), `chmod +x`; `bash "$REPO/scripts/funstation/install-funstation-iphone.sh"`; final message names `ssh -t mediagram@<host> xtool auth login` for a machine with no session)
- Create: `scripts/funstation/push-ios-controller.sh` (dev box: `xtool dev build --ipa` in `ios/controller`, then `scp` to `~/.local/share/funstation-iphone/Spieltisch.ipa` on each of `${FUNSTATIONS:-mediagram@192.168.0.42 mediagram@100.125.21.26}`; an unreachable host warns, never fails)
- Modify: `scripts/release-spieltisch.sh` (after a successful publish, run `push-ios-controller.sh`)
- Modify: the Spieltisch manifests (CLAUDE.md § Versioning) to the next free minor; changelog entry where the repo keeps one.

- [ ] **Step 1:** `bash -n` on the three scripts → clean; `scripts/check.sh` → PASS.
- [ ] **Step 2:** Run `scripts/funstation/push-ios-controller.sh` → both hosts report the copy (or a warning for one offline).
- [ ] **Step 3:** Commit `feat(funstation): setup and Spieltisch releases carry the iPhone controller (Spieltisch 0.2xx.0)`.

### Task 7: Device walk on funstation

- [ ] **Step 1:** On funstation: `bash scripts/funstation/install-funstation-iphone.sh` from the worktree; install the debug Spieltisch APK (`waydroid shell -- pm install -r`); remove the test copy `~/ios-controller`.
- [ ] **Step 2:** With the user: open Spieltisch → Einstellungen → iPhone-Controller; plug in an iPhone that does not have the app (or uninstall it first). Expected: steps 1 and 2 tick by themselves, the device appears with `noch 7 Tage`; step 3 ticks if Task 1 showed devmode is readable.
- [ ] **Step 3:** Close the guide, unplug, plug in again with no game running → the service re-signs (journal: `journalctl --user -u funstation-iphone`); start a game, plug in → nothing until the night ends.
- [ ] **Step 4:** Screenshot the TV (guide page and lobby) into the evidence folder, open them at full size. Report to the user; merge only on their word.
