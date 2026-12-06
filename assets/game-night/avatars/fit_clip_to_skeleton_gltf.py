"""Fit a clip made on another rig of the same figure to this file's skeleton.

Meshy rigs a figure anew for each account, at its own size and with the joints placed and turned
a little differently. A clip from such a rig, moved here by swap_clip_gltf.py, still holds that
rig's bone offsets and rotations: played on this skeleton the figure is drawn out (1.7 times, for
a rig made at 1.7 m) and its limbs sit askew. Both rigs deform the same mesh, so what has to stay
is how the mesh turns round each joint. Key by key, this gives every joint the rotation that turns
the mesh as the other rig did, puts the hips where that rig had them, at this figure's size, and
gives every other bone its own length back. Limbs then end as far from where the other rig had
them as the two rigs' joints are apart, which the tool prints: under 3 cm on most figures, 19 cm
at one foot of the android, whose own rig has that joint at the ball of the foot.
A clip from the same skeleton is left as it is.
Usage: python3 -I fit_clip_to_skeleton_gltf.py <in.glb> <donor.glb> <out.glb> <clip>[=<its name in the donor>] ...
"""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
from widen_raised_arms_gltf import m2q
from push_paws_out_of_head_gltf import Rig, rot_only
from keep_clip_on_floor_gltf import write_keys


def fit(raw, donor, clip, theirs):
    rig, src = Rig(bytes(raw), clip), Rig(donor, theirs)
    twin = {n: src.name[rig.nodes[n]["name"]] for n in rig.jnts}  # this file's joint -> the donor's
    bound = {n: np.linalg.inv(m) for n, m in zip(rig.jnts, rig.ibm)}  # where the mesh was bound to each joint here
    unbind = {n: src.ibm[src.jnts.index(twin[n])] for n in rig.jnts}
    # asked before the meshes are compared: the fashion doll lost a third of its vertices (stray cards) after rigging
    if all(np.allclose(bound[n], np.linalg.inv(unbind[n]), atol=1e-4) for n in rig.jnts):
        return raw
    # the same mesh at another size, about the same origin; a few stray vertices dropped from one do not move a median
    k = np.median(np.abs(rig.P)) / np.median(np.abs(src.P))
    assert np.abs(rig.P.mean(0) - k * src.P.mean(0)).max() < 0.01, "the donor's mesh is not this one at another size"
    hips = rig.name["Hips"]
    assert all((n, "rotation") in rig.chans for n in rig.jnts) and (hips, "translation") in rig.chans, "a joint has no track"
    whole, theirs_at = rig.chans[(hips, "rotation")][0], src.chans[(twin[hips], "rotation")][0]  # every key's time
    assert len(whole) == len(theirs_at) and np.allclose(whole, theirs_at), f"{clip} and the donor's {theirs} have other key times"
    base = rig.world(0.0)(rig.parent[hips])  # the armature, which no clip moves
    seen = {}

    def pose(t):
        """At time `t`: where the donor's rig takes the mesh round each joint (at this figure's size), and each
        joint's world rotation here that does the same."""
        if t not in seen:
            w = src.world(t)
            skin = {n: w(twin[n]) @ unbind[n] for n in rig.jnts}
            for m in skin.values():
                m[:3, :3], m[:3, 3] = rot_only(m), k * m[:3, 3]
            seen[t] = skin, {n: skin[n][:3, :3] @ rot_only(bound[n]) for n in rig.jnts}
        return seen[t]

    for (n, path), (times, vals, _) in rig.chans.items():
        if n not in bound:
            continue
        if path == "translation" and n != hips:
            vals[:] = rig.nodes[n].get("translation", [0, 0, 0])
        elif path == "translation":
            vals[:] = [(np.linalg.inv(base) @ pose(t)[0][n] @ bound[n])[:3, 3] for t in times]
        elif path == "rotation":
            up = rig.parent[n]
            for i, t in enumerate(times):
                turn = pose(t)[1]
                q = m2q((turn[up] if up in turn else rot_only(base)).T @ turn[n])
                vals[i] = q if q @ vals[max(i - 1, 0)] >= 0 else -q
    # the proof: the written keys turn the mesh as the donor did, and how far its joints now are from the donor's
    off, far = 0.0, 0.0
    for t in whole:
        w, (skin, turn) = rig.world(t), pose(t)
        for n in rig.jnts:
            off = max(off, np.degrees(np.arccos(np.clip((np.trace(rot_only(w(n)).T @ turn[n]) - 1) / 2, -1, 1))))
            far = max(far, np.linalg.norm(w(n)[:3, 3] - (skin[n] @ bound[n])[:3, 3]))
    assert off < 0.1, f"{clip}: a joint is {off:.2f} degrees off the donor's turn"
    print(f"{clip}: fitted to this skeleton, the donor's being {1 / k:.2f} times its size; "
          f"joints end up within {far * 100:.1f} cm of where the donor had the mesh")
    return write_keys(raw, rig, clip, {key for key in rig.chans if key[0] in bound and key[1] != "scale"})


def main():
    assert len(sys.argv) > 4, __doc__
    raw, donor = bytearray(open(sys.argv[1], "rb").read()), open(sys.argv[2], "rb").read()
    for clip in sys.argv[4:]:
        raw = fit(raw, donor, *clip.split("=") * (1 if "=" in clip else 2))
    open(sys.argv[3], "wb").write(raw)


if __name__ == "__main__":
    main()
