---
title: "Funstation's iPhone service updates by copying files, but any TV text change needs a new Spieltisch app"
author: Andre
date: 2026-12-10
branch: feat/ipad-board-prompt
id: l-df87f92e
scope: repo
status: active
src: agent
touches:
  - scripts/funstation/iphone/funstation_iphone/service.py
  - crates/mediagram-game/client/src/tv/settings/NewIphonePrompt.tsx
---

## Decided
2026-12-10, the user, after the iPad wording had been built on a branch but not shipped: "its still says iphone instead of ipad". A change asked for while the user is at the TV is only done once it is on funstation, so ship it there, not just to a branch.

## Watch out
- The two halves of a funstation iPhone/iPad change ship in different ways. funstation's iPhone service runs from its own copy in ~/.local/lib/funstation-iphone (user unit funstation-iphone): copy the changed .py files there and restart the unit, which takes seconds. The TV page is compiled into the Spieltisch app, so any TV text change needs a new APK, about 7 min to make plus several minutes of compiling while it installs on funstation.
- Updating only the service changes nothing on screen: an older TV page ignores fields it does not know.

In the code: scripts/funstation/iphone/funstation_iphone/ (deployed copy compared equal to main before overwriting); crates/mediagram-game/client/src/tv/settings/NewIphonePrompt.tsx is embedded in the spieltisch core.
