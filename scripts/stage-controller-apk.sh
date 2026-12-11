#!/usr/bin/env bash
#
# Makes the two Android apps of the controller project and puts them in the Spieltisch app's assets:
# Spieltisch, the controller, and Zeichenbrett, Kritzelei's drawing board for a tablet. The box hands
# them to Android devices that joined in the browser ("Spieltisch-App installieren", /spieltisch.apk;
# "Zeichenbrett-App installieren", /zeichenbrett.apk).
# Generated and gitignored, like the avatars; scripts/release-spieltisch.sh runs it.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

(cd android && ./gradlew -q :controller:assembleRelease)
OUT=android/controller/build/outputs/apk
mkdir -p android/spieltisch/src/main/assets
for pair in spieltisch:spieltisch-controller.apk zeichenbrett:zeichenbrett.apk; do
  APK=$OUT/${pair%%:*}/release/controller-${pair%%:*}-release.apk
  if [ ! -f "$APK" ]; then
    echo "no $APK (an unsigned release leaves none: is the release key configured?)" >&2
    exit 1
  fi
  cp "$APK" "android/spieltisch/src/main/assets/${pair##*:}"
done
