#!/usr/bin/env bash
# Serve the avatar viewer pages on http://127.0.0.1:8791 (pages: /, cast.html, concepts.html, presets.html, compare.html).
# The pages load models from avatars/<name>/<name>.glb, so serve from a folder holding the pages plus an avatars link.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dir=${1:-$(mktemp -d)}
cp "$here"/*.html "$here"/*.json "$here"/*.png "$dir"/
ln -sfn "$(dirname "$here")" "$dir/avatars"
cd "$dir" && exec python3 -m http.server 8791 --bind 127.0.0.1
