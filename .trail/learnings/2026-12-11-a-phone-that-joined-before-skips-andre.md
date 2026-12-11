---
title: "A phone that joined before skips the join screen, so anything for it must also be in the lobby"
author: Andre
date: 2026-12-11
branch: feat/ipad-board-prompt
id: l-9bf9ec54
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/client/src/phone/PhoneApp.tsx
  - crates/mediagram-game/client/src/phone/PhoneLobby.tsx
---

## Decided
2026-12-11: anything a phone should see before playing goes in the lobby too, not only on the join screen. The Android app link was first put only under the join button, and the user reported twice "i see no app install button on android". Their phone had joined funstation before.

## Watch out
- A phone with a remembered name and token never sees the join screen again: it says hello and lands straight in the lobby. Only a fresh browser, or one whose memory was cleared, shows the join form, so a test from a new headless browser looks fine while every household phone misses it.

In the code: `joined` in crates/mediagram-game/client/src/phone/PhoneApp.tsx starts true when the name and token are stored; AndroidAppLink in PhoneLobby.tsx is shown in both places.
