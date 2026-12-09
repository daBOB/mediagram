---
title: "A bot-played Spieltisch game on the dev host needs a fresh host and a rebuilt client, and its bots must tap"
author: Andre
date: 2026-12-09
branch: main
cost: { minutes: 18, tokens: 655219 }
id: l-769e9879
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/mediagram-game/client/src/phone/FluechtigRole.tsx
  - crates/mediagram-game/client/src/phone/PhoneLobby.tsx
  - crates/mediagram-game/client/src/protocol/Action.ts
  - crates/mediagram-game/client/src/protocol/FluechtigPhone.ts
  - crates/mediagram-game/client/src/protocol/FluechtigScene.ts
  - crates/mediagram-game/client/src/protocol/LobbySettings.ts
---

## Decided
2026-12-09: to watch a simulated Flüchtig chase, bot phones join the dev host over the WebSocket, the first one configures and starts the game, and each bot taps through the real two-step move flow (field, then ticket) when its phone carries an ask. The TV page shows the chase as it would at home.

## Tried and ruled out
Leaving the bot phones connected and idle so the house plays for them: the house only moves for a player who has left (1.5 s after they leave), so connected idle phones stall the game forever.

## Watch out
- The host bundles the web client when it compiles, so rebuild the client before building or running the host, or the TV and phones show the old pages.
- After a game ends the host stays on the final screen; a new game from a script is refused ("Das geht gerade nicht.") until the host restarts or someone goes back to the lobby.
- A browser tab that joined as a phone keeps its token and rejoins a restarted host as the leader, so the script's configure and start are refused. Close the browser (gstack browse: `stop`) before restarting.

In the code: `cargo run --release -p mediagram-game --bin game-night-dev` with `GAME_PORT`; client build `bun run build` in crates/mediagram-game/client; actions `configure`, `start_game`, `choose` (see crates/mediagram-game/tools/smoke.mjs for a bot client); house grace `HOUSE_GRACE_MS` in crates/mediagram-game/src/ask.rs.
