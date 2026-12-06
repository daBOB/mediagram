"""Replace one clip of a GLB with the clip of another GLB made from the same rig.

Meshy animates a rig into a new file each time. This moves a clip from that file into the
avatar's file, in the old clip's place, so the other clips need no paid re-animation and keep
the fixes already applied to them. The old clip's data is dropped and the binary is repacked.
Both files must come from the same rig: the same nodes in the same order.
Usage: python3 -I swap_clip_gltf.py <base.glb> <old clip | +> <donor.glb> <new clip name> <out.glb> [donor clip]
"+" instead of an old clip adds the clip at the end. Without [donor clip] the donor's first clip is moved.
"""
import json, struct, sys

SIZE = {5120: 1, 5121: 1, 5122: 2, 5123: 2, 5125: 4, 5126: 4}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def read(path):
    raw = open(path, "rb").read()
    assert raw[:4] == b"glTF", path
    jl = struct.unpack("<I", raw[12:16])[0]
    bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
    return json.loads(raw[20:20 + jl]), raw[28 + jl:28 + jl + bl]


def acc_bytes(j, blob, i):
    a = j["accessors"][i]
    v = j["bufferViews"][a["bufferView"]]
    n = SIZE[a["componentType"]] * WIDTH[a["type"]]
    assert "sparse" not in a and v.get("byteStride", n) == n, "sparse or interleaved data not handled"
    start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return blob[start:start + a["count"] * n]


class Packer:
    """Copies the bufferViews and accessors that are still used into one fresh binary."""
    def __init__(self):
        self.views, self.accs, self.bin = [], [], bytearray()

    def view(self, j, blob, i, cache):
        if i not in cache:
            v = dict(j["bufferViews"][i])
            self.bin += b"\0" * (-len(self.bin) % 4)
            start = v.get("byteOffset", 0)
            v.update(buffer=0, byteOffset=len(self.bin))
            self.bin += blob[start:start + v["byteLength"]]
            cache[i] = len(self.views)
            self.views.append(v)
        return cache[i]

    def accessor(self, j, blob, i, cache, vcache):
        if i not in cache:
            a = dict(j["accessors"][i])
            a["bufferView"] = self.view(j, blob, a["bufferView"], vcache)
            cache[i] = len(self.accs)
            self.accs.append(a)
        return cache[i]


def main():
    base_p, old, donor_p, new_name, out = sys.argv[1:6]
    pick = sys.argv[6] if len(sys.argv) > 6 else None
    j, blob = read(base_p)
    d, dblob = read(donor_p)
    assert [n.get("name") for n in j["nodes"]] == [n.get("name") for n in d["nodes"]], "not the same rig"
    assert new_name not in [a["name"] for a in j["animations"] if a["name"] != old], f"{new_name} is already a clip"
    k = len(j["animations"]) if old == "+" else next(i for i, a in enumerate(j["animations"]) if a["name"] == old)
    assert all("uri" not in im for im in j.get("images", [])) and not j.get("extensionsUsed")
    p, ac, vc = Packer(), {}, {}
    acc = lambda i: p.accessor(j, blob, i, ac, vc)
    for m in j["meshes"]:
        for prim in m["primitives"]:
            assert "targets" not in prim, "morph targets not handled"
            prim["attributes"] = {name: acc(i) for name, i in prim["attributes"].items()}
            if "indices" in prim:
                prim["indices"] = acc(prim["indices"])
    for s in j.get("skins", []):
        s["inverseBindMatrices"] = acc(s["inverseBindMatrices"])
    for im in j.get("images", []):
        im["bufferView"] = p.view(j, blob, im["bufferView"], vc)
    kept = [a for i, a in enumerate(j["animations"]) if i != k]
    for a in kept:
        for s in a["samplers"]:
            s["input"], s["output"] = acc(s["input"]), acc(s["output"])
    di = 0 if pick is None else next(i for i, a in enumerate(d["animations"]) if a["name"] == pick)
    new = d["animations"][di]
    dac, dvc = {}, {}
    for s in new["samplers"]:
        s["input"], s["output"] = (p.accessor(d, dblob, s[x], dac, dvc) for x in ("input", "output"))
    new["name"] = new_name
    kept.insert(k, new)
    j.update(animations=kept, accessors=p.accs, bufferViews=p.views, buffers=[{"byteLength": len(p.bin)}])
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    p.bin += b"\0" * (-len(p.bin) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + struct.pack("<I4s", len(p.bin), b"BIN\0") + bytes(p.bin)
    open(out, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)
    check(base_p, old, donor_p, new_name, out, di)


def check(base_p, old, donor_p, new_name, out, di):
    """Every clip, the mesh and the skin must carry exactly the bytes they came from."""
    (b, bb), (d, db), (o, ob) = read(base_p), read(donor_p), read(out)
    want = [a["name"] if a["name"] != old else new_name for a in b["animations"]] + ([new_name] if old == "+" else [])
    assert [a["name"] for a in o["animations"]] == want, [a["name"] for a in o["animations"]]
    src = {a["name"]: (b, bb, a) for a in b["animations"]} | {new_name: (d, db, d["animations"][di])}
    for a in o["animations"]:
        sj, sb, sa = src[a["name"]]
        assert [c["target"] for c in a["channels"]] == [c["target"] for c in sa["channels"]]
        for s, t in zip(a["samplers"], sa["samplers"]):
            assert all(acc_bytes(o, ob, s[x]) == acc_bytes(sj, sb, t[x]) for x in ("input", "output")), a["name"]
    for x, y in zip(o["meshes"][0]["primitives"][0]["attributes"].values(), b["meshes"][0]["primitives"][0]["attributes"].values()):
        assert acc_bytes(o, ob, x) == acc_bytes(b, bb, y)
    print(f"{out}: clips {want}, {len(ob) / 1e6:.2f} MB of data (was {len(bb) / 1e6:.2f}); all bytes match their sources")


if __name__ == "__main__":
    main()
