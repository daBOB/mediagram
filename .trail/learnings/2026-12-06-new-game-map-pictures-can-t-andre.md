---
title: "New game-map pictures can't be fetched by script, so the user sends image links"
author: Andre
date: 2026-12-06
branch: main
cost: { minutes: 20, tokens: 46354 }
id: l-64c913dc
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/tools/question-editor/preview.js
  - crates/mediagram-game/questions/outquizzed.json
  - crates/mediagram-game/client/public/fragen/oq-fortbewegungsmittel-pedalo.webp
  - crates/mediagram-game/client/public/fragen/oq-gemuese-blattspinat.webp
---

## Decided
2026-12-06: the user chose "I find them, you review" for more game-map questions. It did not work out: no usable map images can be fetched by script, so the next step is the user pasting Kagi image links per game (as done for the Pedalo and Spinat pictures), after which each is converted, viewed and added.

## Tried and ruled out
- Fandom wiki file pages (where the first ten maps came from): every request returns 403 to curl, even with a browser user agent.
- Wikimedia Commons: only a few fan-drawn schematics (Skyrim, Pokémon Kanto, World of Warcraft Azeroth); they print place names that give the game away and look nothing like the in-game maps. Rejected unless the labels are covered.

## Watch out
An image must never show the answer: the supplied Pedalo product photo had "pedalo" printed on the wheels and needed a decision (blur or other photo). View every picture before saving it.

In the code: crates/mediagram-game/questions/outquizzed.json (category "Videospiel-Maps", entries 1083–1092), images in crates/mediagram-game/client/public/fragen/oq-videospiel-maps-*.webp, 960 px wide webp.
