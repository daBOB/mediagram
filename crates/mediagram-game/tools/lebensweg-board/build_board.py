"""Build the Lebensberg board in Blender from the prototype's exported geometry, and render it.

usage: blender -b --python-exit-code 1 --python build_board.py -- [--shots overview,waterfall] [--size 50] [--samples 64]
(without --python-exit-code Blender exits 0 when this script fails, and the old .blend and pictures stay)

Needs export-board-from-prototype.mjs and fetch_board_textures.py to have run. Geometry and layout stay the
prototype's, but for the street, which is laid anew through its fields; this replaces every material, the light and
the camera. Renders and the .blend go to the cache.
"""
import argparse
import json
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lw_scatter  # noqa: E402
import lw_scene  # noqa: E402
import lw_street  # noqa: E402
import lw_surfaces  # noqa: E402
import lw_terrain  # noqa: E402
import lw_water  # noqa: E402
from lw_shader import CACHE, rgba  # noqa: E402

FOAM = "#f4f8fa"
UNSHADOWING = ("water", "waterfall", "stream-bed")  # a cast shadow would black out the bed under the water
PATHS = ("road", "pavement", "water", "stream-bed", "culvert")  # no grass tufts on these
GROUND = ("ledges", "base-grass")  # the mountain and the ring at its foot: what the tufts stand on
SMOOTH_WALL = "painted_plaster_wall"  # Poly Haven's "concrete" is board-marked: office blocks looked planked


def choose(old, band):
    """(what it is, how to make it) for an exported material; None keeps it as it came (pictures: field symbols,
    avatar skins). The first part is the cache key: equal surfaces share one material."""
    kind, mesh, tint = old["lw_kind"], old["lw_mesh"], old["lw_tint"]
    special = {"water": lw_water.water, "waterfall": lw_water.fall, "stream-bed": lw_terrain.stream_bed,
               "table": lw_surfaces.table}
    if mesh in special:
        return (mesh,), special[mesh]
    if mesh == "base-grass":
        kind = "ground"  # the ring at the mountain's foot is turf like the ledges
    if kind == "picture":
        return None
    if kind == "paint":
        if tint == FOAM:
            return ("foam",), lw_water.foam
        look = (tint,) + tuple(round(old[key], 2) for key in ("lw_rough", "lw_metal", "lw_coat", "lw_opacity", "lw_glow"))
        look += (old["lw_glow_tint"],)
        return ("paint",) + look, lambda: lw_surfaces.paint(*look)
    natural = {"ground": lambda: lw_terrain.ground(band), "snow_02": lw_terrain.summit,
               "cliff_side": lambda: lw_terrain.cliff(band), "gray_rocks": lambda: lw_terrain.boulder(band),
               "bark_brown_02": lw_surfaces.bark}
    if kind in natural:
        return (kind,), natural[kind]
    if kind == "forest_leaves_02":
        return ("flock", tint, old["lw_vertex_color"]), lambda: lw_surfaces.foliage(tint, band, old["lw_vertex_color"])
    scan, rough = SMOOTH_WALL if kind == "concrete" else kind, round(old["lw_rough"], 2)
    return ("built", scan, tint, rough), lambda: lw_surfaces.built(scan, tint, rough, band)


def rematerial(band):
    made = {}
    for old in [m for m in bpy.data.materials if "lw_kind" in m]:
        choice = choose(old, band)
        if choice is None:
            continue
        key, make = choice
        if key not in made:
            made[key] = make()
        old.user_remap(made[key])
        bpy.data.materials.remove(old)
    return made


def collection(name):
    coll = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(coll)
    return coll


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--shots", default="")
    parser.add_argument("--size", type=int, default=100)
    parser.add_argument("--samples", type=int, default=256)
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    with open(os.path.join(CACHE, "cameras.json")) as file:
        board = json.load(file)

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    geo, lights, cameras, fx = (collection("COL_Board_" + part) for part in ("Geo", "Lights", "Cameras", "FX"))
    bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children[geo.name]
    # no bone shapes: the importer's are 2 m spheres at the origin, one more mesh for everything below to step around
    bpy.ops.import_scene.gltf(filepath=os.path.join(CACHE, "lebensberg.glb"), disable_bone_shape=True)
    for obj in [o for o in bpy.data.objects if o.type == "LIGHT"]:
        bpy.data.objects.remove(obj)  # the prototype's lamp; the board gets its own sun

    bpy.context.view_layer.update()
    named = {}
    for obj in bpy.data.objects:
        named.setdefault(obj.name.split(".")[0], []).append(obj)
    foot = named[GROUND[1]][0]  # one colour all over in the prototype; the turf reads its stage from `Color`
    street = lw_street.lay(board["streets"], named[GROUND[0]] + [foot])
    street.data.materials.append(lw_terrain.street(lw_street.WIDTH / 2))
    geo.objects.link(street)
    named["road"] = [street]
    for obj in bpy.data.objects:  # the ground each thing stands on: its outermost group was placed on it
        root = obj
        while root.parent:
            root = root.parent
        obj["lw_base"] = root.matrix_world.translation.z
    shade = rgba(foot.material_slots[0].material["lw_tint"])
    for corner in foot.data.color_attributes.new("Color", "BYTE_COLOR", "CORNER").data:
        corner.color = shade

    snow_line = board["snowLine"]
    made = rematerial((snow_line - 1, snow_line + .2))  # the prototype's band: drifts from a metre below the last stage
    paths = collection("COL_Board_Paths")
    for name in PATHS:  # a layout may have no stream or no pavement
        for obj in named.get(name, ()):
            paths.objects.link(obj)
    for name in UNSHADOWING:
        for obj in named.get(name, ()):
            obj.visible_shadow = False
    # What no grass grows under. Not a tree's crown, and not what floats or sits high (the balloon, a roof's eaves):
    # only what reaches down to within a metre of the ground it stands on.
    standing = collection("COL_Board_Standing")
    for obj in [o for o in bpy.data.objects if o.type == "MESH"]:
        flock = any(slot.material.name.startswith("LW_Flock") for slot in obj.material_slots)
        low = min((obj.matrix_world @ Vector(corner)).z for corner in obj.bound_box) - obj["lw_base"]
        if not flock and low < 1.0 and obj.name.split(".")[0] not in PATHS + GROUND + ("table", "waterfall"):
            standing.objects.link(obj)
    lw_scatter.strew(named[GROUND[0]] + [foot], made["ground",], paths, standing, snow_line)
    print(f"board: {len(made)} materials, {lw_water.mist(fx, named.get('waterfall', ()))} mist balls")

    lw_scene.world(scene)
    lw_scene.sun(lights, board["sun"])
    lw_scene.render_settings(scene, args.size, args.samples)
    shots = {name: lw_scene.camera(cameras, name, shot, board["fov"]) for name, shot in board["shots"].items()}
    scene.camera = shots["overview"]
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(CACHE, "lebensberg.blend"))
    for name in filter(None, args.shots.split(",")):
        scene.camera = shots[name]
        scene.render.filepath = os.path.join(CACHE, f"after-{name}.png")
        bpy.ops.render.render(write_still=True)
        print("rendered", name)


if __name__ == "__main__":
    main()
