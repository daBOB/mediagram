"""Tilt raised upper arms outward so human-made clips clear a big cartoon head.

Meshy's preset clips assume a human head; on a head as wide as the shoulders, raised hands
pass through it. For every key of LeftArm/RightArm this adds a rotation that swings the
arm away from the body's midline, scaled by how far the arm is raised: arms hanging down
are untouched, arms straight up get the full angle.
Usage: python3 -I widen_raised_arms_gltf.py <in.glb> <out.glb> [max_degrees=20] [skip_clip,...]
"""
import json, struct, sys
import numpy as np

WIDTH = {"SCALAR": 1, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def view(j, blob, i):
    a = j["accessors"][i]
    assert a["componentType"] == 5126 and "sparse" not in a, a
    bv = j["bufferViews"][a["bufferView"]]
    w = WIDTH[a["type"]]
    assert bv.get("byteStride", 0) in (0, 4 * w), "interleaved accessors not handled"
    off = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(blob, np.float32, a["count"] * w, off).reshape(a["count"], w)


def q2m(q):
    x, y, z, w = q / np.linalg.norm(q)
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def m2q(m):
    t = np.trace(m)
    if t > 0:
        s = 2 * np.sqrt(t + 1)
        return np.array([(m[2, 1] - m[1, 2]) / s, (m[0, 2] - m[2, 0]) / s, (m[1, 0] - m[0, 1]) / s, s / 4])
    i = int(np.argmax(np.diag(m)))
    jj, k = (i + 1) % 3, (i + 2) % 3
    s = 2 * np.sqrt(1 + m[i, i] - m[jj, jj] - m[k, k])
    q = np.zeros(4)
    q[i] = s / 4
    q[jj] = (m[jj, i] + m[i, jj]) / s
    q[k] = (m[k, i] + m[i, k]) / s
    q[3] = (m[k, jj] - m[jj, k]) / s
    return q


def axis_angle(axis, ang):
    x, y, z = axis
    c, s = np.cos(ang), np.sin(ang)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + s * k + (1 - c) * k @ k


def sample(times, values, t, path, step=False):
    if t <= times[0]:
        return values[0]
    if t >= times[-1]:
        return values[-1]
    k = np.searchsorted(times, t, "right") - 1
    if step:
        return values[k]
    f = (t - times[k]) / (times[k + 1] - times[k])
    a, b = values[k].astype(float), values[k + 1].astype(float)
    if path == "rotation":
        b = -b if np.dot(a, b) < 0 else b
        q = a * (1 - f) + b * f
        return q / np.linalg.norm(q)
    return a * (1 - f) + b * f


def main():
    src, dst = sys.argv[1], sys.argv[2]
    max_deg = float(sys.argv[3]) if len(sys.argv) > 3 else 20
    skip = set(sys.argv[4].split(",")) if len(sys.argv) > 4 else set()
    raw = bytearray(open(src, "rb").read())
    jlen = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + jlen])
    blob = memoryview(raw)[20 + jlen + 8:]
    nodes = j["nodes"]
    assert all("matrix" not in n for n in nodes), "matrix nodes not handled"
    name = {n.get("name"): i for i, n in enumerate(nodes)}
    parent = {c: p for p, n in enumerate(nodes) for c in n.get("children", [])}
    rest = [[np.array(n.get("translation", [0, 0, 0]), float), np.array(n.get("rotation", [0, 0, 0, 1]), float),
             np.array(n.get("scale", [1, 1, 1]), float)] for n in nodes]
    PATHS = ["translation", "rotation", "scale"]

    for anim in j["animations"]:
        if anim["name"] in skip:
            print(f"{anim['name']:<28} skipped")
            continue
        chans, arm_out = {}, {}
        for ch in anim["channels"]:
            s = anim["samplers"][ch["sampler"]]
            interp = s.get("interpolation", "LINEAR")
            assert interp in ("LINEAR", "STEP"), s
            node, path = ch["target"]["node"], ch["target"]["path"]
            chans[(node, path)] = (view(j, blob, s["input"])[:, 0].astype(float), view(j, blob, s["output"]).astype(float), interp == "STEP")
            if path == "rotation":
                arm_out[node] = s["output"]

        def pose(t):
            local = [list(x) for x in rest]
            for (node, path), (times, vals, step) in chans.items():
                local[node][PATHS.index(path)] = sample(times, vals, t, path, step)
            cache = {}

            def world(i):
                if i not in cache:
                    tr, r, sc = local[i]
                    m = np.eye(4)
                    m[:3, :3] = q2m(r) * sc
                    m[:3, 3] = tr
                    cache[i] = world(parent[i]) @ m if i in parent else m
                return cache[i]
            return world

        peak = 0.0
        for side, sign in (("Left", 1), ("Right", -1)):
            arm = name[f"{side}Arm"]
            if (arm, "rotation") not in chans:
                continue
            times, keys, _ = chans[(arm, "rotation")]
            new = keys.copy()
            for k, t in enumerate(times):
                world = pose(t)
                p = lambda n: world(name[n])[:3, 3]
                up = p("neck") - p("Hips")
                up /= np.linalg.norm(up)
                across = p("LeftArm") - p("RightArm")
                across -= up * np.dot(across, up)
                outward = sign * across / np.linalg.norm(across)
                d = p(f"{side}Hand") - p(f"{side}Arm")
                d /= np.linalg.norm(d)
                r = np.clip(np.dot(d, up) + 0.2, 0, 1)  # 0 below horizontal-ish, 1 straight up
                axis = np.cross(d, outward)
                if r == 0 or np.linalg.norm(axis) < 1e-6:
                    continue
                ang = np.radians(max_deg) * r * r * (3 - 2 * r)  # smoothstep
                if ang < 1e-9:
                    continue
                peak = max(peak, np.degrees(ang))
                pw = world(parent[arm])[:3, :3]
                rp = pw / np.linalg.norm(pw, axis=0)  # strip scale from the parent's world matrix
                q = m2q(rp.T @ axis_angle(axis / np.linalg.norm(axis), ang) @ rp @ q2m(keys[k]))
                new[k] = q if np.dot(q, keys[k]) >= 0 else -q
            # the measuring poses above read the original keys, so write back only now
            a = j["accessors"][arm_out[arm]]
            start = 20 + jlen + 8 + j["bufferViews"][a["bufferView"]].get("byteOffset", 0) + a.get("byteOffset", 0)
            raw[start:start + new.size * 4] = new.astype(np.float32).tobytes()
        print(f"{anim['name']:<28} arms tilted out by up to {peak:4.1f} deg")
    open(dst, "wb").write(raw)


if __name__ == "__main__":
    main()
