"""Check the built town by numbers: geometry faults per mesh, and solids standing in or over one another.

usage: blender -b ~/.cache/grundstueck-board/town-<levels>.blend --python-exit-code 1 --python qa_town.py
(build_town.py --save writes the .blend)
Prints one line per finding and exits 1 if there is any. What it cannot see (does it look like the thing?) is
checked by eye on the renders.
"""
import sys

import bmesh
import bpy
from mathutils import Vector

SOLID = ("house_", "hotel", "fountain_basin", "rathaus", "finanzamt", "notar_villa", "bahnhof", "baumarkt",
         "kiosk_", "far_house_", "litfass_", "pavilion_base", "pond_rim")     # things that must not stand in one another
found = []


def bounds(obj):
    points = [obj.matrix_world @ Vector(corner) for corner in obj.bound_box]
    return [min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]


def footprint(obj, below=3.0):
    """The ground rectangle of a building's walls: its vertices under `below` metres, so roof overhangs,
    awnings and balconies do not count."""
    points = [obj.matrix_world @ v.co for v in obj.data.vertices]
    low = [p for p in points if p.z < below] or points
    return (min(p.x for p in low), min(p.y for p in low)), (max(p.x for p in low), max(p.y for p in low))


scene = bpy.context.scene
meshes = [o for o in scene.objects if o.type == "MESH"]
for obj in meshes:
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    thin = sum(1 for f in bm.faces if f.calc_area() < 1e-8)
    loose = sum(1 for v in bm.verts if not v.link_faces)
    bm.free()
    lo, hi = bounds(obj)
    if thin or loose:
        found.append(f"{obj.name}: {thin} faces without area, {loose} loose vertices")
    if lo[2] < -1.01:
        found.append(f"{obj.name}: reaches {lo[2]:.2f} m, below the ground slab")
    if obj.name.startswith(SOLID) and lo[2] > .02:
        found.append(f"{obj.name}: floats, its lowest point is {lo[2]:.2f} m up")
solids = [(o.name, *footprint(o)) for o in meshes if o.name.startswith(SOLID)]
for i, (a, alo, ahi) in enumerate(solids):
    for b, blo, bhi in solids[i + 1:]:
        if all(alo[k] < bhi[k] - .05 and blo[k] < ahi[k] - .05 for k in range(2)):
            found.append(f"{a} and {b} stand in one another")
for obj in scene.objects:                                       # trees, shrubs and lamps are placed as instances
    if obj.instance_type == "COLLECTION" and obj.instance_collection.name.startswith("LIB_tree"):
        x, y = obj.matrix_world.translation[:2]                    # in the world: lots hang under turned frames
        for name, lo, hi in solids:
            if lo[0] - .4 < x < hi[0] + .4 and lo[1] - .4 < y < hi[1] + .4:
                found.append(f"a {obj.name} trunk at ({x:.1f}, {y:.1f}) stands in {name}")
print(f"qa: {len(meshes)} meshes, {len(solids)} solids, {len(found)} findings")
for line in found:
    print("qa:", line)
sys.exit(1 if found else 0)
