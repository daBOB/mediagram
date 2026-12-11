#!/usr/bin/env bash
# Makes ios/zeichenbrett/app, the package xtool builds Zeichenbrett from: the iPad's drawing board app.
# It is the Spieltisch controller's code with Zeichenbrett's bundle id, name and icon, and the
# SpieltischBoardOnly flag that keeps the page the drawing board, never a player. Prints the folder.
set -euo pipefail
cd "$(dirname "$0")/.."
SRC=ios/controller
OVER=ios/zeichenbrett
DEST=$OVER/app

mkdir -p "$DEST"
# kept between runs so Swift compiles only what changed
rsync -a --delete --exclude .build --exclude xtool --exclude xtool.yml --exclude Info.plist "$SRC/" "$DEST/"
cp "$OVER/xtool.yml" "$OVER/AppIcon.png" "$DEST/"
# from the controller's plist, so the version and permissions never drift apart
python3 - "$SRC/Info.plist" "$DEST/Info.plist" <<'PY'
import plistlib, sys
with open(sys.argv[1], "rb") as f:
    plist = plistlib.load(f)
plist["CFBundleDisplayName"] = "Zeichenbrett"
plist["SpieltischBoardOnly"] = True
plist["NSLocalNetworkUsageDescription"] = "Zeichenbrett sucht den Fernseher im WLAN."
with open(sys.argv[2], "wb") as f:
    plistlib.dump(plist, f)
PY
echo "$DEST"
