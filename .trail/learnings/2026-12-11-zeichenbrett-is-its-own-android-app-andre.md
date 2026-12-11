---
title: "Zeichenbrett is its own Android app, and its paper takes its fingers from Compose"
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 52, tokens: 441734 }
id: l-6f93fa47
scope: repo
status: active
src: agent
touches:
  - android/controller/src/main/kotlin/AppBridge.kt
  - android/controller/src/main/kotlin/BoardDrawingScreen.kt
  - android/controller/src/main/kotlin/BoardOverlay.kt
  - android/controller/src/main/kotlin/BoardPen.kt
  - android/controller/src/main/kotlin/ControllerActivity.kt
  - android/controller/src/main/kotlin/GameWebView.kt
  - android/controller/src/main/kotlin/MotionSource.kt
  - android/controller/src/main/kotlin/PaperView.kt
  - android/controller/src/test/kotlin/BoardRulesTest.kt
  - android/controller/src/test/kotlin/PaperViewTest.kt
---

## Decided
2026-12-11, the user at a game night, after a second iPad would not install: "or port the drawing app to android. we have another android tablet". Kritzelei's drawing board now exists for Android tablets as its own app (a second flavour of the controller project), drawn natively like the iPad's, which stays the reference. The box serves it beside the controller app and the join page offers it to an Android tablet.

## Tried and ruled out
- One app with a second home-screen icon shown on tablets only: Android reads a manifest switch without the screen size, so the tablet-only value is never used (lint says so, and it is true).
- Reading touches in the paper's own view: a view embedded in Compose is handed the whole window's touches, so a thumb resting beside the paper kept it from ever seeing the drawing finger come down.
- Exposing the board's two flags through the Java bridge: such a bridge has methods and no values, and the page (also an older box's) compares the values with true. A plain object put in front of the bridge at the document's start does it.

## Watch out
- Anything that resets the screen's orientation undoes the board's landscape lock; the motion source did, at every page start.
- Two flavours rename the controller's test task; a check that runs the old name silently runs nothing.
- A large tablet's browser asks for the desktop site and calls itself a Linux computer, so "Android" is not in its name.
- Xiaomi tablets show "Über USB installieren?" for ten seconds on a cable install; without the tap it fails as "canceled by user".

In the code: android/controller (Board*.kt, PaperView.kt, src/zeichenbrett, BOARD_BRIDGE_SCRIPT in GameWebView.kt), crates/mediagram-game/src/controller_apk.rs, client/src/phone/app-bridge.ts (androidTablet, flag), scripts/check.sh.
