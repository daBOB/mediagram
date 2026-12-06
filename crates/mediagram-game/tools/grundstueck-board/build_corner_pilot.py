"""Build one street corner of the Grundstück town in Blender and render it: the look pilot.

usage: blender -b --python-exit-code 1 --python build_corner_pilot.py -- [--levels 035] [--shots board,corner]
       [--size 50] [--samples 64] [--masks]
(without --python-exit-code Blender exits 0 when this script fails, and the old pictures stay)

Three plots north of a street that runs along x. `--levels` gives each its building level, west to east:
0 unbuilt, 1 to 4 that many houses, 5 the hotel. Needs fetch_town_assets.py to have run. The .blend and the
pictures (<shot>-<levels>.png) go to ~/.cache/grundstueck-board.
"""
import argparse
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "kopfnuss-arena")]
import gs_ground as g  # noqa: E402
import gs_materials as m  # noqa: E402
import gs_plants  # noqa: E402
import gs_scene  # noqa: E402
from gs_house import house  # noqa: E402
from gs_mesh import Builder, turned  # noqa: E402
from gs_plot import BACK, FRONT, WIDE, plot  # noqa: E402
from kn_common import collection  # noqa: E402

PLOTS = (-36.0, -12.0, 12.0)                  # the west edges of the three plots
SHOTS = {  # name: (looked at, pitch, bearing the camera stands on, distance, lens[, width of a parallel view])
    "corner": ((2, 17, 3), 33, 205, 98, 50), "tv": ((0, 18, 0), 55, 180, 120, 50),
    "hotel": ((24, 17, 7.5), 20, 200, 52, 45), "houses": ((-1, 16, 3), 24, 190, 42, 45),
    "board": ((0, 19, 0), 55, 180, 300, 50, 88),          # from due south without perspective: a plot is a rectangle
    "drone": ((0, 17, 4), 40, 155, 118, 50),              # from the south-east: with --sun-from 228 no shadow falls on
}                                                         # a wall this camera sees, whatever the neighbour has built
HEDGES = [  # x0, y0, x1, y1, height: between the plots, behind them, and along the far side of the street
    *((x - .3, 6.3, x + .3, 35.4, 1.3) for x in range(-60, 61, 24)), (-60.3, 35.4, 60.3, 36.0, 1.5),
    (-110, -6.9, -40, -6.3, 1.0), (-34, -6.9, 14, -6.3, 1.0), (18, -6.9, 110, -6.3, 1.0),
]
KINDS = ("tree_round", "tree_tall", "tree_wide")
PLANTS = [  # kind, x, y, height: what stands whatever is built. No tree on a plot: its crown would hang over the edge
    ("tree_wide", -47.0, 27.0, 8.0), ("tree_round", -41.0, 14.0, 7.5), ("tree_tall", -40.5, 28.0, 9.0),
    ("tree_round", 52.0, 26.0, 8.5), ("tree_wide", 41.0, 13.0, 7.5), ("tree_round", 40.5, 28.5, 8.0),
    ("tree_wide", -28.0, -16.0, 7.5), ("tree_round", 20.0, -18.0, 6.5), ("tree_tall", 44.0, -15.0, 9.5),
    ("tree_round", -6.0, -24.0, 7.5), ("tree_wide", 4.0, -34.0, 8.5),
    *((KINDS[i % 3], -86 + i * 8.2, 41.5 + (i * 7) % 5, 8.5 + (i * 5) % 4) for i in range(22)),
    *((("tree_wide", "tree_round")[i % 2], -90 + i * 12.0, 73 + (i * 3) % 6, 10 + i % 3) for i in range(16)),
    ("shrub", -55, 22, 1.6), ("shrub", 42, 21, 1.5), ("shrub", -14, -12, 1.6), ("shrub", 30, -11, 1.5),
    *(("street_lamp_01", x + 1.2, 4.3, None) for x in range(-60, 60, 24)),
]


def town(coll, levels):
    """The ground with its street, the three plots at their levels, a street of houses behind to close the view,
    and every hedge, tree and lamp."""
    b = Builder("ground")
    b.box((-400, -400, -1), (400, 400, 0), g.lawn())
    g.street(b, -200, 200, range(-132, 133, 24))
    for x0 in (-60.0, 36.0):                                               # the neighbours' gardens
        b.box((x0 + .3, FRONT + .3, -.1), (x0 + WIDE - .3, BACK - .3, .02), g.lawn(.03))
    hedges, plants = list(HEDGES), list(PLANTS)
    for i, (x0, level) in enumerate(zip(PLOTS, levels)):
        more = plot(coll, b, x0, level, i)
        hedges += more[0]
        plants += more[1]
    b.object(coll)
    for i in range(8):
        house(coll, turned((-80 + i * 21, 54 + (i * 5) % 4)), f"house_far_{i}", w=8 + i % 2, storeys=1 + i % 2,
              plaster=("#efe6d2", "#e6dccb", "#f3e3bd")[i % 3], tiles=("clay_roof_tiles_02", "clay_roof_tiles")[i % 2],
              flowers=False)
    gs_plants.hedges(coll, hedges)
    for i, (kind, x, y, height) in enumerate(plants):
        gs_scene.stand(coll, kind, x, y, height, turn=i * 2.4 if kind in gs_plants.TREES else 0.0)


def silhouettes(scene):
    """Switch the scene to flat white on black: the plots' buildings white, all else black. What stands in front
    of a building stays black, so a picture taken now is the mask of what the buildings cover in that view."""
    for obj in bpy.data.objects:
        built = obj.name.startswith(("house_", "hotel_", "flagpole_hotel", "fountain")) and not obj.name.startswith("house_far")
        obj.color = (1, 1, 1, 1) if built else (0, 0, 0, 1)
    scene.render.engine, scene.world.color = "BLENDER_WORKBENCH", (0, 0, 0)
    scene.display.shading.light, scene.display.shading.color_type = "FLAT", "OBJECT"
    scene.view_settings.view_transform, scene.view_settings.look, scene.view_settings.exposure = "Standard", "None", 0


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--masks", action="store_true")    # after the pictures, the buildings' masks: <shot>-<levels>-mask.png
    parser.add_argument("--levels", default="035")
    parser.add_argument("--shots", default="board")
    parser.add_argument("--size", type=int, default=50)
    parser.add_argument("--samples", type=int, default=64)
    parser.add_argument("--view", default="AgX")
    parser.add_argument("--exposure", type=float, default=.3)
    parser.add_argument("--sun", type=float, default=7.0)
    parser.add_argument("--sky", type=float, default=.14)
    parser.add_argument("--sun-up", type=float, default=34.0)
    parser.add_argument("--sun-from", type=float, default=196.0)    # nearly behind the camera: a shadow stays on its own plot
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    levels = [int(c) for c in args.levels]
    assert len(levels) == len(PLOTS) and max(levels) <= 5, "--levels wants three digits from 0 to 5"
    scene = bpy.context.scene
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj)
    coll = collection("Grundstueck", scene)
    gs_plants.grow()                      # before the buildings: the hotel stands shrubs by its door
    town(coll, levels)
    gs_scene.daylight(scene, coll, args.sun_up, args.sun_from, args.sky, args.sun)
    gs_scene.render_settings(scene, args.size, args.samples, args.view, exposure=args.exposure)
    out = os.path.join(m.CACHE, "renders")
    os.makedirs(out, exist_ok=True)
    cameras = {name: gs_scene.camera(coll, name, *SHOTS[name]) for name in SHOTS}
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(m.CACHE, "corner-pilot.blend"))
    for tail in ("", "-mask") if args.masks else ("",):
        if tail:
            silhouettes(scene)
        for name in filter(None, args.shots.split(",")):
            scene.camera, scene.render.filepath = cameras[name], os.path.join(out, f"{name}-{args.levels}{tail}.png")
            bpy.ops.render.render(write_still=True)
            print("rendered", scene.render.filepath, flush=True)


main()
