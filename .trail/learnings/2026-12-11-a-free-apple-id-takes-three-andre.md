---
title: "A free Apple ID takes three iPhones and three iPads a week, and switching one off frees nothing"
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 191, tokens: 1662565 }
id: l-f06eb48c
scope: repo
status: active
src: agent
touches:
  - docs/project-changelog.md
  - scripts/funstation/iphone/funstation_iphone/phone.py
  - scripts/funstation/iphone/tests/test_service.py
  - scripts/funstation/iphone/xtool-full-team.patch
  - scripts/funstation/make-patched-xtool.sh
  - scripts/setup-funstation.sh
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
---

## Decided
2026-12-11, game night with guests' phones on funstation's cable: "some iphone have issues to install". Apple's answer in the journal was 403 "Your development team has reached the maximum number of registered iPhone devices". The free Apple ID (Xcode Free Provisioning Program) had three iPhones registered; the fourth was refused. iPads are counted apart: two iPads were registered beside the three iPhones. A phone beyond the limit plays in the browser; the guide now says "Apple erlaubt nur 3 iPhones pro Woche – im Browser mitspielen". Funstation runs our own make of xtool 1.24.0 so that a phone already on Apple's list can still be installed on and re-signed while the team is full.

## Tried and ruled out
- Switching old phones to DISABLED on Apple's list (the user: "delete all old device. they are just test devices"): Apple still refused the next new iPhone three minutes later. A free Apple ID has no page and no call to delete a device; DISABLED keeps counting.
- Stock xtool with a full team: it registers the phone on every install and treats only 409 as "already there". A full team answers 403 before it looks whether the phone is registered, so even the three registered iPhones could not be signed.

## Watch out
- A registration leaves by itself 7 days after its "added date" (`xtool ds devices list`): the drawing iPad, first installed in November, showed an added date of 2026-12-11.
- The third iPhone was registered by a try whose next request then died on the network; it held a place without having the app. Plug such a phone in again once the patched xtool is in place.
- "The identity used to sign the executable is no longer valid" (0xe8008018) on a freshly registered iPad the same evening was not the limit and not a revoked certificate (one certificate, valid until 2027-11-07); cause not found, xtool's issue 178 names Apple's checking service.
- The patched make is pinned by its sha256 in setup-funstation.sh; a new make has a new sum. Upstream's own build is kept on funstation as ~/.local/bin/xtool-1.24.0-upstream.

In the code: scripts/funstation/make-patched-xtool.sh, scripts/funstation/iphone/xtool-full-team.patch (DeveloperServicesAddDeviceOperation.swift, `ds devices set-status`), TEAM_FULL in scripts/funstation/iphone/funstation_iphone/phone.py, scripts/setup-funstation.sh (XTOOL_PATCHED_SHA256).
