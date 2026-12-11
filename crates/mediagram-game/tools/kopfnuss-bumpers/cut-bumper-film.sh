#!/usr/bin/env bash
#
# Cuts one bumper film from its frames and its sound, checks it, and only then puts it where it was asked for.
# A film that fails its check is thrown away: the folder a release reads must not hold one, and whatever
# passed there before stays.
#
#   cut-bumper-film.sh <frames-folder> <sound.wav> <film.mp4> [--final]
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
frames="${1:?usage: cut-bumper-film.sh <frames-folder> <sound.wav> <film.mp4> [--final]}" sound="$2" out="$3" final="${4:-}"
# A final has to fit the size the film check holds a release to. A busy picture, confetti or glitter, takes more
# room than a calm one at the same quality, so a final is cut at the best quality step that fits.
steps="16" limit=0 profile=""
if [ "$final" = "--final" ]; then
  steps="20 22 24 26 28 30"
  profile="-profile:v high"
  limit="$(cd "$here" && python3 -c 'from check_bumper_films import MAX_BYTES; print(MAX_BYTES)')"
fi
unchecked="$(dirname "$out")/.unchecked-$(basename "$out")"
trap 'rm -f "$unchecked"' EXIT

# The jaw is shut at 4.6 s: a short fade hides its last slit, and black is held so the boom can ring.
# The colours are BT.709 in the numbers (scale) and in the tags (setparams, which this ffmpeg reads them from).
# Left alone ffmpeg writes BT.601 numbers and no tags, and a player reads an untagged HD film as BT.709:
# every colour would shift.
for crf in $steps; do
  # shellcheck disable=SC2086
  ffmpeg -v error -y -framerate 30 -i "$frames/f%04d.png" -i "$sound" \
    -vf "fade=t=out:st=4.57:d=0.1,tpad=stop_mode=clone:stop_duration=0.8,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=color_primaries=bt709:color_trc=bt709" \
    -c:v libx264 $profile -crf "$crf" -preset slow -c:a aac -b:a 192k -movflags +faststart -t 5.8 "$unchecked"
  if [ "$limit" -eq 0 ] || [ "$(stat -c%s "$unchecked")" -le "$limit" ]; then break; fi
done
# shellcheck disable=SC2086
python3 "$here/check_bumper_films.py" "$unchecked" $final
mv "$unchecked" "$out"
