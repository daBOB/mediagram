#!/usr/bin/env bash
#
# Copies Kopfnuss's intro film and the sounds of the players walking in after it into the Spieltisch app's
# assets, where the TV page finds them (android/spieltisch/src/main/kotlin/GamePageClient.kt). They are
# rendered and recorded, kept beside the bumper films and not in git.
#
# A release without the film opens the show on a KOPFNUSS card for the film's 30 s; without a walk-in sound
# the player walks in unannounced. This step says so on stderr and goes on, as the bumper films' step does.
#
# scripts/release-spieltisch.sh runs it; a build made by hand (funstation's) has to run it first.
#
#   stage-kopfnuss-intro.sh [<intro-folder> [<app-assets-folder>]]
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

FROM="${1:-assets/game-night/kopfnuss-intro}"
TO="${2:-android/spieltisch/src/main/assets/kopfnuss-intro}"
# One per avatar (crates/mediagram-game/src/avatars.rs), and one for a player without one.
CALLED=(android armour-hero bear bodybuilder bunny cat dark-knight fashion-doll fox frog ghost granny hedgehog mummy
  panda piglet princess raccoon samurai vampire witch yeti anyone)

mkdir -p "$TO"
rm -f "$TO"/*.mp4 "$TO"/*.ogg # a file taken back for rework must not ship from an older release's copy
staged=0
for file in intro.mp4 "${CALLED[@]/#/entrance-}"; do
  case "$file" in *.mp4) ;; *) file="$file.ogg" ;; esac
  if [ -f "$FROM/$file" ]; then
    cp "$FROM/$file" "$TO/"
    staged=$((staged + 1))
  else
    echo "$FROM/$file is missing: the show's intro goes without it (scripts/sync-game-assets.sh pull)" >&2
  fi
done
echo "staged $staged of $((${#CALLED[@]} + 1)) intro files in $TO"
