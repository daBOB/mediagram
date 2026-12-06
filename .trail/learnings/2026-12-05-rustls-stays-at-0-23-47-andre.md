---
title: rustls stays at 0.23.47 because later versions deprecate the ring provider the core uses
author: Andre
date: 2026-12-05
branch: main
cost: { minutes: 15, tokens: 222757 }
id: l-b2f387e9
scope: repo
status: active
src: agent
touches:
  - crates/mediagram-core/tests/shows_upsert_covers_schema.rs
  - scripts/check.sh
  - docs/project-changelog.md
  - crates/mediagram-core/Cargo.toml
  - crates/mediagram-core/src/http.rs
---

## Decided
2026-12-05, closing RustSec advisories: rustls was pinned in the lockfile to 0.23.47. Its four advisories are fixed from 0.23.46, and 0.23.48 marks `rustls::crypto::ring::default_provider` deprecated ("no support for post-quantum algorithms"), which fails clippy's -D warnings in the core and the TMDB crate. The core picks ring over aws-lc-rs on purpose, so as not to build a second native crypto stack.

## Tried and ruled out
- Taking 0.23.48 and silencing the warning: hides the real question.
- Switching to aws-lc-rs as part of a cleanup: a design choice of its own, not a dependency bump.

## Watch out
A plain `cargo update` moves rustls past 0.23.47 and clippy fails. Either pin again (`cargo update -p rustls --precise 0.23.47`) or decide the provider question. The same update round moved rusqlite to 0.41 for a patched SQLite, which raised the workspace's declared Rust to 1.89.

In the code: crates/mediagram-core/Cargo.toml (ring choice, comment at line 49), crates/mediagram-core/src/http.rs:23,34; scripts/check.sh now runs cargo audit first.
