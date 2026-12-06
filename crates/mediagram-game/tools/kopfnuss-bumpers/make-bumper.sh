#!/usr/bin/env bash
#
# One bumper film from its name: mix the sound, render the frames, cut both together, lay twelve frames
# out on a sheet to look at, and check the file.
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
  kind=final res="1920 1080" quality="-profile:v high -crf 20" check="--final"
  out="$root/assets/game-night/kopfnuss-bumpers/films/$film.mp4"
else
  kind=draft res="960 540" quality="-crf 16" check=""
  out="$work/draft.mp4"
fi
shots="$work/$kind"
mkdir -p "$shots" "$(dirname "$out")"

# What this film's picture is made from: its name and place, the place's module, and everything shared.
# Another film's place, the sound and the tests are not part of it, so changing those keeps the frames.
row="$(cd "$here" && python3 -c 'import sys; from bumper_rounds import ROUNDS; print(*ROUNDS[sys.argv[1]])' "$film")"
shared="$(find "$here" "$here/../kopfnuss-arena" -maxdepth 1 -name '*.py' ! -name 'test_*' ! -name 'mix_*' \
  ! -name 'check_*' ! -name 'bumper_sound_takes.py' ! -name 'bumper_rounds.py' ! -name 'place_*' | sort)"
# shellcheck disable=SC2086  # one path per word; the kit's paths have no spaces
built_from="$(cat $shared "$here/${row##* }.py" | sha256sum | cut -d' ' -f1) $row $res"
if [ "$(cat "$shots/built-from" 2>/dev/null)" != "$built_from" ]; then
  rm -rf "$shots/frames"
  echo "$built_from" > "$shots/built-from"
fi

python3 "$here/mix_bumper_sound.py" "$film" "$work/sound.wav" # first: a missing take must not cost a render
# shellcheck disable=SC2086
blender -b --factory-startup --python-exit-code 1 --python "$here/build_bumper.py" -- \
  "$film" "$shots" --anim --res $res --samples 48 > "$shots/render.log" 2>&1 || { tail -n 20 "$shots/render.log" >&2; exit 1; }
count="$(find "$shots/frames" -name 'f*.png' | wc -l)"
[ "$count" -eq 150 ] || { echo "$count frames, not 150 (see $shots/render.log)" >&2; exit 1; }

# The jaw is shut at 4.6 s: a short fade hides its last slit, and black is held so the boom can ring.
# shellcheck disable=SC2086
ffmpeg -v error -y -framerate 30 -i "$shots/frames/f%04d.png" -i "$work/sound.wav" \
  -vf "fade=t=out:st=4.57:d=0.1,tpad=stop_mode=clone:stop_duration=0.8,format=yuv420p" \
  -c:v libx264 $quality -preset slow -c:a aac -b:a 192k -movflags +faststart -t 5.8 "$out"
(cd "$shots/frames" && magick montage f0008.png f0022.png f0040.png f0052.png f0064.png f0080.png f0096.png \
  f0112.png f0124.png f0132.png f0136.png f0139.png -tile 3x4 -geometry 640x360+3+3 -background '#111' "$work/sheet-$kind.jpg")
# shellcheck disable=SC2086
python3 "$here/check_bumper_films.py" "$out" $check
echo "$out"
echo "$work/sheet-$kind.jpg"
