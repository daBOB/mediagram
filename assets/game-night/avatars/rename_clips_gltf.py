"""Rename clips in a GLB, so every avatar's motions carry the same names.

Usage: python3 -I rename_clips_gltf.py <in.glb> <out.glb> old=new [old=new ...]
Names not found are an error, so a typo cannot pass silently.
"""
import json, struct, sys


def main():
    src, dst, *pairs = sys.argv[1:]
    raw = open(src, "rb").read()
    jl = struct.unpack("<I", raw[12:16])[0]
    j = json.loads(raw[20:20 + jl])
    rest = raw[20 + jl:]  # the BIN chunk, header included, stays byte for byte
    names = {a["name"]: a for a in j["animations"]}
    for pair in pairs:
        old, new = pair.split("=", 1)
        assert old in names, f"no clip named {old}; clips: {list(names)}"
        names[old]["name"] = new
    final = [a["name"] for a in j["animations"]]
    assert len(set(final)) == len(final), f"duplicate clip names: {final}"
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    body = struct.pack("<I4s", len(js), b"JSON") + js + rest
    open(dst, "wb").write(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)
    print(f"{dst}: {final}")


if __name__ == "__main__":
    main()
