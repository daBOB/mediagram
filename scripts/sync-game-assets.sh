#!/usr/bin/env bash
#
# Copies the game-night assets (avatars under assets/, game_poster/) between a checkout and the
# home server, where they live instead of git: several GB of binaries, paid for in Meshy credits,
# would multiply the size of a public repository that funstation clones.
#
#   scripts/sync-game-assets.sh pull   # server -> this checkout (a fresh clone or release worktree)
#   scripts/sync-game-assets.sh push   # this checkout -> server, after making or changing assets
#
# Never deletes, and never overwrites a newer file on the receiving side; remove a file on both
# sides by hand. MEDIAGRAM_ASSETS_REMOTE overrides where the server copy is.
set -euo pipefail

# HomeStorage is the home box's share (//192.168.0.240/HomeStorage) mounted at /media/HomeStorage; a machine
# without that mount mounts it there, or names another copy (an rsync path, host:dir over ssh) instead.
remote="${MEDIAGRAM_ASSETS_REMOTE:-/media/HomeStorage/mediagram-assets}"
# a local copy must already exist: an unmounted share leaves an empty folder that would take a push onto this disk
[[ $remote == *:* || -d $remote ]] || { echo "$remote not found: is HomeStorage mounted?" >&2; exit 1; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "${1:-}" in
  pull) for d in assets game_poster; do rsync -au --info=stats1 "$remote/$d/" "$d/"; done ;;
  push) for d in assets game_poster; do rsync -au --mkpath --info=stats1 "$d/" "$remote/$d/"; done ;;
  *) echo "usage: $0 pull|push" >&2; exit 2 ;;
esac
