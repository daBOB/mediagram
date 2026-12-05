"""Usage: python3 -I check_arm_clearance.py <file.glb> [clip...]
Per clip: deepest point of each arm inside the head (cm), lower cheeks included, top 7 cm of the upper arm left out."""
import json, os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
import numpy as np
from push_paws_out_of_head_gltf import Rig, head_frame
from head_field import HeadField
f = sys.argv[1]; raw = open(f, "rb").read()
jl = struct.unpack("<I", raw[12:16])[0]; clips = sys.argv[2:] or [a["name"] for a in json.loads(raw[20:20 + jl])["animations"]]
for clip in clips:
    rig = Rig(raw, clip); hf = HeadField(rig); w0 = rig.world(0.0)
    row, worst = [], -9
    for s in ("Left", "Right"):
        times = rig.chans[(rig.name[f"{s}Arm"], "rotation")][0]
        sh = w0(rig.name[f"{s}Arm"])[:3, 3]
        a = rig.bound_to(f"{s}Arm", 0.5); a = a[np.linalg.norm(rig.skinned(w0, a) - sh, axis=1) > 0.07]
        idx = np.concatenate([a, rig.bound_to(f"{s}ForeArm", 0.5), rig.bound_to(f"{s}Hand", 0.5)])
        d = []
        for t in times:
            w = rig.world(t); o, r = head_frame(w, rig); d.append(hf.depth((rig.skinned(w, idx) - o) @ r))
        d = np.array(d); worst = max(worst, d.max())
        row.append(f"{s}: deepest {d.max()*100:5.1f} cm, inside in {(d > 0).sum():3d}/{len(d)} frames")
    print(f"{'CLEAN ' if worst <= 0 else 'CLIPS '} {clip:<26}", " | ".join(row))
