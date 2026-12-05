"""Build the whole Grundstück town in Blender and render it through the board camera.

usage: blender -b --python-exit-code 1 --python build_town.py -- --levels <spec> [--crops <file>] [--masks]
       [--preview] [--samples 64] [--save] [--out <dir>]
(without --python-exit-code Blender exits 0 when this script fails, and old pictures stay)

--levels   0 every plot unbuilt; L:P level L (1-5) on the plots whose field number has parity P (0 even, 1 odd),
           the rest unbuilt; or field=level pairs, e.g. 5=5,9=2
--crops    a JSON list of [x, y, w, h] in board pixels (BOARD in gs_layout, top-left origin): each is rendered on
           its own, pixel for pixel as in the whole picture, to <out>/<levels>-<x>-<y>.png. Without it: the whole
           board, to <out>/<levels>-board.png (with --preview at a quarter of the size and few samples).
--masks    after the pictures, the same views as ID masks (<name>-ids.png): a plot's buildings in red
           40 + 6 * field, everything else black, no anti-aliasing.
--streets  and as a street mask (<name>-streets.png): the loop's surfaces in the reds of STREET_VALUES.
Needs fetch_town_assets.py to have run. Pictures go to ~/.cache/grundstueck-board/town unless --out says.
"""
import argparse
import json
import os
import re
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "kopfnuss-arena")]
import gs_layout as L  # noqa: E402
import gs_materials as m  # noqa: E402
import gs_plants  # noqa: E402
import gs_scene  # noqa: E402
from gs_town import town  # noqa: E402
from kn_common import collection  # noqa: E402

BUILT = re.compile(r"^(house|hotel|flagpole_hotel|fountain_basin|fountain_water|fountain_column)_(\d+)")


def parse_levels(spec):
    """A levels spec as {field: level} for the plots that are built."""
    if spec == "0":
        return {}
    if re.fullmatch(r"[1-5]:[01]", spec):
        level, parity = map(int, spec.split(":"))
        return {f: level for f in L.PLOT_FIELDS if f % 2 == parity}
    levels = {int(f): int(v) for f, v in (pair.split("=") for pair in spec.split(","))}
    assert set(levels) <= set(L.PLOT_FIELDS) and all(0 <= v <= 5 for v in levels.values()), spec
    return levels


def id_value(field):
    """The 8-bit red of a plot's buildings in an ID mask."""
    return 40 + 6 * field


def ids(scene):
    """Switch the scene to flat colours without anti-aliasing: each plot's buildings in their ID red, all else
    black. What stands in front of a building stays black, so the mask is exactly what the buildings cover."""
    for obj in bpy.data.objects:
        hit = BUILT.match(obj.name)
        v = id_value(int(hit.group(2))) / 255 if hit else 0.0
        lin = v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4        # sRGB to the linear scene value
        obj.color = (lin, 0, 0, 1)
    scene.render.engine, scene.world.color = "BLENDER_WORKBENCH", (0, 0, 0)
    scene.display.shading.light, scene.display.shading.color_type = "FLAT", "OBJECT"
    scene.display.render_aa = "OFF"
    scene.render.dither_intensity = 0
    scene.view_settings.view_transform, scene.view_settings.look, scene.view_settings.exposure = "Standard", "None", 0


STREET_VALUES = {1: 250, 2: 200, 3: 150, 4: 100, 5: 60, 6: 80}  # asphalt, paving bands, kerb, pavement, railway, car park


def streets(scene):
    """Switch the scene to flat material colours without anti-aliasing: each surface of the street loop in its
    STREET_VALUES red, everything else black, so the mask holds only street the camera really sees."""
    for mat in bpy.data.materials:
        v = STREET_VALUES.get(mat.get("street", 0), 0) / 255
        mat.diffuse_color = (v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4, 0, 0, 1)
    ids(scene)
    scene.display.shading.color_type = "MATERIAL"


def views(scene, crops, preview, percent=25):
    """(file stem tail, border) for every picture to take; border None is the whole board."""
    w, h = L.BOARD
    scene.render.resolution_x, scene.render.resolution_y = w, h
    scene.render.resolution_percentage = percent if preview else 100
    if not crops:
        return [("board", None)]
    q = .25                               # Blender truncates border * size to a pixel: a quarter pixel in lands exactly
    return [(f"{x}-{y}", ((x + q) / w, (x + cw + q) / w, (h - y - ch + q) / h, (h - y + q) / h)) for x, y, cw, ch in crops]


def take(scene, out, stem, shots):
    for tail, border in shots:
        scene.render.use_border = scene.render.use_crop_to_border = border is not None
        if border:
            r = scene.render
            r.border_min_x, r.border_max_x, r.border_min_y, r.border_max_y = border
        scene.render.filepath = os.path.join(out, f"{stem}-{tail}.png")
        bpy.ops.render.render(write_still=True)
        print("rendered", scene.render.filepath, flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--levels", default="0")
    parser.add_argument("--crops")
    parser.add_argument("--masks", action="store_true")
    parser.add_argument("--streets", action="store_true")
    parser.add_argument("--masks-only", action="store_true")      # no colour picture, only the masks asked for
    parser.add_argument("--preview", action="store_true")
    parser.add_argument("--percent", type=int, default=25)          # the preview's size, in percent of the board
    parser.add_argument("--samples", type=int, default=64)
    parser.add_argument("--save", action="store_true")
    parser.add_argument("--out", default=os.path.join(m.CACHE, "town"))
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    levels = parse_levels(args.levels)
    stem = args.levels.replace(":", "p").replace(",", "_").replace("=", "l")
    crops = json.load(open(args.crops)) if args.crops else []
    scene = bpy.context.scene
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj)
    coll = collection("Grundstueck", scene)
    gs_plants.grow()                      # before the buildings: the hotel stands shrubs by its door
    town(coll, levels)
    gs_scene.daylight(scene, coll, L.SUN["up"], L.SUN["bearing"], .14, 7.0)
    gs_scene.render_settings(scene, 100, 16 if args.preview else args.samples, "AgX", exposure=.3)
    cam = L.CAMERA
    scene.camera = gs_scene.camera(coll, "board", cam["at"], cam["pitch"], cam["bearing"], cam["distance"], cam["lens"])
    scene.camera.data.clip_start = 100.0   # nothing is nearer; the flat masks' depth test then tells 3 cm apart
    os.makedirs(args.out, exist_ok=True)
    if args.save:
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(m.CACHE, f"town-{stem}.blend"))
    shots = views(scene, crops, args.preview, args.percent)
    if not args.masks_only:
        take(scene, args.out, stem, shots)
    if args.masks:
        ids(scene)
        take(scene, args.out, stem, [(tail + "-ids", border) for tail, border in shots])
    if args.streets:
        streets(scene)
        take(scene, args.out, stem, [(tail + "-streets", border) for tail, border in shots])


main()
