"""Geometry checks on the built board.

usage: blender -b --python-exit-code 1 ~/.cache/lebensweg-board/lebensberg.blend --python qa_board.py

The mountain and models are the prototype's geometry, checked by the prototype's own board checks. This
checks what build_board.py adds or could break: materials, the street, the grass scatter, the mist. One line per check;
a count other than 0 is a finding. Tufts are tested at their roots: blades lean up to 15 cm out from there.
"""
import json
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from build_board import GROUND, PATHS  # noqa: E402
from lw_scatter import SNOW_CUT  # noqa: E402
from lw_shader import CACHE  # noqa: E402
from lw_street import world_tree as bvh  # noqa: E402

UP = Vector((0, 0, 1))


def kind(obj):
    return obj.name.split(".")[0]


def root(obj):
    return root(obj.parent) if obj.parent else obj


def street_checks(meshes, ground, standing):
    """The street is the one mesh the build lays itself: every field on it, it on the ground, and nothing in its edges
    but what belongs on a street: the fields and the players' cars."""
    street = next(o for o in meshes if kind(o) == "road")
    road = bvh([street])
    fields = [o for o in bpy.data.objects if o.name.startswith("field-") and o.type == "EMPTY"]
    off_street = sum(road.ray_cast(o.matrix_world.translation + UP * .5, -UP, 1.5)[0] is None for o in fields)
    through = floating = 0
    for polygon in street.data.polygons:
        centre = street.matrix_world @ polygon.center
        hit = ground.ray_cast(centre + UP * .5, -UP, 2.0)[0]
        through += hit is not None and centre.z - hit.z < .003
        floating += hit is None or centre.z - hit.z > .03
    things = bvh([o for o in standing if not root(o).name.startswith(("field-", "car"))])
    blocked = sum(things.ray_cast(street.matrix_world @ v.co + UP * .02, UP, 3.0)[0] is not None for v in street.data.vertices)
    face_down = sum(polygon.normal.z <= 0 for polygon in street.data.polygons)
    print(f"QA street: {len(street.data.polygons)} faces, {len(fields)} fields, none at all: {int(not fields)}; fields off "
          f"the street: {off_street}; ground through the street: {through}; street off the ground: {floating}; "
          f"points under a building, a rock or a tree trunk: {blocked}; faces turned down: {face_down}")


def main():
    with open(os.path.join(CACHE, "cameras.json")) as file:
        snow_line = json.load(file)["snowLine"]
    meshes = [o for o in bpy.data.objects if o.type == "MESH" and o.users_collection]
    plain = [o.name for o in meshes for slot in o.material_slots
             if not slot.material.name.startswith("LW_") and slot.material.get("lw_kind") != "picture"]
    print("QA materials not replaced:", len(plain), plain[:5])
    print("QA images without pixels:", sum(1 for image in bpy.data.images if image.type == "IMAGE" and not image.size[0]))

    ground = bvh([o for o in meshes if kind(o) in GROUND])
    paths = bvh([o for o in meshes if kind(o) in PATHS])
    standing = list(bpy.data.collections["COL_Board_Standing"].objects)
    things = bvh(standing)
    street_checks(meshes, ground, standing)
    depsgraph = bpy.context.evaluated_depsgraph_get()
    tufts = [i.matrix_world.translation.copy() for i in depsgraph.object_instances
             if i.is_instance and i.object.name.startswith("FX_")]
    off_ground = on_path = high = under = buried = 0
    for at in tufts:
        hit = ground.ray_cast(at + UP * .5, -UP, 2.0)[0]
        off_ground += hit is None or abs(hit.z - at.z) > .01
        on_path += paths.find_nearest(at, .07)[0] is not None
        high += at.z > snow_line - SNOW_CUT + .01
        under += things.ray_cast(at + UP * .02, UP, 30)[0] is not None
        buried += ground.ray_cast(at + UP * .02, UP, 30)[0] is not None
    print(f"QA tufts: {len(tufts)}; none at all: {int(not tufts)}; roots off the ground: {off_ground}; "
          f"within 7 cm of road or water: {on_path}")
    print(f"QA tufts above the scatter's snow cut ({snow_line - SNOW_CUT:.2f} m; below it grass stands through the first drifts): {high}")
    print(f"QA tufts under a building, a rock or a car: {under}; under the mountain's shell or a ledge's lip: {buried}")
    sheets = sum(1 for o in meshes if kind(o) == "waterfall")
    balls = sum(1 for o in bpy.data.objects if o.name.startswith("FX_Mist"))
    print(f"QA mist balls {balls} for {sheets} sheets (two a fall), off by: {abs(balls - sheets // 2)}")


main()
