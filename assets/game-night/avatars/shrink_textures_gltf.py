"""Make the game copy of an avatar: every embedded texture scaled down to at most N pixels.

The masters keep Meshy's 4K textures. On the TV box one 4K texture takes about 67 MB of
graphics memory, so the copy the game loads uses 2K, which looks the same at TV size.
Usage: python3 -I shrink_textures_gltf.py <in.glb> <out.glb> [max_px=2048]
Needs ImageMagick (`magick`). Mesh, skin and clips are copied byte for byte.
"""
import json, struct, subprocess, sys


def read(path):
    raw = open(path, "rb").read()
    jl = struct.unpack("<I", raw[12:16])[0]
    bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
    return json.loads(raw[20:20 + jl]), raw[28 + jl:28 + jl + bl]


def shrink(data, mime, max_px):
    fmt = {"image/jpeg": "jpg", "image/png": "png"}[mime]
    args = ["magick", f"{fmt}:-", "-resize", f"{max_px}x{max_px}>"]
    args += ["-quality", "92"] if fmt == "jpg" else ["-define", "png:compression-level=9"]
    return subprocess.run(args + [f"{fmt}:-"], input=data, capture_output=True, check=True).stdout


def main():
    src, dst = sys.argv[1:3]
    max_px = int(sys.argv[3]) if len(sys.argv) > 3 else 2048
    j, blob = read(src)
    images = {im["bufferView"]: im["mimeType"] for im in j.get("images", []) if "bufferView" in im}
    assert all("uri" not in im for im in j.get("images", [])), "external image files not handled"
    out, before, after = bytearray(), 0, 0
    for i, v in enumerate(j["bufferViews"]):
        data = blob[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]]
        if i in images:
            before += len(data)
            data = shrink(data, images[i], max_px)
            after += len(data)
        out += b"\0" * (-len(out) % 4)
        v["byteOffset"], v["byteLength"], v["buffer"] = len(out), len(data), 0
        out += data
    out += b"\0" * (-len(out) % 4)
    j["buffers"] = [{"byteLength": len(out)}]
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + struct.pack("<I4s", len(out), b"BIN\0") + bytes(out)
    open(dst, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)
    print(f"{dst}: {len(images)} textures {before / 1e6:.1f} MB -> {after / 1e6:.1f} MB, file {(12 + len(body)) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
