#!/usr/bin/env bash
# Build one avatar from Meshy's two animation files (10 clips + Indoor Swing; Meshy takes at most 10 per call).
# Usage: make-avatar.sh <name> [tail] [strays]
#   in:  <name>/<name>-meshy-10.glb, <name>/<name>-meshy-swing.glb
#   out: <name>/<name>-master.glb (4K textures) and <name>/<name>.glb (the game copy, 2K textures)
# "tail" rebinds a boneless tail to the hips; only for characters that have one, since the script
# rebinds whatever sits behind the hips (a cape or a skirt would stop following the legs).
# "strays" drops thin loose cards Meshy sometimes builds beside a figure (drop_stray_pieces_gltf.py).
set -euo pipefail
cd "$(dirname "$0")"
n=$1
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
others=Happy_Jump,Checkout_Gesture,Gentlemans_Bow,Formal_Bow,Punch_Combo,Shake_It_Off_Dance,Indoor_Swing
python3 -I swap_clip_gltf.py "$n/$n-meshy-10.glb" + "$n/$n-meshy-swing.glb" Indoor_Swing "$T/a.glb" >/dev/null
python3 -I rename_clips_gltf.py "$T/a.glb" "$T/b.glb" Happy_jump_f=Happy_Jump Punch_Combo_3=Punch_Combo >/dev/null
# the arm tilt that keeps raised paws out of the head: 40 deg in general, 60 for the wave (measured on the fox)
python3 -I widen_raised_arms_gltf.py "$T/b.glb" "$T/c.glb" 40 "Big_Wave_Hello,$others" >/dev/null
python3 -I widen_raised_arms_gltf.py "$T/c.glb" "$T/d.glb" 60 "Idle,Shrug,victory,$others" >/dev/null
shift
for flag in "$@"; do
  case $flag in
    tail) python3 -I bind_tail_to_hips_gltf.py "$T/d.glb" "$T/e.glb" && mv "$T/e.glb" "$T/d.glb" ;;
    strays) python3 -I drop_stray_pieces_gltf.py "$T/d.glb" "$T/e.glb" && mv "$T/e.glb" "$T/d.glb" ;;
    *) echo "unknown flag $flag" >&2; exit 1 ;;
  esac
done
# Formal Bow holds the arms at a human's sides, which on these wide bodies is inside them: swing them out to rest on
# it. Its two lines are shown: they say what is left in body or head where a swing would not have paid.
python3 -I push_arms_out_of_body_gltf.py "$T/d.glb" "$T/e.glb" Formal_Bow
mv "$T/e.glb" "$T/d.glb"
cp "$T/d.glb" "$n/$n-master.glb"
python3 -I shrink_textures_gltf.py "$n/$n-master.glb" "$n/$n.glb" 2048
