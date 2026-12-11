#!/usr/bin/env bash
#
# One bumper film from its name: mix the sound, render the frames, lay twelve of them out on a sheet to look
# at, then cut frames and sound together. The film is checked before it is put in its place (cut-bumper-film.sh).
#
#   make-bumper.sh <film>           draft, 960x540 -> ~/.cache/kopfnuss-arena/bumpers/<film>/draft.mp4
#   make-bumper.sh <film> --final   1920x1080      -> assets/game-night/kopfnuss-bumpers/films/<film>.mp4
#
# <film> is a key of bumper_rounds.ROUNDS, and its voice take has to exist (bumper_sound_takes.py).
# Frames are kept between runs, so a stopped render picks up where it stopped; frames made from other
# sources than today's are thrown away first.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
film="${1:?usage: make-bumper.sh <film> [--final]}"
work="$HOME/.cache/kopfnuss-arena/bumpers/$film"
if [ "${2:-}" = "--final" ]; then
  kind=final res="1920 1080" check="--final"
  out="$root/assets/game-night/kopfnuss-bumpers/films/$film.mp4"
else
  kind=draft res="960 540" check=""
  out="$work/draft.mp4"
fi
shots="$work/$kind"
mkdir -p "$shots" "$(dirname "$out")"

samples=48
[ "$kind" = draft ] && samples="${BUMPER_SAMPLES:-48}" # a quick look at many drafts can do with fewer; a final never
# shellcheck disable=SC2086
built_from="$(python3 "$here/bumper_built_from.py" "$film" $res $samples)"
if [ "$(cat "$shots/built-from" 2>/dev/null)" != "$built_from" ]; then
  rm -rf "$shots/frames"
  echo "$built_from" > "$shots/built-from"
fi

python3 "$here/mix_bumper_sound.py" "$film" "$work/sound.wav" # first: a missing take must not cost a render
# shellcheck disable=SC2086
blender -b --factory-startup --python-exit-code 1 --python "$here/build_bumper.py" -- \
  "$film" "$shots" --anim --res $res --samples $samples > "$shots/render.log" 2>&1 || { tail -n 20 "$shots/render.log" >&2; exit 1; }
count="$(find "$shots/frames" -name 'f*.png' | wc -l)"
[ "$count" -eq 150 ] || { echo "$count frames, not 150 (see $shots/render.log)" >&2; exit 1; }

(cd "$shots/frames" && magick montage f0008.png f0022.png f0040.png f0052.png f0064.png f0080.png f0096.png \
  f0112.png f0124.png f0132.png f0136.png f0139.png -tile 3x4 -geometry 640x360+3+3 -background '#111' "$work/sheet-$kind.jpg")
echo "$work/sheet-$kind.jpg"
# shellcheck disable=SC2086
"$here/cut-bumper-film.sh" "$shots/frames" "$work/sound.wav" "$out" $check
echo "$out"
