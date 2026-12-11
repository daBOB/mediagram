#!/usr/bin/env bash
#
# Makes the Android controller app and puts it in the Spieltisch app's assets. The box hands it to
# Android phones that joined in the browser ("Spieltisch-App installieren", /spieltisch.apk).
# Generated and gitignored, like the avatars; scripts/release-spieltisch.sh runs it.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

(cd android && ./gradlew -q :controller:assembleRelease)
APK=android/controller/build/outputs/apk/release/controller-release.apk
if [ ! -f "$APK" ]; then
  echo "no $APK (an unsigned release leaves none: is the release key configured?)" >&2
  exit 1
fi
mkdir -p android/spieltisch/src/main/assets
cp "$APK" android/spieltisch/src/main/assets/spieltisch-controller.apk
