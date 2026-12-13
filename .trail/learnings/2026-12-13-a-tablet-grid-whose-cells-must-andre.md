---
title: "A tablet grid whose cells must line up is drawn as lines of tiles, not as a lazy grid"
author: Andre
date: 2026-12-13
branch: main
cost: { minutes: 13, tokens: 80711 }
id: l-c026f326
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/client/src/protocol/Climber.ts
  - crates/mediagram-game/src/kopfnuss.rs
  - crates/mediagram-game/src/kopfnuss_flow.rs
  - crates/mediagram-game/src/protocol.rs
  - crates/mediagram-game/src/protocol_hill.rs
  - crates/mediagram-game/src/protocol_kopfnuss.rs
  - crates/mediagram-game/src/room.rs
  - crates/mediagram-game/src/room_actions.rs
  - crates/mediagram-game/src/server.rs
  - crates/mediagram-game/src/server_socket.rs
---

## Decided
2026-12-13, the user asked to align the "Mark finished" links on the tablet's Continue grid. They sat right under each plate's caption, which runs one to three lines, so they landed at three heights. The grid is now drawn as lines of tiles in a lazy column, each line as tall as its tallest tile, with the link pushed to the foot of every tile. Gaps and padding stayed 16 dp, as before.

## Tried and ruled out
- Keeping the lazy vertical grid: it places every item at the top of its line and never gives the items one height, so nothing inside an item can reach the line's bottom.
- Fixing the caption to a set number of lines: wastes space on short captions and still breaks on an episode's extra show line.

## Watch out
- The equal height comes from asking each tile its intrinsic height. The poster art is a BoxWithConstraints, which cannot answer that, but its aspectRatio modifier answers from the width before the question reaches it. A tile that puts another subcompose layout (BoxWithConstraints, a lazy row) outside such a modifier will crash at measure time. The Robolectric test of the wall exercises this path.

In the code: android/ui-mobile/src/main/kotlin/ui/catalog/KeptWall.kt (grid branch: `tileLines(..., modifier = Modifier.height(IntrinsicSize.Max))`, tile `Column(modifier.fillMaxHeight())` + `Spacer(Modifier.weight(1f))`), TileLines.kt `tileLines`, PosterArt.kt (`BoxWithConstraints(modifier.aspectRatio(...))`), test ui-mobile/src/test/kotlin/ui/catalog/KeptWallTest.kt.
