---
title: "Game-night avatars and posters live on the home server, not in git"
author: Andre
date: 2026-12-05
branch: main
cost: { minutes: 1, tokens: 3528 }
id: l-aec895eb
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-core/tests/shows_upsert_covers_schema.rs
  - scripts/check.sh
  - docs/project-changelog.md
  - scripts/release-spieltisch.sh
---

## Decided
2026-12-05, the user chose: the game-night assets (Meshy avatars under assets/, game posters) are kept on the home server (HomePi, 192.168.0.240) and copied into a checkout with a sync script; they are not committed. They were about 4.8 GB staged in the main checkout's index and never committed, the only copy, one `git reset` away from being lost.
Of the avatar backups, only the newest (before the Spielwiese clips, 2026-11-22) is kept; the four older ones were deleted at the user's word.

## Tried and ruled out
- Plain commits: would add about 4.8 GB to a public repository whose history is already 2.85 GB, and funstation clones it.
- Git LFS: not installed here, and GitHub's free LFS quota is small for 4 to 8 GB.

## Watch out
- Until the copy to the server is verified by checksum, the files stay staged in the main checkout; only then are they unstaged and ignored. Unstaging drops the older staged versions of 51 avatar files (they matched the deleted 2026-11-16 backup).
- The tools and the Spieltisch release read the assets from inside the checkout, so a release worktree must pull them first.

In the code: scripts/sync-game-assets.sh pull|push (rsync -au, never deletes; MEDIAGRAM_ASSETS_REMOTE overrides the default andre@192.168.0.240:mediagram-assets); scripts/release-spieltisch.sh checks for assets/game-night/avatars; the HomePi ssh login needs a password, so a session reuses a connection opened with `ssh -fN HomePi`.
