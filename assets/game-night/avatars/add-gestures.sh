#!/usr/bin/env bash
# Add every clip of <name>/<name>-meshy-g*.glb (extra gesture sets from Meshy) to the avatar, then remake its game copy.
# Usage: add-gestures.sh <name>
#   in:  <name>/<name>-master.glb (from make-avatar.sh) and the gesture files
#   out: <name>/<name>-master.glb and <name>/<name>.glb, with the gestures appended
# Clip names are tidied the same way for every avatar: "falling_down" -> "Falling_Down", "_inplace" dropped.
# Gestures are added as Meshy made them (no arm tilt): the user judged these clips on their own.
# A clip from another rig of the figure is fitted to this one's skeleton first. Then three things are changed: Catching Breath stays on its spot, the clips that go down to the floor stay out of it,
# and the two clips the user sent back keep their arms out of the figure: Gangnam Groove's are swung out of head
# and body, Headache Relief's hands rest on the head instead of in it.
set -euo pipefail
cd "$(dirname "$0")"
n=$1
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
cp "$n/$n-master.glb" "$T/cur.glb"
added=""
have=$(python3 -I -c 'import json,struct,sys; r=open(sys.argv[1],"rb").read(); l=struct.unpack("<I",r[12:16])[0]; print(" ".join(a["name"] for a in json.loads(r[20:20+l])["animations"]))' "$T/cur.glb")
for donor in "$n"/"$n"-meshy-g*.glb; do
  clips=$(python3 -I -c 'import json,struct,sys; r=open(sys.argv[1],"rb").read(); l=struct.unpack("<I",r[12:16])[0]; print(" ".join(a["name"] for a in json.loads(r[20:20+l])["animations"]))' "$donor")
  for clip in $clips; do
    tidy=$(python3 -I -c 'import sys; print("_".join(w[:1].upper() + w[1:] for w in sys.argv[1].removesuffix("_inplace").split("_")))' "$clip")
    case " $have " in *" $tidy "*) echo "$n: $tidy already there, skipped"; continue ;; esac
    python3 -I swap_clip_gltf.py "$T/cur.glb" + "$donor" "$tidy" "$T/next.glb" "$clip" >/dev/null
    mv "$T/next.glb" "$T/cur.glb"
    # a donor rigged anew (the four Zündstoff clips, at 1.7 m) carries another skeleton's bones, which draw the
    # figure out to that size: fit the clip to this skeleton. A donor on the same skeleton is left as it is.
    python3 -I fit_clip_to_skeleton_gltf.py "$T/cur.glb" "$donor" "$T/next.glb" "$tidy=$clip"
    mv "$T/next.glb" "$T/cur.glb"
    have="$have $tidy"
    added="$added $tidy"
  done
done
# Each fix below is two commands, not "fix && mv": a failed left side of && does not stop a script under set -e,
# and the master would be written without the fix.
# Catching Breath walks the character 1.4 m off its spot; keep it in place
case " $have " in *" Catching_Breath "*)
  python3 -I pin_clip_in_place_gltf.py "$T/cur.glb" "$T/next.glb" Catching_Breath >/dev/null
  mv "$T/next.glb" "$T/cur.glb" ;;
esac
# Run 3 runs forward through the room; the minigame moves the figure itself, so the run stays on its spot too
case " $have " in *" Run_03 "*)
  python3 -I pin_clip_in_place_gltf.py "$T/cur.glb" "$T/next.glb" Run_03 >/dev/null
  mv "$T/next.glb" "$T/cur.glb" ;;
esac
# The throw's bow, the missed catch, the fall and the pick-up are human moves: on these short-legged bodies they sink
# up to 30 cm into the floor. A tail cannot bend out of the way, so the three that have one let it pass through.
# Only clips added in this run: on a clip it has already fixed, the floor fix eases a resting hand 1.5 cm higher.
floor=""
for clip in Male_Bend_Over_Pick_Up Falling_Down Jump_To_Catch_And_Fall Over_Shoulder_Throw; do
  case " $added " in *" $clip "*) floor="$floor $clip" ;; esac
done
case $n in fox | raccoon | cat) tail=tail ;; *) tail="" ;; esac
if [ -n "$floor" ]; then
  python3 -I keep_clip_on_floor_gltf.py "$T/cur.glb" "$T/next.glb" $tail $floor >/dev/null
  mv "$T/next.glb" "$T/cur.glb"
fi
# Gangnam Groove swings one hand beside the head and holds the other at the belly; on these figures both are inside.
# Only clips added in this run, like the floor fix. The tool's lines are shown: they say what a swing left behind.
arms=""
for clip in Gangnam_Groove; do
  case " $added " in *" $clip "*) arms="$arms $clip" ;; esac
done
if [ -n "$arms" ]; then
  python3 -I push_arms_out_of_body_gltf.py "$T/cur.glb" "$T/next.glb" $arms
  mv "$T/next.glb" "$T/cur.glb"
fi
# Headache Relief holds the head with both hands, where a human's head would be: inside these. A swing would turn
# that into raised hands, so the hands are moved out to the head's sides instead. Only when added in this run.
case " $added " in *" Headache_Relief "*)
  python3 -I push_paws_out_of_head_gltf.py "$T/cur.glb" "$T/next.glb" Headache_Relief
  mv "$T/next.glb" "$T/cur.glb" ;;
esac
cp "$T/cur.glb" "$n/$n-master.glb"
python3 -I shrink_textures_gltf.py "$n/$n-master.glb" "$n/$n.glb" 2048
echo "$n: clips now: $have"
