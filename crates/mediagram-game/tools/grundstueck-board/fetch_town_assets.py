"""Download the CC0 Poly Haven sources the Grundstück town is built from.

Run with plain Python: python3 fetch_town_assets.py
Files land in ~/.cache/grundstueck-board (out of git, re-fetchable): scans as <asset>_<map>.jpg, models as
models/<asset>/ with their glTF, its buffer and its textures.
"""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "kopfnuss-arena"))
import fetch_textures as stage  # noqa: E402  the same downloader; only the list and the folder differ

SURFACE = ("Diffuse", "Rough", "Displacement")  # the height map is the bump: it works on any face without tangents

stage.CACHE = os.path.expanduser("~/.cache/grundstueck-board")
stage.TEXTURES = {name: ("2k", SURFACE) for name in (
    # street and ground
    "asphalt_04", "cobblestone_floor_08", "concrete_pavement", "rectangular_paving", "gravel_floor_02",
    "concrete_floor_02",
    # walls
    "white_stucco", "painted_plaster_wall", "large_sandstone_blocks", "brick_wall_001", "brown_planks_05",
    # roofs
    "clay_roof_tiles_02", "clay_roof_tiles", "roof_tiles", "roof_slates_03",
)}
stage.HDRIS = {}
MODELS = {"street_lamp_01": "1k"}


def model(asset, res):
    """A model's glTF with everything it refers to, kept in the layout the glTF expects."""
    entry = json.loads(stage.get(f"https://api.polyhaven.com/files/{asset}"))["gltf"][res]["gltf"]
    folder = os.path.join(stage.CACHE, "models", asset)
    for rel, part in {os.path.basename(entry["url"]): entry, **entry["include"]}.items():
        path = os.path.join(folder, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        if not os.path.exists(path) or os.path.getsize(path) != part["size"]:  # a cut-off download is fetched again
            data = stage.get(part["url"])
            if len(data) != part["size"]:
                raise SystemExit(f"{asset} {rel}: got {len(data)} bytes, expected {part['size']}")
            with open(path, "wb") as out:
                out.write(data)
        print(asset, rel, os.path.getsize(path))


if __name__ == "__main__":
    stage.main()
    for name, size in MODELS.items():
        model(name, size)
