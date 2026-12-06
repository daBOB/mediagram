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

# HomePi is the ssh alias for andre@192.168.0.240; it takes a password, so open `ssh -fN HomePi` first.
remote="${MEDIAGRAM_ASSETS_REMOTE:-HomePi:mediagram-assets}"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "${1:-}" in
  pull) for d in assets game_poster; do rsync -au --info=stats1 "$remote/$d/" "$d/"; done ;;
  push) for d in assets game_poster; do rsync -au --mkpath --info=stats1 "$d/" "$remote/$d/"; done ;;
  *) echo "usage: $0 pull|push" >&2; exit 2 ;;
esac
