"""Remove thin loose pieces that Meshy sometimes builds next to a character.

When something in the concept picture stands beside the figure, Meshy can turn it into flat cards
about 1 cm thick. The rig then weights them to a hand or a leg, and they fly around in every clip.
A piece here is a set of triangles connected through shared positions (UV seams split vertices, so
those are welded first). Every piece except the largest whose thinnest extent is at most
`max_thickness` metres is dropped; thicker small pieces (eyes, a nose, a helmet crest) stay.
The vertices of a dropped piece go with it: left in the file they still stretch the bounding box
(a viewer then frames the figure too small) and count as surface for every tool that reads vertices.
Usage: python3 -I drop_stray_pieces_gltf.py <in.glb> <out.glb> [max_thickness=0.015]
"""
import json, struct, sys
import numpy as np


def read(path):
    raw = open(path, "rb").read()
    jl = struct.unpack("<I", raw[12:16])[0]
    bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
    return json.loads(raw[20:20 + jl]), raw[28 + jl:28 + jl + bl]


def pieces(P, I):
    """Piece id per triangle, connecting triangles that share a vertex position."""
    _, weld = np.unique(np.round(P / 1e-5).astype(np.int64), axis=0, return_inverse=True)
    T = weld.ravel()[I]
    parent = np.arange(T.max() + 1)

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    for a, b in ((0, 1), (1, 2)):
        for u, v in zip(T[:, a], T[:, b]):
            ru, rv = find(u), find(v)
            if ru != rv:
                parent[ru] = rv
    return np.array([find(x) for x in T[:, 0]])


def main():
    src, dst = sys.argv[1:3]
    thin = float(sys.argv[3]) if len(sys.argv) > 3 else 0.015
    j, blob = read(src)
    assert len(j["meshes"]) == 1 and len(j["meshes"][0]["primitives"]) == 1, "one mesh, one primitive expected"
    prim = j["meshes"][0]["primitives"][0]
    assert "targets" not in prim, "morph targets are not handled"
    pa, ia = j["accessors"][prim["attributes"]["POSITION"]], j["accessors"][prim["indices"]]
    pv, iv = j["bufferViews"][pa["bufferView"]], j["bufferViews"][ia["bufferView"]]
    dt = {5125: np.uint32, 5123: np.uint16}[ia["componentType"]]
    assert ia.get("byteOffset", 0) == 0 and sum(a.get("bufferView") == ia["bufferView"] for a in j["accessors"]) == 1, \
        "the indices must have a buffer view of their own"
    P = np.frombuffer(blob, np.float32, pa["count"] * 3, pv.get("byteOffset", 0) + pa.get("byteOffset", 0)).reshape(-1, 3)
    I = np.frombuffer(blob, dt, ia["count"], iv.get("byteOffset", 0) + ia.get("byteOffset", 0)).reshape(-1, 3)
    roots = pieces(P, I.astype(np.int64))
    ids, counts = np.unique(roots, return_counts=True)
    biggest = ids[np.argmax(counts)]
    drop = []
    for r in ids:
        if r == biggest:
            continue
        v = np.unique(I[roots == r])
        if (P[v].max(0) - P[v].min(0)).min() <= thin:
            drop.append(r)
    keep = ~np.isin(roots, drop)
    used = np.unique(I[keep])
    renumber = np.zeros(pa["count"], np.int64)
    renumber[used] = np.arange(len(used))
    print(f"{dst}: {len(ids)} pieces, dropped {len(drop)} thin ones "
          f"({(~keep).sum()} of {len(I)} triangles, {pa['count'] - len(used)} of {pa['count']} vertices)")
    swap = {ia["bufferView"]: renumber[I[keep]].astype(dt).tobytes()}
    for at in prim["attributes"].values():
        a = j["accessors"][at]
        v = j["bufferViews"][a["bufferView"]]
        w = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        t = np.dtype({5126: np.float32, 5121: np.uint8, 5123: np.uint16}[a["componentType"]])
        assert a.get("byteOffset", 0) == 0 and v.get("byteStride", 0) in (0, t.itemsize * w) \
            and sum(x.get("bufferView") == a["bufferView"] for x in j["accessors"]) == 1, \
            "each vertex attribute must have a buffer view of its own"
        rows = np.frombuffer(blob, t, a["count"] * w, v.get("byteOffset", 0)).reshape(-1, w)[used]
        swap[a["bufferView"]] = rows.tobytes()
        a["count"] = len(used)
        if "min" in a:  # keep the accessor bounds true to the data
            a["min"], a["max"] = rows.min(0).tolist(), rows.max(0).tolist()
    out = bytearray()
    for i, v in enumerate(j["bufferViews"]):
        data = swap[i] if i in swap else blob[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]]
        out += b"\0" * (-len(out) % 4)
        v.update(byteOffset=len(out), byteLength=len(data), buffer=0)
        out += data
    ia["count"] = int(keep.sum() * 3)
    out += b"\0" * (-len(out) % 4)
    j["buffers"] = [{"byteLength": len(out)}]
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + struct.pack("<I4s", len(out), b"BIN\0") + bytes(out)
    open(dst, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)


if __name__ == "__main__":
    main()
