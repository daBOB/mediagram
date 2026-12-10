#!/usr/bin/env bash
# Makes the unsigned iOS apps on this machine and copies them to every funstation, where the iPhone
# service signs them onto each household device at its next plug-in: Spieltisch for iPhones,
# Zeichenbrett (the drawing board) for iPads. Swift and Apple's SDK live only here, so funstation
# never makes the apps itself.
#
#   scripts/funstation/push-ios-controller.sh            the funstations below
#   FUNSTATIONS="mediagram@host" scripts/funstation/...  others
#
# A funstation that cannot be reached only warns: the release that called this has already happened.
set -uo pipefail

export PATH="$HOME/.local/share/swiftly/bin:$HOME/.local/bin:$PATH"
FUNSTATIONS=${FUNSTATIONS:-"mediagram@192.168.0.42 mediagram@100.125.21.26"}
DIR=.local/share/funstation-iphone
cd "$(dirname "$0")/../.." || exit 1

# Prints the .ipa xtool made in the package folder $1.
make_ipa() {
  local out ipa
  out=$(cd "$1" && xtool dev build --ipa 2>&1) || { echo "$out" >&2; echo "push-ios-controller: $1 did not build" >&2; return 1; }
  ipa=$(printf '%s\n' "$out" | sed -n 's/^Wrote to //p' | tail -n 1)
  case "$ipa" in /*) ;; *) ipa="$1/$ipa" ;; esac
  [ -f "$ipa" ] || { echo "$out" >&2; echo "push-ios-controller: no .ipa found in $1" >&2; return 1; }
  echo "$ipa"
}

spieltisch=$(make_ipa ios/controller) || exit 1
zeichenbrett=$(make_ipa "$(scripts/prepare-zeichenbrett-package.sh)") || exit 1

for host in $FUNSTATIONS; do
  # copied beside the old ones and renamed, so the service never signs half a file
  if ssh -o ConnectTimeout=5 -o BatchMode=yes "$host" "mkdir -p $DIR" &&
    scp -q -o ConnectTimeout=5 -o BatchMode=yes "$spieltisch" "$host:$DIR/Spieltisch.ipa.tmp" &&
    scp -q -o ConnectTimeout=5 -o BatchMode=yes "$zeichenbrett" "$host:$DIR/Zeichenbrett.ipa.tmp" &&
    ssh -o ConnectTimeout=5 -o BatchMode=yes "$host" "mv $DIR/Spieltisch.ipa.tmp $DIR/Spieltisch.ipa && mv $DIR/Zeichenbrett.ipa.tmp $DIR/Zeichenbrett.ipa"; then
    echo "push-ios-controller: $host has the new Spieltisch and Zeichenbrett apps"
  else
    echo "push-ios-controller: $host not reached, it keeps its old apps (run this script again later)" >&2
  fi
done
