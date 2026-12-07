#!/usr/bin/env bash
# Makes the unsigned iOS controller app on this machine and copies it to every funstation, where
# the iPhone service signs it onto each household iPhone at its next plug-in. Swift and Apple's SDK
# live only here, so funstation never makes the app itself.
#
#   scripts/funstation/push-ios-controller.sh            the funstations below
#   FUNSTATIONS="mediagram@host" scripts/funstation/...  others
#
# A funstation that cannot be reached only warns: the release that called this has already happened.
set -uo pipefail

export PATH="$HOME/.local/share/swiftly/bin:$HOME/.local/bin:$PATH"
FUNSTATIONS=${FUNSTATIONS:-"mediagram@192.168.0.42 mediagram@100.125.21.26"}
DEST=.local/share/funstation-iphone/Spieltisch.ipa
cd "$(dirname "$0")/../../ios/controller" || exit 1

out=$(xtool dev build --ipa 2>&1) || { echo "$out"; echo "push-ios-controller: the app did not build" >&2; exit 1; }
ipa=$(printf '%s\n' "$out" | sed -n 's/^Wrote to //p' | tail -n 1)
[ -f "$ipa" ] || { echo "$out"; echo "push-ios-controller: no .ipa found" >&2; exit 1; }

for host in $FUNSTATIONS; do
  # copied beside the old one and renamed, so the service never signs half a file
  if ssh -o ConnectTimeout=5 -o BatchMode=yes "$host" "mkdir -p \"\$(dirname $DEST)\"" &&
    scp -q -o ConnectTimeout=5 -o BatchMode=yes "$ipa" "$host:$DEST.tmp" &&
    ssh -o ConnectTimeout=5 -o BatchMode=yes "$host" "mv $DEST.tmp $DEST"; then
    echo "push-ios-controller: $host has the new controller app"
  else
    echo "push-ios-controller: $host not reached, it keeps its old app (run this script again later)" >&2
  fi
done
