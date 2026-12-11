---
title: "Android phones get the Spieltisch app from a download button on the join page, not over a cable"
author: Andre
date: 2026-12-11
branch: feat/ipad-board-prompt
id: l-e8cf75a8
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/src/controller_apk.rs
  - android/spieltisch/src/main/kotlin/ControllerApk.kt
  - scripts/stage-controller-apk.sh
  - crates/mediagram-game/client/src/phone/app-bridge.ts
---

## Decided
2026-12-11, the user asked for "the same installer for android like for iphone app". Offered a cable route and a browser route, the user answered "i see no app install button on android", taking the browser one. So an Android phone that joined in the browser gets "Spieltisch-App installieren" under the join button and downloads the app straight from the box. No cable, and no developer options.

## Tried and ruled out
- The iPhone's cable flow for Android (plug in, the TV asks, funstation installs over adb): every phone would first need USB debugging switched on in its developer options, and funstation has no adb. It is the counterpart of the iPhone's Developer Mode, but guests could not get through it.

## Watch out
- The box can only hand out what the Spieltisch app carries. An app made without scripts/stage-controller-apk.sh serves nothing, and the link then leads to a 404. The release script runs that step, but a hand-made test APK has to run it too.
- The Spieltisch app copies the APK to its files folder only when the app was updated after the last copy. A test that swaps the asset without reinstalling the app keeps the old file.

In the code: route /spieltisch.apk in crates/mediagram-game/src/controller_apk.rs (file spieltisch-controller.apk beside the games' log); android/spieltisch/src/main/kotlin/ControllerApk.kt; offersAndroidApp() in crates/mediagram-game/client/src/phone/app-bridge.ts.
