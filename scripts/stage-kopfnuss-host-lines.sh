#!/usr/bin/env bash
#
# Copies the lines Kopfnuss's host says, and their list, into the Spieltisch app's assets, where the TV
# page finds them (android/spieltisch/src/main/kotlin/GamePageClient.kt). The lines are recorded, kept
# beside the bumper films and not in git.
#
# A release without them has a host who says nothing all night: this step says so on stderr and goes on,
# as the bumper films' step does for a film that is missing. A list that names a recording which is not
# there stops the release, since he would pick that line and stay silent where he has something to say.
#
# scripts/release-spieltisch.sh runs it; a build made by hand (funstation's) has to run it first.
#
#   stage-kopfnuss-host-lines.sh [<lines-folder> [<app-assets-folder>]]
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

FROM="${1:-assets/game-night/kopfnuss-host}"
TO="${2:-android/spieltisch/src/main/assets/kopfnuss-host}"

mkdir -p "$TO"
rm -f "$TO"/*.ogg "$TO"/*.jpg "$TO/manifest.json" # a line taken off the list must not ship from an older release's copy
if [ ! -f "$FROM/manifest.json" ]; then
  echo "$FROM/manifest.json is missing: Kopfnuss's host says nothing in this release" >&2
  exit 0
fi
files=$(jq -r '.lines[].file' "$FROM/manifest.json")
for file in $files; do
  [ -f "$FROM/$file" ] || { echo "refusing to stage: $FROM/manifest.json names $file, which is not there" >&2; exit 1; }
done
for file in $files; do
  cp "$FROM/$file" "$TO/"
done
cp "$FROM/manifest.json" "$TO/"
# The stand-by card every game shows while it waits for a phone (the user's own picture, not ours to publish).
if [ -f "$FROM/stand-by.jpg" ]; then
  cp "$FROM/stand-by.jpg" "$TO/"
else
  echo "$FROM/stand-by.jpg is missing: a paused game shows a plain card" >&2
fi
echo "staged $(wc -w <<<"$files") host lines in $TO"
