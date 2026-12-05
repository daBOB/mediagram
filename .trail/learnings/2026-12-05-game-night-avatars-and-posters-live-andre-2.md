---
title: "Game-night avatars and posters live on the home server, not in git"
author: Andre
date: 2026-12-05
branch: main
cost: { minutes: 6, tokens: 42591 }
id: l-61f11364
scope: repo
status: active
replaces: l-aec895eb
src: agent
touches:
  - Cargo.lock
  - Cargo.toml
  - android/app/build.gradle.kts
  - android/spieltisch/build.gradle.kts
  - crates/mediagram-core/tests/shows_upsert_covers_schema.rs
  - crates/mediagram-game/Cargo.toml
  - crates/mediagram-game/client/package.json
  - crates/spieltisch-core/Cargo.toml
  - docs/project-changelog.md
  - ios/controller/Info.plist
---

## Decided
2026-12-05, the user chose: the game-night binaries (Meshy avatar .glb files, posters and other images) are kept on the home server (HomePi, 192.168.0.240, folder ~/mediagram-assets) and copied into a checkout with a sync script; git ignores them. They had sat about 4.8 GB staged in the main checkout's index, never committed, the only copy. The avatar tools beside them (Python and shell scripts, viewer pages, Meshy task lists) are text and stay visible to git.
Of the avatar backup folders only the newest (before the Spielwiese clips, 2026-11-22) is kept; four older ones were deleted at the user's word.

## Tried and ruled out
- Plain commits: would add about 4.8 GB to a public repository whose history is already 2.85 GB, and funstation clones it.
- Git LFS: not installed here, and GitHub's free LFS quota is small for 4 to 8 GB.

## Watch out
- The index held a third state of 44 avatar files, matching neither the files on disk nor any backup; `git rm --cached` refused to drop it. Those versions were saved on the server under avatars/_staged-in-git-index-until-2026-12-06/ before the index was cleared. Check the index for such states before unstaging anything binary.
- The HomePi login takes a password: open `ssh -fN HomePi` (an 8 h shared connection) first; connecting by IP does not reuse it.
- The tools and the Spieltisch release read the assets from inside the checkout, so a fresh clone or release worktree runs the pull first. A pull also brings the two old-state folders (about 1.6 GB).
- The server copy sits on the Pi's SD card: two copies now, not a backup.

In the code: scripts/sync-game-assets.sh pull|push (rsync -au, never deletes; MEDIAGRAM_ASSETS_REMOTE overrides HomePi:mediagram-assets); .gitignore (/game_poster/, /assets/**/*.glb|jpg|png, /assets/**/_backup-*/); scripts/release-spieltisch.sh checks assets/game-night/avatars.
