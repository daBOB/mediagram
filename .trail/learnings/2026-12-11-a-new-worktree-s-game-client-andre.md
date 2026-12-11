---
title: "A new worktree's game client needs its dependencies installed before the typecheck means anything"
author: Andre
date: 2026-12-11
branch: main
cost: { minutes: 1, tokens: 1785 }
id: l-2246d469
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-game/client/tsconfig.json
---

## Decided
Before typechecking or testing the game client in a new worktree, run `bun install --frozen-lockfile` in its client folder first, because otherwise the typecheck fails for a reason that has nothing to do with the code.

## Watch out
- In a worktree without node_modules, `bunx tsc --noEmit -p .` does not fail cleanly. bunx fetches a TypeScript of its own, prints "Saved lockfile", and then stops at "Cannot find type definition file for 'vite/client'". That looks like a broken tsconfig, but it is only the missing dependencies; the code was fine.
- A frozen install leaves bun.lock untouched; check `git status` in the client folder if bunx ran first.

In the code: crates/mediagram-game/client (tsconfig names vite/client in its types).
