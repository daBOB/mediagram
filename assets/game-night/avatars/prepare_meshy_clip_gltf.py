"""Make a one-clip Meshy animation file ready for add-gestures.sh: give the clip its name, and give every joint
the clip does not move a still track at its rest turn.

Meshy names a preset clip "Armature|Run_03|baselayer" and a clip from a written description "retarget_clip";
add-gestures.sh names a clip after the donor's own name, so it is set here. Run 3 also leaves two end bones of the
head without keys, and fit_clip_to_skeleton_gltf.py needs a key on every joint to fit a clip to another skeleton.
The still tracks use the hips' key times, which the fitter compares with the clip it fits.
Usage: python3 -I prepare_meshy_clip_gltf.py <in.glb> <out.glb> <clip name>
"""
import json, struct, sys
import numpy as np


def main():
    src, dst, name = sys.argv[1:]
    raw = open(src, "rb").read()
    jl = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + jl])
    bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
    binary = bytearray(raw[28 + jl:28 + jl + bl])
    assert len(j["animations"]) == 1, [a["name"] for a in j["animations"]]
    anim = j["animations"][0]
    anim["name"] = name
    nodes = j["nodes"]
    hips = next(i for i, n in enumerate(nodes) if n.get("name") == "Hips")
    have = {(c["target"]["node"], c["target"]["path"]) for c in anim["channels"]}
    hip_rot = next(c for c in anim["channels"] if c["target"] == {"node": hips, "path": "rotation"})
    times = anim["samplers"][hip_rot["sampler"]]["input"]
    count = j["accessors"][times]["count"]
    for joint in j["skins"][0]["joints"]:
        if (joint, "rotation") in have:
            continue
        rest = nodes[joint].get("rotation", [0.0, 0.0, 0.0, 1.0])
        data = np.tile(np.asarray(rest, "<f4"), (count, 1)).tobytes()
        binary += b"\0" * (-len(binary) % 4)
        j["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(data)})
        binary += data
        j["accessors"].append({"bufferView": len(j["bufferViews"]) - 1, "componentType": 5126, "count": count, "type": "VEC4"})
        anim["samplers"].append({"input": times, "output": len(j["accessors"]) - 1, "interpolation": "LINEAR"})
        anim["channels"].append({"sampler": len(anim["samplers"]) - 1, "target": {"node": joint, "path": "rotation"}})
        print(f"{name}: {nodes[joint]['name']} held still at its rest turn")
    binary += b"\0" * (-len(binary) % 4)
    j["buffers"][0]["byteLength"] = len(binary)
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I", len(js)) + b"JSON" + js + struct.pack("<I", len(binary)) + b"BIN\0" + bytes(binary)
    open(dst, "wb").write(b"glTF" + struct.pack("<II", 2, 12 + len(body)) + body)


if __name__ == "__main__":
    main()
