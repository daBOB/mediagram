---
title: "An iPad plugged into funstation is offered as the drawing board, not as a new iPhone"
author: Andre
date: 2026-12-10
branch: feat/ipad-board-prompt
id: l-06c3513f
scope: repo
status: active
src: agent
touches:
  - scripts/funstation/iphone/funstation_iphone/service.py
  - scripts/funstation/iphone/funstation_iphone/phone.py
  - crates/mediagram-game/client/src/tv/settings/NewIphonePrompt.tsx
---

## Decided
2026-12-10, the user, on seeing "Neues iPhone erkannt" while plugging in the drawing iPad: "can detect the ipad and ask if we want to use it as drawing tablet?". An iPad on funstation's cable is now offered as Kritzelei's drawing board. OK installs the app, which makes itself the board on an iPad. An iPhone keeps the old question.

## Watch out
- The device class can be read before the iPad is paired or trusted (`ideviceinfo -s`), so the TV can name the iPad in its very first question; tried on the real iPad, which answered "iPad".
- Once installed, the iPad is no longer "new". The guide keeps calling it iPad only because the page remembers it was one; the service does not send that.
- Spieltisch 0.218–0.221 were already taken by unmerged Kopfnuss branches, so this took 0.222.0.

In the code: `new_ipad` beside `new_device` in the status (scripts/funstation/iphone/funstation_iphone/status.py, service.py `_send`, phone.py `is_ipad`); TV side crates/mediagram-game/client/src/tv/settings/NewIphonePrompt.tsx and IphoneSetupPage.tsx.
