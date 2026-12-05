"""Keep a figure on the floor through a clip: nothing sinks into it.

Meshy's preset clips are made for human proportions. On a figure two heads tall with short legs,
a clip that lies down puts the round body 10-30 cm into the floor, and one that bends down to it
pushes the hand as far through. Key by key, this lifts the hips by as much as the body
(everything but forearms, hands and feet) is under the floor, then bends each arm by two-bone IK
until forearm and hand rest on it; the hand keeps its world orientation. Keys with nothing under
the floor stay as they were. The floor is the bottom of the rest pose, where the game stands the
figure (ceremony-avatar.ts); a clip's own first key can stand 5 cm above that.

Feet stay as the clip has them. A shoe tip that dips 5 cm for a moment would jerk the whole
figure up by 5 cm within one key, which shows far more than the shoe tip does.

Run it once per clip: a hand it has put on the floor is within the last centimetres again, so a
second run eases it 1.5 cm higher.

Three things keep the bent arm from snapping between keys. A hand reaching down comes back along
the arm's own line (straight up would carry it past the shoulder). The elbow bends about the
hinge it uses in the rest of the clip, carried by the upper arm: an arm reaching for the floor is
almost straight, so its own bend at that key says nothing about which way the elbow goes. And the
hand slows down over the last centimetres instead of stopping dead: a straight arm has to bend a
lot to get a little shorter, so a dead stop buckles the elbow by 50 degrees within one key.

"tail" is for a figure with one. A tail has no bone of its own and cannot bend out of the way, so
lifting the body until the tail clears the floor makes the figure hop onto its tail tip in the
middle of a fall (24 cm on the fox). With "tail", the tail may pass through the floor and only
the rest of the figure is kept on it.
Usage: python3 -I keep_clip_on_floor_gltf.py <in.glb> <out.glb> [tail] <clip> [clip ...]
"""
import json, os, struct, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
from widen_raised_arms_gltf import axis_angle
from push_paws_out_of_head_gltf import Rig, rot_only, turn_arm_key


SOFT = 0.06  # metres above the floor from where a hand slows down; it rests on the floor once it would be this deep


def triangles(rig):
    """Vertex numbers of the mesh's triangles, one row each."""
    a = rig.j["accessors"][rig.j["meshes"][0]["primitives"][0]["indices"]]
    bv = rig.j["bufferViews"][a["bufferView"]]
    dt = {5123: np.uint16, 5125: np.uint32}[a["componentType"]]
    return np.frombuffer(rig.raw, dt, a["count"], rig.bin0 + bv.get("byteOffset", 0) + a.get("byteOffset", 0)).reshape(-1, 3)


def drawn(rig):
    """Vertices a triangle uses; removing stray pieces can leave others behind, and those must not count."""
    return np.unique(triangles(rig))


def weight_of(rig, joints):
    ks = [k for k, n in enumerate(rig.jnts) if rig.nodes[n]["name"] in joints]
    return (np.isin(rig.J, ks) * rig.Wt).sum(1)


def tail_of(rig, used):
    """Vertices of a tail: the part of the lower body that, seen from above in the rest pose (facing +z),
    lies further from the hips than the belly reaches forward. A tail may curl round to the side."""
    # shortcut: hips wider than the belly is deep lose their outer edge too (a few hundred thigh vertices on the
    # cat, which then lie up to 3 cm in the floor); a tail bone or a painted tail mask would be exact
    k = [rig.nodes[n]["name"] for n in rig.jnts].index("Hips")
    x, z = (rig.P[used][:, [0, 2]] - np.linalg.inv(rig.ibm[k])[[0, 2], 3]).T
    lower = weight_of(rig, ("Hips", "Spine02", "Spine01", "Spine", "LeftUpLeg", "RightUpLeg", "LeftLeg", "RightLeg"))[used] >= 0.5
    return used[lower & (np.hypot(x, z) > z[lower].max() + 0.02)]


def turns(keys):
    """Rotation from each key to the next, degrees."""
    return np.degrees(2 * np.arccos(np.abs((keys[1:] * keys[:-1]).sum(1)).clip(0, 1)))


def lowest(rig, used, floor):
    """Deepest point under the floor over the clip's hips keys, metres (<= 0)."""
    return min(0.0, min(rig.skinned(rig.world(t), used)[:, 1].min() - floor for t in rig.chans[(rig.name["Hips"], "translation")][0]))


def arc(p, q):
    """The shortest rotation that turns direction `p` into `q`."""
    p, q = p / np.linalg.norm(p), q / np.linalg.norm(q)
    ax = np.cross(p, q)
    s = np.linalg.norm(ax)
    return axis_angle(ax / s, np.arctan2(s, p @ q)) if s > 1e-12 else np.eye(3)


def bend_arm(a, b, c, target, hinge):
    """Two-bone IK putting the wrist at `target` with the elbow bending about `hinge`. Returns the elbow,
    the reached wrist and the world turns of upper arm and forearm (the forearm's on top of the upper arm's)."""
    l1, l2 = np.linalg.norm(b - a), np.linalg.norm(c - b)
    d = target - a
    dist = np.clip(np.linalg.norm(d), 1.001 * abs(l1 - l2), 0.999 * (l1 + l2))
    u = d / np.linalg.norm(d)
    v = np.cross(u, hinge)
    v /= np.linalg.norm(v)
    ca = (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)
    b2, c2 = a + l1 * (ca * u + np.sqrt(1 - ca * ca) * v), a + u * dist
    r1 = arc(b - a, b2 - a)
    return b2, c2, r1, arc(r1 @ (c - b), c2 - b2)


def write_keys(raw, rig, clip, changed):
    """The file `raw` with the `changed` tracks of `clip`, each a (node, path), as `rig.chans` now has them."""
    others = {sm["output"] for an in rig.j["animations"] if an["name"] != clip for sm in an["samplers"]}
    for key in changed:
        a = rig.j["accessors"][rig.out[key]]
        assert rig.out[key] not in others, "another clip shares these keys"
        data = rig.chans[key][1].astype(np.float32)
        start = rig.bin0 + rig.j["bufferViews"][a["bufferView"]].get("byteOffset", 0) + a.get("byteOffset", 0)
        raw[start:start + data.nbytes] = data.tobytes()
        if "min" in a:  # keep the accessor bounds true to the data
            a["min"], a["max"] = data.min(0).tolist(), data.max(0).tolist()
    # the bounds may have changed, so the JSON chunk is written again
    js = json.dumps(rig.j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + bytes(raw[rig.bin0 - 8:])
    return bytearray(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)


def keep_on_floor(raw, clip, tail):
    rig = Rig(bytes(raw), clip)
    used = drawn(rig)
    floor = rig.P[used][:, 1].min()
    used = used[weight_of(rig, ("LeftFoot", "LeftToeBase", "RightFoot", "RightToeBase"))[used] < 0.5]
    if tail:
        used = np.setdiff1d(used, tail_of(rig, used))
    lower_arm = {s: weight_of(rig, (f"{s}ForeArm", f"{s}Hand")) for s in ("Left", "Right")}
    body = used[(lower_arm["Left"] + lower_arm["Right"])[used] < 0.5]
    hips = rig.name["Hips"]
    times, keys, _ = rig.chans[(hips, "translation")]
    before = lowest(rig, used, floor)

    lift = np.array([max(0.0, floor - rig.skinned(rig.world(t), body)[:, 1].min()) for t in times])
    for k, t in enumerate(times):  # world metres into the hips' own units (the armature is scaled)
        keys[k] += np.linalg.inv(rig.world(t)(rig.parent[hips])[:3, :3]) @ [0, lift[k], 0]

    rise_max, changed = 0.0, {(hips, "translation")}
    for s in ("Left", "Right"):
        arm, fore, hand = (rig.name[f"{s}{n}"] for n in ("Arm", "ForeArm", "Hand"))
        ta = rig.chans[(arm, "rotation")][0]
        assert all(np.array_equal(ta, rig.chans[(n, "rotation")][0]) for n in (fore, hand)), "arm keys differ"
        part = used[lower_arm[s][used] >= 0.5]
        on_hand = weight_of(rig, (f"{s}Hand",))[part] > weight_of(rig, (f"{s}ForeArm",))[part]
        was = {n: turns(rig.chans[(n, "rotation")][1]) for n in (arm, fore, hand)}
        poses = [(w, *(w(n)[:3, 3] for n in (arm, fore, hand))) for w in map(rig.world, ta)]
        # the elbow's hinge in the upper arm's own frame, from the keys where the arm is clearly bent
        hinge = sum(rot_only(w(arm)).T @ np.cross(b - a, c - b) for w, a, b, c in poses)
        assert np.linalg.norm(hinge) > 1e-6, f"{clip} {s} arm never bends"
        for k, (w, a, b, c) in enumerate(poses):
            pf, ph = rig.skinned(w, part[~on_hand]), rig.skinned(w, part[on_hand])
            low = min(pf[:, 1].min(), ph[:, 1].min())
            under = floor - low
            if under <= -SOFT:
                continue
            # where the lowest point should end up: on the floor, or eased in above it while still shallow
            want = floor + ((under + SOFT) ** 2 / (4 * SOFT) - under if under < SOFT else 0.0)
            reach, rise = c - a, 0.0
            # the way the wrist goes to gain height: straight up for an arm lying flat, back along its own
            # line for one pointing down, blended in between
            blend = float(np.clip(((a[1] - c[1]) / np.linalg.norm(reach) - 0.3) / 0.4, 0, 1))
            way = np.array([0.0, 1.0, 0.0])
            if blend > 0:
                way[[0, 2]] = -reach[[0, 2]] / (a[1] - c[1]) * blend * blend * (3 - 2 * blend)
            for _ in range(8):  # the hand follows the wrist exactly; the forearm only in part, so repeat
                rise += want - low
                to = c + way * rise - a
                # never folded tighter than 0.3 of its reach, even if that leaves it in the floor; asking for more
                # would walk the wrist past the shoulder and turn the arm over
                past = to @ reach <= 0
                tight = past or np.linalg.norm(to) < 0.3 * np.linalg.norm(reach)
                goal = a + (0.3 * reach if past else to * max(1.0, 0.3 * np.linalg.norm(reach) / np.linalg.norm(to)))
                b2, c2, r1, r2 = bend_arm(a, b, c, goal, rot_only(w(arm)) @ hinge)
                low = min(((pf - b) @ (r2 @ r1).T + b2)[:, 1].min(), (ph - c + c2)[:, 1].min())
                if low >= want - 1e-4 or tight:
                    break
            turn_arm_key(rig, w, k, arm, fore, hand, r1, r2)
            rise_max = max(rise_max, rise)
        worse = max((turns(rig.chans[(n, "rotation")][1]) - was[n]).max() for n in (arm, fore, hand))
        # 30: the yeti's long arm whips down to the floor at the end of its throw and is bent 26 degrees within a key
        assert worse <= 30, f"{clip} {s} arm snaps: it turns {worse:.0f} degrees more between two keys than before"
        changed |= {(n, "rotation") for n in (arm, fore, hand)}

    after = lowest(rig, used, floor)
    print(f"{clip}: deepest point {-before * 100:.1f} cm under the floor before, {-after * 100:.1f} cm after; "
          f"hips lifted up to {lift.max() * 100:.1f} cm in {(lift > 0.001).sum()} of {len(lift)} keys "
          f"(at most {np.abs(np.diff(lift)).max() * 100:.1f} cm from one key to the next), "
          f"a hand raised up to {rise_max * 100:.1f} cm")
    return write_keys(raw, rig, clip, changed), after


def main():
    src, dst, *clips = sys.argv[1:]
    tail = clips[0] == "tail"
    raw = bytearray(open(src, "rb").read())
    for clip in clips[tail:]:
        raw, after = keep_on_floor(raw, clip, tail)
        # 2.5 cm: an arm is never folded tighter than 0.3 of its reach, which leaves the yeti's fingers 2.1 cm deep
        assert after > -0.025, f"{clip}: still {-after * 100:.1f} cm under the floor"
    open(dst, "wb").write(raw)


if __name__ == "__main__":
    main()
