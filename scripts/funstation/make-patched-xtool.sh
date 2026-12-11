#!/usr/bin/env bash
# Makes the xtool funstation signs the iPhone controller with: upstream's release plus
# iphone/xtool-full-team.patch, built the way upstream builds it (its Docker image, an AppImage).
#
# Why a patch: xtool asks Apple to register the phone on every install. A free Apple ID takes
# three iPhones within 7 days; once it is full Apple answers 403 even for a phone that is already
# registered, so no iPhone could be installed on or re-signed until a place ran out. The patch
# looks the phone up in the team's list on a 403 and carries on when it is there. It also adds
# `xtool ds devices set-status <id> ENABLED|DISABLED`.
#
# Prints the file and its sha256; setup-funstation.sh accepts that sum beside upstream's.
# Copy it to a funstation as ~/.local/bin/xtool (mode 755).
set -euo pipefail
VERSION=1.24.0
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
work="${XTOOL_WORK:-$HOME/.cache/xtool-patched}"

mkdir -p "$work"
if [ ! -d "$work/xtool/.git" ]; then
  git clone --quiet --depth 1 --branch "$VERSION" https://github.com/xtool-org/xtool.git "$work/xtool"
fi
cd "$work/xtool"
git checkout --quiet -- .
git apply "$here/iphone/xtool-full-team.patch"
XTOOL_VERSION="$VERSION-full-team" docker compose run --build --rm -T -e XTOOL_VERSION xtool Linux/build.sh
out="$work/xtool/Linux/packages/xtool-x86_64.AppImage"
sha256sum "$out"
