"""Make a boneless tail follow the hips as one rigid piece.

Meshy's biped rig has no tail bone, so it weights the tail to the two thighs; when the
legs move apart the tail's halves follow different legs and shear. This rewrites the skin
weights behind the body at hip height: the tail follows only Hips, and around its root the
original weights fade into Hips smoothly in all three directions, because a hard edge in the
selection tears the fur there. The middle of the seat, where the tail is rooted, follows the
hips too; its sides keep following the thighs.
Coordinates are the rest pose of a Meshy rig 1 m tall, facing +z.
Usage: python3 -I bind_tail_to_hips_gltf.py <in.glb> <out.glb> [z_start=-0.01] [blend=0.10]
"""
import json, struct, sys
import numpy as np



def smoothstep(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def main():
    src, dst = sys.argv[1], sys.argv[2]
    z0 = float(sys.argv[3]) if len(sys.argv) > 3 else -0.01
    blend = float(sys.argv[4]) if len(sys.argv) > 4 else 0.10
    raw = bytearray(open(src, "rb").read())
    jl = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + jl])
    bin0 = 20 + jl + 8

    def acc(i, dt, w):
        a = j["accessors"][i]
        bv = j["bufferViews"][a["bufferView"]]
        assert bv.get("byteStride", 0) in (0, np.dtype(dt).itemsize * w) and "sparse" not in a
        start = bin0 + bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        return start, np.frombuffer(bytes(raw[start:start + a["count"] * w * np.dtype(dt).itemsize]), dt).reshape(-1, w)

    attrs = j["meshes"][0]["primitives"][0]["attributes"]
    assert j["accessors"][attrs["JOINTS_0"]]["componentType"] == 5121, "expects uint8 joints"
    _, pos = acc(attrs["POSITION"], np.float32, 3)
    j_at, joints = acc(attrs["JOINTS_0"], np.uint8, 4)
    w_at, weights = acc(attrs["WEIGHTS_0"], np.float32, 4)
    names = [j["nodes"][i]["name"] for i in j["skins"][0]["joints"]]
    hips = names.index("Hips")

    x, y, z = pos.T
    # the tail is ~0.14 wide and sits at y 0.13-0.29; everything fades out around that
    s = (smoothstep(z0, z0 - blend, z) * (1 - smoothstep(0.08, 0.13, np.abs(x)))
         * smoothstep(0.06, 0.12, y) * (1 - smoothstep(0.30, 0.38, y)))
    idx = np.nonzero(s)[0]
    dense = np.zeros((len(idx), len(names)))
    np.add.at(dense, (np.repeat(np.arange(len(idx)), 4), joints[idx].ravel()), weights[idx].ravel())
    dense *= (1 - s[idx])[:, None]
    dense[:, hips] += s[idx]
    top = np.argsort(dense, 1)[:, ::-1][:, :4]
    tw = np.take_along_axis(dense, top, 1)
    tw /= tw.sum(1, keepdims=True)
    joints, weights = joints.copy(), weights.copy()
    joints[idx], weights[idx] = top.astype(np.uint8), tw.astype(np.float32)
    assert np.allclose(weights.sum(1)[idx], 1, atol=1e-5)

    raw[j_at:j_at + joints.nbytes] = joints.tobytes()
    raw[w_at:w_at + weights.nbytes] = weights.tobytes()
    open(dst, "wb").write(raw)
    print(f"{len(idx)} tail vertices rebound ({(s == 1).sum()} fully to Hips, {len(idx) - (s == 1).sum()} blended)")


if __name__ == "__main__":
    main()
