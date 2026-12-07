---
title: Give a new machine a copy of the xtool session instead of a fresh Apple ID login
author: Andre
date: 2026-12-06
branch: feat/iphone-setup
id: l-6b8720a5
scope: repo
status: active
src: agent
touches:
  - scripts/setup-funstation.sh
  - scripts/funstation/iphone/funstation_iphone/phone.py
---

## Decided
Every machine that signs the iPhone controller (the dev box, funstation 1, funstation 2) uses one copied xtool session, so they all sign with the same development certificate. On a free Apple ID, a fresh `xtool auth login` may create a new certificate and revoke the old one, and every app the others signed would stop opening. Nobody has tested whether xtool 1.24.0 actually does that. Until someone does, copying is the only safe way.

## Tried and ruled out
- Fresh `xtool auth login` over ssh on each funstation (the design's first idea): untested, and a revoked certificate stops every household iPhone's controller at once.

## Watch out
- The session is the whole `~/.config/xtool/data` folder: the auth token plus the team's certificate and key. Keep it at mode 600 and never put it in the repo.
- The token on the dev box runs until July 2027. When it runs out, sign in again on one machine and copy the folder to the others.

In the code:
- scripts/setup-funstation.sh: the iPhone controller step prints the copy command when there is no session
- scripts/funstation/iphone/funstation_iphone/phone.py: `signed_in()` reads `xtool auth status`
