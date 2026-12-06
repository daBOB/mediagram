"""Swing arms that a clip puts inside the body or the head back out, to rest against it.

Meshy's preset clips assume a human torso and head. An arm that hangs at a human's side is, on a
body as wide as these, inside it: in Formal Bow only the paw tips show. A hand a dancer swings
beside the head is, on a head this big, inside it. Key by key, this swings the whole arm about
the shoulder, out of the figure. Forearm and hand keep their own rotations, so the arm swings as
one piece, and a key whose arm is clear stays as it was.

How far it swings is a trade of degrees against what they get out of the figure. A centimetre
that the arm's centre line (mid-forearm to fingertips) is short of GAP outside the body's
surface, where Idle has it, is worth BODY_WORTH degrees; a hundredth of the arm's surface in the
head is worth HEAD_WORTH, and a head with none of it in HEAD_CLEAR on top. An arm buried in the
belly or a paw in the skull pays for a wide swing.
A skirt the arm lies along, hair, a hat brim or a hanging ear (all part of body or head) cannot
be got clear of and pay for none. An angle is judged by the worst of itself and the 12 degrees
beyond it, because neighbouring keys may add to its swing. No swing is wider than LIMIT; beyond
it the move is no longer the clip's.

The swing is held for SPREAD either side of a key and fades over as long again, never less than
the key itself needs, so an arm the clip drops into the body within two keys swings out over a
third of a second. In a clip that ends as it starts, the swing does too. If the swing a key gets
from its neighbours puts its arm into body or head, the clip is refused rather than made worse.

Run it once per clip: what a swing could not get out of the head still counts on a second run,
which would swing on from there and past LIMIT.

The body is the torso, shoulders and legs with whatever is bound to them (a tail, a skirt).
Inside or outside comes from the winding number of that surface, which the openings at head and
arms do not upset; the distance is to its nearest vertex, up to a centimetre more than to the
surface itself where the mesh is coarse. The head is the one check_arm_clearance.py tests against.
Usage: python3 -I push_arms_out_of_body_gltf.py <in.glb> <out.glb> <clip> [clip ...]
       python3 -I push_arms_out_of_body_gltf.py --check <in.glb> [clip ...]   measures only, every third key
"""
import json, os, struct, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
from widen_raised_arms_gltf import q2m, m2q, axis_angle
from push_paws_out_of_head_gltf import Rig, rot_only, head_frame
from head_field import HeadField
from keep_clip_on_floor_gltf import triangles, turns, weight_of, write_keys

GAP = 0.01  # metres between the arm's centre line and the body's surface; Idle keeps 1 to 5 cm
HEAD_GAP = 0.005  # metres from the head within which a point of the arm's surface counts as in it
BODY_WORTH = 10  # degrees of swing that a centimetre less of the centre line short of GAP is worth
HEAD_WORTH = 6  # degrees of swing that a hundredth less of the arm's surface in the head is worth
HEAD_CLEAR = 10  # degrees more that the last of it out of the head is worth: a fingertip left in a cheek shows
LIMIT = 60  # degrees; a wider swing no longer reads as the clip's move
ANGLES = np.radians(np.arange(0, LIMIT + 1, 6))
SPREAD = 0.2  # seconds a key's swing is held either side of it; it fades over as long again
# what counts as worse than before at a key: half a centimetre deeper in the body, a twentieth more of the arm in
# the head. Less than that, for the few keys a neighbour's swing passes over, does not show.
WORSE = np.array([0.5, 5])
BODY = ("Hips", "Spine02", "Spine01", "Spine", "neck", "LeftShoulder", "RightShoulder",
        "LeftUpLeg", "RightUpLeg", "LeftLeg", "RightLeg")


def unit(v):
    return v / (np.linalg.norm(v) + 1e-12)


def winding(tri, pts):
    """How often the triangles `tri` (T, 3, 3) wrap round each point: about 1 inside, 0 outside."""
    out = np.empty(len(pts))
    tri, pts = tri.astype(np.float32), pts.astype(np.float32)  # half the memory to move, and 1e-4 of a turn is plenty
    for i in range(0, len(pts), 16):
        d = tri[None] - pts[i:i + 16, None, None, :]
        n = np.linalg.norm(d, axis=3)
        a, b, c = d[:, :, 0], d[:, :, 1], d[:, :, 2]
        solid = np.arctan2(np.einsum("qtj,qtj->qt", a, np.cross(b, c)),
                           n.prod(2) + (a * b).sum(2) * n[:, :, 2] + (a * c).sum(2) * n[:, :, 1] + (b * c).sum(2) * n[:, :, 0])
        out[i:i + 16] = solid.sum(1) / (2 * np.pi)
    return out


class Body:
    """The body's surface: the triangles whose corners all follow torso, shoulders and legs."""
    def __init__(self, rig):
        tris = triangles(rig)
        tris = tris[(weight_of(rig, BODY) >= 0.5)[tris].all(1)]
        self.idx = np.unique(tris)
        self.tris = np.searchsorted(self.idx, tris)

    def distance(self, v, pts):
        """Metres from each point to the surface whose vertices are at `v`; negative inside."""
        d = np.linalg.norm(pts[:, None] - v[None], axis=2).min(1)
        return np.where(winding(v[self.tris], pts) > 0.5, -d, d)


class Arm:
    """One arm's joints, the points along its centre line and the surface that has to stay out of the head."""
    def __init__(self, rig, s):
        self.arm, self.fore, self.hand = (rig.name[f"{s}{n}"] for n in ("Arm", "ForeArm", "Hand"))
        # measured in the bind pose, not at the clip's first key: this tool moves that key, and a second look at
        # the clip has to see the same arm
        to_joint = lambda node: rig.ibm[rig.jnts.index(node)]
        at = lambda node: np.linalg.inv(to_joint(node))[:3, 3]
        v = rig.P[rig.bound_to(f"{s}Hand", 0.5)]
        far = np.linalg.norm(v - at(self.hand), axis=1)
        marks = np.array([v.mean(0), v[far >= np.quantile(far, 0.9)].mean(0)])
        self.marks = np.c_[marks, [1, 1]] @ to_joint(self.hand).T  # palm and fingertips in the hand's own frame
        upper = rig.bound_to(f"{s}Arm", 0.5)  # its top 7 cm sit under every figure's head and stay out of the head test
        upper = upper[np.linalg.norm(rig.P[upper] - at(self.arm), axis=1) > 0.07]
        self.skin = np.concatenate([upper, rig.bound_to(f"{s}ForeArm", 0.5), rig.bound_to(f"{s}Hand", 0.5)])

    def line(self, w):
        """The shoulder, then mid-forearm, wrist, palm and fingertips, in pose `w`."""
        a, b, c = (w(n)[:3, 3] for n in (self.arm, self.fore, self.hand))
        return a, np.array([(b + c) / 2, c, *(self.marks @ w(self.hand).T)[:, :3]])


def swing_axis(rig, w, a, wrist):
    """The axis through the shoulder `a` about which a turn takes the arm out of the figure: a low arm straight
    away from the body's axis, a raised one to its shoulder's own side. No axis (no swing) for an arm that
    already points straight that way."""
    h = w(rig.name["Hips"])[:3, 3]
    up = unit(w(rig.name["neck"])[:3, 3] - h)
    away = lambda p: (p - h) - up * ((p - h) @ up)
    d = unit(wrist - a)
    # a hand circling beside or over the head changes its direction from the axis by 20 degrees a key, and a wide
    # swing that followed it would whip the arm round; so the higher the arm, the more its shoulder's side decides
    # (as in widen_raised_arms_gltf.py), and it also decides for a low wrist within a few centimetres of the axis
    raised = np.clip(d @ up + 0.2, 0, 1)
    axis = np.cross(d, (1 - raised) * away(wrist) + (0.05 + 0.5 * raised) * unit(away(a)))
    return axis / np.linalg.norm(axis) if np.linalg.norm(axis) > 1e-6 else np.zeros(3)


def spread(need, n, loop):
    """`need` per key, held for `n` keys either side and faded over `n` more; nowhere less than `need`.
    In a `loop` the last key is the first again and the swing runs round through it."""
    if loop:
        need = np.r_[max(need[0], need[-1]), need[1:-1]]
    pad = lambda x, r: np.pad(x, r, mode="wrap" if loop else "edge")
    top = np.max([pad(need, n)[i:i + len(need)] for i in range(2 * n + 1)], 0)
    for r in (n // 2, n - n // 2):  # two blurs whose reaches add up to the running maximum's: smooth, still enough
        top = np.mean([pad(top, r)[i:i + len(need)] for i in range(2 * r + 1)], 0)
    return np.r_[top, top[0]] if loop else top


def trouble_of(rig, body, head, arm, w, v):
    """One arm in pose `w`, the body's vertices at `v`: its swing axis, and a function that gives, for each of
    some swing angles, (centimetres its centre line is short of GAP outside the body, hundredths of its
    surface in the head)."""
    a, pts = arm.line(w)
    skin = rig.skinned(w, arm.skin)
    o, r = head_frame(w, rig)
    u = swing_axis(rig, w, a, pts[1])

    def trouble(angles):
        turn = [axis_angle(u, ang).T for ang in angles]
        line = np.array([a + (pts - a) @ t for t in turn]).reshape(-1, 3)
        short = np.maximum(0, GAP - body.distance(v, line).reshape(len(angles), -1).min(1))
        share = [(head.values((a + (skin - a) @ t - o) @ r) < HEAD_GAP).sum() / len(skin) for t in turn]
        return np.c_[short, share] * 100
    return u, trouble


def best_swing(trouble):
    """The swing that costs least: its degrees plus what the trouble it leaves is worth. Each angle is charged
    the worst trouble of itself and the next two (12 degrees more): its neighbours' keys may add that much, and a
    gap 8 degrees wide between a belly and a cape is no place to stop."""
    left = trouble(ANGLES)
    left = np.max([np.r_[left[i:], np.repeat(left[-1:], i, 0)] for i in range(3)], 0)
    return ANGLES[np.argmin(np.degrees(ANGLES) + left @ [BODY_WORTH, HEAD_WORTH] + HEAD_CLEAR * (left[:, 1] > 0))]


def told(trouble):
    """One arm's trouble over a clip's keys, in words."""
    short, share = trouble.T
    return (f"centre line in the body in {(short > GAP * 100).sum():3d} of {len(short)} keys (up to {max(0, short.max() - GAP * 100):4.1f} cm deep), "
            f"surface in the head in {(share > 0).sum():3d} (up to {share.max():3.0f}% of it)")


def push_out(raw, clip, check):
    rig = Rig(bytes(raw), clip)
    body, head = Body(rig), HeadField(rig)
    arms = {s: Arm(rig, s) for s in ("Left", "Right")}
    times = rig.chans[(arms["Left"].arm, "rotation")][0]
    assert np.array_equal(times, rig.chans[(arms["Right"].arm, "rotation")][0]), "arm keys differ"
    if check:
        times = times[::3]

    def poses():
        """Per key: the pose, and each arm's swing axis and trouble function."""
        for t in times:
            w = rig.world(t)
            v = rig.skinned(w, body.idx)
            yield w, [trouble_of(rig, body, head, arm, w, v) for arm in arms.values()]

    before, need, turn = [], [], []
    for w, per_arm in poses():
        before.append([trouble(ANGLES[:1])[0] for _, trouble in per_arm])
        turn.append([(u, rot_only(w(rig.parent[arm.arm]))) for (u, _), arm in zip(per_arm, arms.values())])
        need.append([best_swing(trouble) if now.any() and not check else 0.0
                     for (_, trouble), now in zip(per_arm, before[-1])])
    before, need = np.array(before), np.array(need)
    if check:
        for i, s in enumerate(arms):
            print(f"{clip:<28}{s:<6}{told(before[:, i])}")
        return raw
    n = max(1, round(SPREAD / np.median(np.diff(times))))
    swung = []
    for i, arm in enumerate(arms.values()):
        keys = rig.chans[(arm.arm, "rotation")][1]
        was = turns(keys)
        # a loop: ends within 5 degrees. Gangnam Groove's are 1.4 apart, and a player that repeats the clip shows
        # any more than the clip's own as a jump
        swung.append(spread(need[:, i], n, turns(keys[[0, -1]])[0] < 5))
        for k in np.nonzero(swung[i] > 0)[0]:
            u, pa = turn[k][i]
            q = m2q(pa.T @ axis_angle(u, swung[i][k]) @ pa @ q2m(keys[k]))
            keys[k] = q if q @ keys[k] >= 0 else -q
        worse = (turns(keys) - was).max()
        assert worse <= 20, f"{clip}: the arm turns {worse:.0f} degrees more between two keys than before"
    after = np.array([[trouble(ANGLES[:1])[0] for _, trouble in per_arm] for _, per_arm in poses()])
    for i, s in enumerate(arms):
        print(f"{clip} {s:<5} arm swung out up to {np.degrees(swung[i].max()):2.0f} degrees. Before: {told(before[:, i])}. After: {told(after[:, i])}")
        more = after[:, i] - before[:, i]
        worse = np.nonzero((more > WORSE).any(1))[0]
        assert not len(worse), (f"{clip}: the swing its neighbours need puts the {s} arm further into body or head at "
                                f"{len(worse)} keys, from {times[worse[0]]:.2f} s: up to {more[:, 0].max():.1f} cm deeper "
                                f"in the body, {more[:, 1].max():.0f} hundredths more of it in the head")
    return write_keys(raw, rig, clip, {(arm.arm, "rotation") for arm in arms.values()})


def main():
    check = sys.argv[1] == "--check"
    src, *rest = sys.argv[1 + check:]
    raw = bytearray(open(src, "rb").read())
    if check:
        jl = struct.unpack("<I", raw[12:16])[0]
        rest = [None] + (rest or [a["name"] for a in json.loads(raw[20:20 + jl])["animations"]])
    assert len(rest) > 1, __doc__
    for clip in rest[1:]:
        raw = push_out(raw, clip, check)
    if not check:
        open(rest[0], "wb").write(raw)


if __name__ == "__main__":
    main()
