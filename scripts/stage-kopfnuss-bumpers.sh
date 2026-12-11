#!/usr/bin/env bash
#
# Copies the bumper films Kopfnuss plays into the Spieltisch app's assets, where the TV page
# finds them (android/spieltisch/src/main/kotlin/GamePageClient.kt). The films are rendered,
# kept on the home server and not in git (scripts/sync-game-assets.sh pull).
#
# A release ships the films that exist: a round whose film is not there yet is named on stderr
# and shows its name on a card instead, as a build made without this step does for every round.
# A film that is there must pass its check, or nothing is staged.
#
# scripts/release-spieltisch.sh runs it; a build made by hand (funstation's) has to run it first.
#
#   stage-kopfnuss-bumpers.sh [<films-folder> [<app-assets-folder>]]   the folders are given by the kit's test
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# One per step of the show: ShowStep::film in crates/mediagram-game/src/kopfnuss_show.rs.
FILMS=(questions kritzelei gleich-und-gleich der-reihe-nach stammpublikum spruchreif poster-raten grenzfall letztes-wort hot-seat preisfrage eulenspiegel im-bilde climb)
FROM="${1:-assets/game-night/kopfnuss-bumpers/films}"
TO="${2:-android/spieltisch/src/main/assets/kopfnuss-bumpers}"

there=() paths=()
for film in "${FILMS[@]}"; do
  if [ -f "$FROM/$film.mp4" ]; then
    there+=("$film") paths+=("$FROM/$film.mp4")
  else
    echo "$FROM/$film.mp4 is missing: the round shows its name on a card (scripts/sync-game-assets.sh pull)" >&2
  fi
done
# Being there is not enough: a draft, a film that failed its check or one film copied under two names would ship.
if [ ${#paths[@]} -gt 0 ]; then
  python3 crates/mediagram-game/tools/kopfnuss-bumpers/check_bumper_films.py --final "${paths[@]}"
fi
mkdir -p "$TO"
for film in "${FILMS[@]}"; do
  rm -f "$TO/$film.mp4" # a film taken back for rework must not ship from an older release's copy
done
for film in "${there[@]}"; do
  cp "$FROM/$film.mp4" "$TO/"
done
echo "staged ${#there[@]} of ${#FILMS[@]} bumper films in $TO"
