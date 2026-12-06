"""Keep a clip on its spot: the hips keep their sideways and forward position from the first key.

Some Meshy clips walk the character away while they play (Catching Breath ends 1.4 m off its
spot), which is wrong for an avatar standing on a game board. This keeps the up-and-down motion
and every rotation, and only stops the travel.
Usage: python3 -I pin_clip_in_place_gltf.py <in.glb> <out.glb> <clip> [clip ...]
"""
import json, struct, sys
import numpy as np


def main():
    src, dst, *clips = sys.argv[1:]
    raw = bytearray(open(src, "rb").read())
    jl = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + jl])
    bin0 = 20 + jl + 8
    hips = next(i for i, n in enumerate(j["nodes"]) if n.get("name") == "Hips")
    found = set()
    for a in j["animations"]:
        if a["name"] not in clips:
            continue
        for c in a["channels"]:
            if c["target"] == {"node": hips, "path": "translation"}:
                acc = j["accessors"][a["samplers"][c["sampler"]]["output"]]
                view = j["bufferViews"][acc["bufferView"]]
                assert acc["componentType"] == 5126 and acc["type"] == "VEC3" and view.get("byteStride", 12) == 12
                start = bin0 + view.get("byteOffset", 0) + acc.get("byteOffset", 0)
                t = np.frombuffer(bytes(raw[start:start + acc["count"] * 12]), np.float32).reshape(-1, 3).copy()
                travel = np.hypot(*(t[:, [0, 2]] - t[0, [0, 2]]).T).max()
                t[:, 0], t[:, 2] = t[0, 0], t[0, 2]
                raw[start:start + t.nbytes] = t.tobytes()
                # keep the accessor bounds true to the data
                acc["min"], acc["max"] = t.min(0).tolist(), t.max(0).tolist()
                found.add(a["name"])
                print(f"{a['name']}: travel of up to {travel:.1f} (armature units) removed")
    assert found == set(clips), f"clips not found or without hips motion: {set(clips) - found}"
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + bytes(raw[20 + jl:])
    open(dst, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)


if __name__ == "__main__":
    main()
