#!/usr/bin/env bash
#
# Copies the bumper films Kopfnuss plays into the Spieltisch app's assets, where the TV page
# finds them (android/spieltisch/src/main/kotlin/GamePageClient.kt). The films are rendered,
# kept on the home server and not in git (scripts/sync-game-assets.sh pull). A build made
# without this step shows each round's name on a card instead of its film.
#
# scripts/release-spieltisch.sh runs it; a build made by hand (funstation's) has to run it first.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# One per part of the show that has a film: Bumper::film in crates/mediagram-game/src/kopfnuss_stage.rs.
FILMS=(questions climb)
FROM=assets/game-night/kopfnuss-bumpers/films
TO=android/spieltisch/src/main/assets/kopfnuss-bumpers

for film in "${FILMS[@]}"; do
  if [ ! -f "$FROM/$film.mp4" ]; then
    echo "$FROM/$film.mp4 is missing (scripts/sync-game-assets.sh pull)" >&2
    exit 1
  fi
done
mkdir -p "$TO"
for film in "${FILMS[@]}"; do
  cp "$FROM/$film.mp4" "$TO/"
done
echo "staged ${#FILMS[@]} bumper films in $TO"
