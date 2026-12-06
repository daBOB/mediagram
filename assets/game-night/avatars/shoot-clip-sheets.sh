#!/usr/bin/env bash
# One contact sheet per clip: one block of rows per camera view, at each fraction in FRACS.
# Usage: [FRACS="0.2 0.4"] [VIEWS="0 90"] [SIZE=600x750] [CROP=600x420+0+40] shoot-clip-sheets.sh <model under avatars/> <out dir> [clip...]
# VIEWS are orbit angles around the model (0 = front, 90 = its left side, 180 = back).
# With no clips named, every clip in the file is shot.
set -euo pipefail
B="$(dirname "$0")/br.sh"
model="$1"; out="$2"; shift 2; mkdir -p "$out"
FRACS=${FRACS:-"0.2 0.4 0.6 0.8"}
SIZE=${SIZE:-600x750}
CROP=${CROP:-$SIZE+0+0}
VIEWS=${VIEWS:-"0 90"}
cols=$(wc -w <<<"$FRACS"); [ "$cols" -gt 6 ] && cols=6
"$B" viewport "$SIZE" >/dev/null
"$B" goto "http://127.0.0.1:8791/?m=$model&t=$(date +%s)" >/dev/null
for _ in $(seq 1 30); do
  [ "$("$B" js "String((window.clips||[]).length)")" != "0" ] && break
  sleep 1
done
"$B" js "document.querySelector('nav').style.display='none'; 'ok'" >/dev/null
clips=("$@"); [ ${#clips[@]} -eq 0 ] && read -ra clips <<<"$("$B" js "Array.from(window.clips||[]).join(' ')")"
for clip in "${clips[@]}"; do
  # play before pausing: a clip set while paused is sometimes never applied and the model stays in its T-pose
  "$B" js "(() => { const mv = document.getElementById('mv'); mv.animationName = '$clip'; mv.play(); return 'ok'; })()" >/dev/null
  sleep 0.5
  "$B" js "(() => { document.getElementById('mv').pause(); return 'ok'; })()" >/dev/null
  for tag in $VIEWS; do
    "$B" js "(() => { const mv = document.getElementById('mv'); mv.cameraOrbit = '${tag}deg 80deg auto'; mv.jumpCameraToGoal(); return 'ok'; })()" >/dev/null
    for f in $FRACS; do
      # set the time twice: right after loading, the viewer sometimes drops the first one and the shot shows the T-pose
      for _ in 1 2; do
        "$B" js "(() => { const mv = document.getElementById('mv'); mv.currentTime = mv.duration * $f; return 'ok'; })()" >/dev/null
        sleep 0.6
      done
      "$B" screenshot --viewport "$out/$clip-$tag-$f.png" >/dev/null
      magick "$out/$clip-$tag-$f.png" -crop "$CROP" +repage -gravity NorthWest -fill white -pointsize 22 -annotate +8+6 "$f" "$out/$clip-$tag-$f.png"
    done
  done
  shots=(); for tag in $VIEWS; do for f in $FRACS; do shots+=("$out/$clip-$tag-$f.png"); done; done
  magick montage "${shots[@]}" -tile "${cols}x" -geometry +2+2 -background '#444' "$out/sheet-$clip.png"
  magick "$out/sheet-$clip.png" -resize 50% "$out/sheet-$clip.png"
  echo "$out/sheet-$clip.png"
done
