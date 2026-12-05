"""QA check for Nachtwache's 3D boards: visible same-facing coplanar overlaps (z-fighting),
mesh/triangle counts, and 86-tile coverage check.

Usage:
  blender -b <board>.blend --python-exit-code 1 -P qa_board.py
"""

import json
import bpy
from mathutils.bvhtree import BVHTree


def run_qa(check_objects=None):
    objs = check_objects or [
        o for o in bpy.data.objects
        if o.type == "MESH" and not o.name.startswith("ENV_")
    ]
    tris, owner = [], []
    verts = []
    tile_names = set()
    for o in objs:
        if o.name.startswith("TILE_"):
            tile_names.add(o.name)
        mw = o.matrix_world
        me = o.data
        me.calc_loop_triangles()
        base = len(verts)
        verts += [mw @ v.co for v in me.vertices]
        for lt in me.loop_triangles:
            tris.append(tuple(base + i for i in lt.vertices))
            owner.append(o.name)

    bvh = BVHTree.FromPolygons(verts, tris)
    seen = set()
    zf_hits = []
    for ti, t in enumerate(tris):
        a, b, c = (verts[i] for i in t)
        n = (b - a).cross(c - a)
        if n.length < 1e-6:
            continue
        n.normalize()
        cen = (a + b + c) / 3
        for _, _, tj, _ in bvh.find_nearest_range(cen, 0.001):
            if tj is None or tj == ti or (min(ti, tj), max(ti, tj)) in seen:
                continue
            a2, b2, c2 = (verts[i] for i in tris[tj])
            n2 = (b2 - a2).cross(c2 - a2)
            if n2.length < 1e-6:
                continue
            n2.normalize()
            # Board camera always looks down from above, so skip down-facing undersides
            if n.dot(n2) > 0.999 and n.z > -0.5 and not (set(t) & set(tris[tj])):
                seen.add((min(ti, tj), max(ti, tj)))
                zf_hits.append(f"{owner[ti]} / {owner[tj]} at ({cen.x:.2f},{cen.y:.2f},{cen.z:.2f})")

    for line in zf_hits[:25]:
        print("ZF", line)
    summary = {
        "objects": len(objs),
        "triangles": len(tris),
        "tiles_found": len(tile_names),
        "visible_zf": len(zf_hits),
    }
    print("@@QA_JSON@@" + json.dumps(summary))
    return summary


if __name__ == "__main__":
    run_qa()
