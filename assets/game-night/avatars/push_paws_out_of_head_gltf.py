"""Rest hands that a clip puts inside the head on it instead, at its sides.

Meshy's preset clips assume a human head. In a clip where the hands hold the head, the
paws, forearms and even upper arms of a big cartoon head end up inside it. This moves each
hand sideways (in the head's own frame) and swings the elbow outward, by two-bone IK on the
upper arm and forearm. Each arm gets one such move for the clip: the one that costs least,
its size plus what the arm it leaves in the head is worth, so an ear or a hat brim that no
move clears stays touched. A key gets as much of that move as it needs, held SPREAD seconds
either side and faded over as long again, and keys with the arm down keep it where it was.
The hand keeps its orientation in the world, so a palm that faced the head still does; on
some figures it is then the forearm that rests on the head, the hand a few centimetres off.
An arm too short to reach round a head wider than itself ends straight, pointing at the
spot it was sent to.
The head and paw shapes come from the skinned mesh itself, so the same call works for any
figure. For a hand that passes the head rather than holds it, push_arms_out_of_body_gltf.py
swings the whole arm out instead.
It refuses to write a clip in which an arm turns over 20 degrees more between two keys than
before, or ends up further in body or head at any key.
Run it once per clip: what a move leaves touching the head counts again on a second run,
which would move the hands further out.
Usage: python3 -I push_paws_out_of_head_gltf.py <in.glb> <out.glb> <clip> [clip ...]
"""
import json, os, struct, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
from widen_raised_arms_gltf import q2m, m2q, axis_angle, sample

W = {"SCALAR": 1, "VEC3": 3, "VEC4": 4, "MAT4": 16}
DT = {5126: np.float32, 5121: np.uint8, 5123: np.uint16}
PATHS = ["translation", "rotation", "scale"]
CELL = 0.01  # metres; the head's sideways extent is tabulated on this grid


class Rig:
    def __init__(self, raw, clip):
        jl = struct.unpack("<I", raw[12:16])[0]
        self.j = j = json.loads(raw[20:20 + jl])
        self.bin0, self.raw = 20 + jl + 8, raw
        self.nodes = j["nodes"]
        self.name = {n.get("name"): i for i, n in enumerate(self.nodes)}
        self.parent = {c: p for p, n in enumerate(self.nodes) for c in n.get("children", [])}
        skin = j["skins"][0]
        self.jnts = skin["joints"]
        self.ibm = self.acc(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
        at = j["meshes"][0]["primitives"][0]["attributes"]
        self.P, self.J, self.Wt = (self.acc(at[k]).astype(float) if k != "JOINTS_0" else self.acc(at[k])
                                   for k in ("POSITION", "JOINTS_0", "WEIGHTS_0"))
        anim = next(a for a in j["animations"] if a["name"] == clip)
        self.chans, self.out = {}, {}
        for ch in anim["channels"]:
            s = anim["samplers"][ch["sampler"]]
            assert s.get("interpolation", "LINEAR") in ("LINEAR", "STEP"), s
            key = (ch["target"]["node"], ch["target"]["path"])
            self.chans[key] = [self.acc(s["input"])[:, 0].astype(float), self.acc(s["output"]).astype(float),
                               s.get("interpolation") == "STEP"]
            self.out[key] = s["output"]

    def acc(self, i):
        a = self.j["accessors"][i]
        bv = self.j["bufferViews"][a["bufferView"]]
        w = W[a["type"]]
        assert bv.get("byteStride", 0) in (0, np.dtype(DT[a["componentType"]]).itemsize * w) and "sparse" not in a
        off = self.bin0 + bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(self.raw, DT[a["componentType"]], a["count"] * w, off).reshape(a["count"], w)

    def world(self, t):
        local = [[np.array(n.get(p, d), float) for p, d in zip(PATHS, ([0, 0, 0], [0, 0, 0, 1], [1, 1, 1]))]
                 for n in self.nodes]
        for (node, path), (times, vals, step) in self.chans.items():
            local[node][PATHS.index(path)] = sample(times, vals, t, path, step)
        cache = {}

        def w(i):
            if i not in cache:
                tr, r, sc = local[i]
                m = np.eye(4)
                m[:3, :3] = q2m(r) * sc
                m[:3, 3] = tr
                cache[i] = w(self.parent[i]) @ m if i in self.parent else m
            return cache[i]
        return w

    def skinned(self, w, idx):
        mats = np.array([w(n) for n in self.jnts]) @ self.ibm
        ph = np.c_[self.P[idx], np.ones(len(idx))]
        return sum(self.Wt[idx, k, None] * np.einsum("nij,nj->ni", mats[self.J[idx, k]], ph)[:, :3] for k in range(4))

    def bound_to(self, joint, thr):
        k = [self.nodes[n]["name"] for n in self.jnts].index(joint)
        return np.nonzero(((self.J == k) * self.Wt).sum(1) >= thr)[0]


def rot_only(m):
    r = m[:3, :3]
    return r / np.linalg.norm(r, axis=0)


def head_frame(w, rig):
    """Head position and an unscaled rotation: x sideways (towards the left arm), y up the head."""
    return w(rig.name["Head"])[:3, 3], rot_only(w(rig.name["Head"]))


def side_extent(pts, side):
    """Grid over (y, z) in the head frame -> how far the head reaches towards `side` there."""
    g = np.full((200, 200), -np.inf)
    iy, iz = (np.floor(pts[:, 1:] / CELL).astype(int) + 100).T
    np.maximum.at(g, (iy, iz), side * pts[:, 0])
    # a paw cell touches its neighbours, so take the widest of the 3x3 around it
    pad = np.pad(g, 1, constant_values=-np.inf)
    return np.max([pad[1 + dy:201 + dy, 1 + dz:201 + dz] for dy in (-1, 0, 1) for dz in (-1, 0, 1)], 0)


def ik(a, b, c, target, phi):
    """Two-bone IK putting the hand at `target`, the elbow's bend plane turned by `phi` about the
    shoulder-to-target line. Returns the elbow, the reached hand position and the world rotation
    deltas of upper arm and forearm."""
    l1, l2 = np.linalg.norm(b - a), np.linalg.norm(c - b)
    d = target - a
    dist = min(np.linalg.norm(d), 0.999 * (l1 + l2))
    u = d / np.linalg.norm(d)
    v = (b - a) - u * np.dot(b - a, u)
    v /= np.linalg.norm(v)
    v = np.cos(phi) * v + np.sin(phi) * np.cross(u, v)
    ca = np.clip((l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist), -1, 1)
    b2 = a + l1 * (ca * u + np.sqrt(1 - ca * ca) * v)
    unit = lambda x: x / np.linalg.norm(x)
    frame = lambda e, n: np.c_[e, n, np.cross(e, n)]
    r1 = frame((b2 - a) / l1, unit(np.cross(b2 - a, u))) @ frame((b - a) / l1, unit(np.cross(b - a, unit(c - a)))).T
    c1, t2 = r1 @ (c - b), a + u * dist - b2
    ax = np.cross(c1, t2)
    r2 = axis_angle(unit(ax), np.arctan2(np.linalg.norm(ax), np.dot(c1, t2))) if np.linalg.norm(ax) > 1e-12 else np.eye(3)
    return b2, a + u * dist, r1, r2


def turn_arm_key(rig, w, k, arm, fore, hand, r1, r2):
    """Key `k` of an arm's three joints after the world turns `r1` (upper arm) and `r2` (forearm) that
    `ik` returns, in the pose `w`. The hand keeps its world orientation."""
    pa, wa, wf, wh = (rot_only(w(n)) for n in (rig.parent[arm], arm, fore, hand))
    wa2 = r1 @ wa
    new = {arm: pa.T @ r1 @ pa @ q2m(rig.chans[(arm, "rotation")][1][k]),
           fore: wa2.T @ r2 @ wa2 @ q2m(rig.chans[(fore, "rotation")][1][k]),
           hand: (r2 @ r1 @ wf).T @ wh}
    for n, m in new.items():
        keys = rig.chans[(n, "rotation")][1]
        q = m2q(m)
        keys[k] = q if np.dot(q, keys[k]) >= 0 else -q


class Pose:
    """One key of one arm as the clip has it: joints, head frame, and where each joint puts each point of the
    arm's surface, so that a moved arm is skinned as the player will skin it."""
    def __init__(self, rig, arm, w):
        self.nodes = arm.arm, arm.fore, arm.hand
        self.a, self.b, self.c = (w(n)[:3, 3] for n in self.nodes)
        self.o, self.r = head_frame(w, rig)
        mats = np.array([w(n) for n in rig.jnts]) @ rig.ibm
        self.at = np.einsum("nkij,nj->nki", mats[rig.J[arm.skin]], np.c_[rig.P[arm.skin], np.ones(len(arm.skin))])[..., :3]
        self.wt = rig.Wt[arm.skin][..., None]
        self.by = np.array(rig.jnts)[rig.J[arm.skin]]

    def moved(self, delta, phi, side):
        """The arm's surface in the head frame after moving the hand `delta` m sideways and turning the elbow by
        `phi`, and the world turns of upper arm and forearm that do it."""
        b2, c2, r1, r2 = ik(self.a, self.b, self.c, self.c + self.r[:, 0] * side * delta, phi)
        new = (self.at - self.a) @ r1.T + self.a, (self.at - self.b) @ (r2 @ r1).T + b2, self.at - self.c + c2
        at = self.at
        for node, there in zip(self.nodes, new):
            at = np.where((self.by == node)[..., None], there, at)
        return ((self.wt * at).sum(1) - self.o) @ self.r, r1, r2


WORTH = 2  # centimetres of hand move that a hundredth less of the arm's surface in the head is worth
# each move is (hand sideways in m, elbow turn in degrees), cheapest first: 1 cm ~ 5 degrees
COST = lambda d, f: np.hypot(d / 0.01, f / 5)
MOVES = sorted(((d, f) for d in np.arange(0, 0.3001, 0.01) for f in range(-90, 91, 10)), key=lambda m: COST(*m))
PARTS = np.linspace(0, 1, 11)


def rest_on_head(raw, clip):
    # imported here, not at the top: these modules import this one
    from push_arms_out_of_body_gltf import Arm, Body, spread, trouble_of, told, ANGLES, HEAD_GAP, SPREAD, WORSE
    from head_field import HeadField
    from keep_clip_on_floor_gltf import turns, write_keys
    rig = Rig(bytes(raw), clip)
    body, head = Body(rig), HeadField(rig)
    arms = {s: Arm(rig, s) for s in ("Left", "Right")}
    times = rig.chans[(arms["Left"].arm, "rotation")][0]

    def trouble():
        """Per key and arm: (centimetres its centre line is in the body, hundredths of its surface in the head)."""
        out = []
        for t in times:
            w = rig.world(t)
            v = rig.skinned(w, body.idx)
            out.append([trouble_of(rig, body, head, arm, w, v)[1](ANGLES[:1])[0] for arm in arms.values()])
        return np.array(out)

    before = trouble()
    ws = [rig.world(t) for t in times]
    o, r = head_frame(ws[0], rig)
    n = max(1, round(SPREAD / np.median(np.diff(times))))
    picked = []
    for i, arm in enumerate(arms.values()):
        joints = arm.arm, arm.fore, arm.hand
        assert all(np.array_equal(times, rig.chans[(j, "rotation")][0]) for j in joints), "arm keys differ"
        side = 1 if ((ws[0](arm.arm)[:3, 3] - o) @ r)[0] > 0 else -1
        poses = [Pose(rig, arm, w) for w in ws]
        # hundredths of the whole arm, as the log and the guard count them: `values` drops points far from the head
        left = lambda p, d, f: 100 * (head.values(p.moved(d, np.radians(f), side)[0]) < HEAD_GAP).sum() / len(arm.skin)
        held = [p for p, now in zip(poses, before[:, i]) if now[1] > 0]
        best = np.inf, 0.0, 0
        for d, f in MOVES if held else []:
            if COST(d, f) >= best[0]:
                break  # the moves are sorted by size, and from here on the size alone costs more
            best = min(best, (COST(d, f) + WORTH * max(left(p, d, f) for p in held[::3]), d, f))
        _, d, f = best
        need = np.array([PARTS[np.argmin([q * COST(d, f) + WORTH * left(p, q * d, q * f) for q in PARTS])] if now[1] > 0 else 0.0
                         for p, now in zip(poses, before[:, i])])
        part = spread(need, n, all(turns(rig.chans[(j, "rotation")][1][[0, -1]])[0] < 5 for j in joints))
        was = [turns(rig.chans[(j, "rotation")][1]) for j in joints]
        for k in np.nonzero(part > 0)[0]:
            turn_arm_key(rig, ws[k], k, *joints, *poses[k].moved(part[k] * d, np.radians(part[k] * f), side)[1:])
        worse = max((turns(rig.chans[(j, "rotation")][1]) - t).max() for j, t in zip(joints, was))
        assert worse <= 20, f"{clip}: the arm turns {worse:.0f} degrees more between two keys than before"
        picked.append((d, f))
    after = trouble()
    for i, s in enumerate(arms):
        print(f"{clip} {s:<5} hand sent up to {picked[i][0] * 100:2.0f} cm out, elbow turned {picked[i][1]:+3d} degrees. "
              f"Before: {told(before[:, i])}. After: {told(after[:, i])}")
        more = after[:, i] - before[:, i]
        worse = np.nonzero((more > WORSE).any(1))[0]
        assert not len(worse), (f"{clip}: the move its neighbours need puts the {s} arm further into body or head at "
                                f"{len(worse)} keys, from {times[worse[0]]:.2f} s: up to {more[:, 0].max():.1f} cm deeper "
                                f"in the body, {more[:, 1].max():.0f} hundredths more of it in the head")
    return write_keys(raw, rig, clip, {(j, "rotation") for arm in arms.values() for j in (arm.arm, arm.fore, arm.hand)})


def main():
    assert len(sys.argv) > 3, __doc__
    raw = bytearray(open(sys.argv[1], "rb").read())
    for clip in sys.argv[3:]:
        raw = rest_on_head(raw, clip)
    open(sys.argv[2], "wb").write(raw)


if __name__ == "__main__":
    main()
