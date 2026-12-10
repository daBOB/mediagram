---
title: "The drawing iPad gets its own app, Zeichenbrett, not the Spieltisch player app"
author: Andre
date: 2026-12-10
branch: feat/ipad-board-prompt
id: l-3a682333
scope: repo
status: active
replaces: l-06c3513f
src: agent
touches:
  - scripts/funstation/iphone/funstation_iphone/service.py
  - ios/zeichenbrett/xtool.yml
  - scripts/prepare-zeichenbrett-package.sh
  - crates/mediagram-game/client/src/phone/use-board-mode.ts
---

## Decided
2026-12-11, the user, after the iPad got the Spieltisch player app: "that not the drawing app" / "THE DRAWING APP !!!". The iPad gets its own app, Zeichenbrett, a drawing board and nothing else. It has its own name and icon, opens as the board and never becomes a player. The user chose the name "Zeichenbrett", which is what the TV already calls the drawing iPad. iPhones keep the Spieltisch app. Funstation tells them apart on the cable and asks "Neues iPad erkannt – Zeichenbrett installieren?" for an iPad.

## Tried and ruled out
- The Spieltisch app on the iPad switching itself into board mode: that was the design since 2026-11-13. The user does not see it as the drawing app. It also shows the player page whenever someone once tapped "Doch mitspielen".
- Only renaming the TV question ("Als Zeichenbrett einrichten?", then "Tablet-App installieren?"): the user wanted the app itself, not a wording.
- Kritzelei and "Spieltisch Tablet" as the name: the user picked Zeichenbrett.

## Watch out
- Zeichenbrett is the same Swift code, built from a copy of the controller package with its own bundle id and an Info.plist flag (SpieltischBoardOnly). A change to the controller reaches it at the next build without anything extra; the version comes from the controller's plist.
- A device funstation already knows keeps the app it got: an iPad that once got Spieltisch is re-signed with Zeichenbrett only on its next renewal. Remove it from funstation's device store to have it asked again.
- A free Apple ID allows 10 new app ids a week; Zeichenbrett is a second one.

In the code: ios/zeichenbrett/ (xtool.yml, AppIcon.png), scripts/prepare-zeichenbrett-package.sh, scripts/funstation/push-ios-controller.sh (both .ipa files), Service._ipa in scripts/funstation/iphone/funstation_iphone/service.py, boardOnly() in crates/mediagram-game/client/src/phone/app-bridge.ts. Funstation's store: ~/.local/state/funstation-iphone/devices.json.
