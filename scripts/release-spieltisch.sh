#!/usr/bin/env bash
# Builds Spieltisch's release APK, proves it carries this machine's release
# key, and publishes it to the library channel under its own caption tag. The
# TV boxes' Spieltisch picks it up through the media app, which is not
# released with it. Only this machine holds the key.
#
#   scripts/release-spieltisch.sh              build, check, publish
#   scripts/release-spieltisch.sh --no-publish build and check the signature, then stop
set -euo pipefail
cd "$(dirname "$0")/.."

PUBLISH=1
case "${1:-}" in
  "") ;;
  --no-publish) PUBLISH=0 ;;
  *) echo "usage: $0 [--no-publish]" >&2; exit 2 ;;
esac

EXPECTED_CERT=5840181d3da5f44c9f0185bf4ac3345e5fe08786347350db04aaa6e69df4f576
SDK="${ANDROID_HOME:-$HOME/android-sdk}"
BUILD_TOOLS=$(ls -d "$SDK"/build-tools/*/ | sort -V | tail -1)
export PATH="$BUILD_TOOLS:$PATH"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$SDK/ndk/28.2.13676358}"

OUT=android/spieltisch/build/outputs/apk/release
APK=$OUT/spieltisch-release.apk

# An unsigned build leaves no signed APK; a stale one from an earlier build
# must not stand in for it, nor its dex metadata for this one's.
rm -rf "$OUT"/*.apk "$OUT"/baselineProfiles

# The 3D avatars every 3D game loads are generated and gitignored, and made afresh for each release from the
# Meshy files (scripts/sync-game-assets.sh pull): the tool refuses when they are missing. Copies an older build
# left behind must never stand in: 0.211.0 shipped November's five-clip WebP copies that way, and without any
# the app ships flat figures. They are made outside the app's assets, and the old ones give way only to a finished set.
AVATARS=android/spieltisch/src/main/assets/game-avatars
FRESH=android/spieltisch/build/game-avatars-fresh
rm -rf "$FRESH"
bun crates/mediagram-game/tools/make-ceremony-avatars.mjs --out="$FRESH"
rm -rf "$AVATARS" && mv "$FRESH" "$AVATARS"
if [ "$(ls "$AVATARS"/*.glb 2>/dev/null | wc -l)" -lt 22 ]; then
  echo "refusing to release: $AVATARS must hold all 22 .glb (bun crates/mediagram-game/tools/make-ceremony-avatars.mjs --out=$AVATARS, needs assets/game-night/avatars)" >&2
  exit 1
fi

# Kopfnuss's bumper films are rendered, gitignored and kept on the home server; without them
# the show would name its rounds on a plain card and nobody would notice before game night.
scripts/stage-kopfnuss-bumpers.sh
# The lines Kopfnuss's host says are recorded and gitignored too; without them he hosts the whole show in silence.
scripts/stage-kopfnuss-host-lines.sh
# The show's intro film and the walk-in sounds after it: rendered, recorded and gitignored as well.
scripts/stage-kopfnuss-intro.sh

# The Android controller app rides along, so a phone that joined in the browser can install it from the box.
scripts/stage-controller-apk.sh

# Makes the game client the library embeds, then the library for every ABI.
scripts/build-spieltisch-core.sh
(cd android && ./gradlew -q :spieltisch:assembleRelease)

if [ ! -f "$APK" ]; then
  echo "refusing to publish: no $APK (an unsigned release leaves none: is the release key configured?)" >&2
  exit 1
fi

# A release without its native library dies in MainActivity.onCreate, before it can ever update itself away.
LIBS=$(unzip -Z1 "$APK")
for abi in arm64-v8a armeabi-v7a; do
  if ! grep -qx "lib/$abi/libspieltisch_core.so" <<<"$LIBS"; then
    echo "refusing to publish: $APK has no lib/$abi/libspieltisch_core.so (scripts/build-spieltisch-core.sh builds it)" >&2
    exit 1
  fi
done

CERT=$(apksigner verify --print-certs "$APK" | sed -n 's/^Signer #1 certificate SHA-256 digest: //p')
if [ "$CERT" != "$EXPECTED_CERT" ]; then
  echo "refusing to publish: $APK is signed by '${CERT:-nothing}', not the release key" >&2
  exit 1
fi
echo "signed with the release key: $APK"

if [ "$PUBLISH" -eq 0 ]; then
  echo "--no-publish: stopping before the dex metadata and the upload"
  exit 0
fi

# AGP writes one dex-metadata file per ART profile format when the app has a
# baseline profile; the channel carries the one for API 31 and up. Spieltisch
# has none today, so with nothing there the release goes out without a profile.
PROFILE=()
if [ -f "$OUT/output-metadata.json" ]; then
  DM_NAME=$(jq -r '[.baselineProfiles[]? | select(.minApi == 31) | .baselineProfiles[0]][0] // empty' "$OUT/output-metadata.json")
  if [ -n "$DM_NAME" ]; then
    if [ ! -f "$OUT/$DM_NAME" ]; then
      echo "refusing to publish: $OUT/output-metadata.json names $DM_NAME, which is not there" >&2
      exit 1
    fi
    PROFILE=(--profile "$OUT/$DM_NAME")
  fi
fi

# From source, so the command always matches this checkout (the installed
# uploader can lag main).
cargo run -q --release -p mediagram -- publish-app "$APK" ${PROFILE[@]+"${PROFILE[@]}"}

# The iOS controller goes out with the same release: each funstation re-signs it onto the
# household iPhones at their next plug-in. A failure here leaves the published APK alone.
scripts/funstation/push-ios-controller.sh ||
  echo "the iOS controller app was not pushed: run scripts/funstation/push-ios-controller.sh" >&2
