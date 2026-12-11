"""A round's name as block letters, each its own object standing on its baseline: ink fronts, painted sides."""
import math
import os

import bmesh
import bpy
from mathutils import Matrix, Vector

import kn_common
import kn_materials

HERE = os.path.dirname(os.path.abspath(__file__))
SIZE, DEPTH, GAP = 2.5, .55, .26  # a letter's height and thickness, and the air between two, before the row is fitted
EDGE = .035


def _letter(ch, face, ink, side):
    """One letter as a mesh lying on its back, centred left to right, and its width."""
    font = bpy.data.curves.new("Title_" + ch, "FONT")
    font.font = face
    font.body = ch
    font.size = SIZE
    temp = bpy.data.objects.new("TitleFont", font)
    mesh = bpy.data.meshes.new_from_object(temp)
    bpy.data.objects.remove(temp)
    bpy.data.curves.remove(font)
    # The font's own extrusion comes out as loose shells that do not meet along straight strokes (holes on the
    # tops of P, F, E, L and T). So take only its flat outline fill and raise the walls here: closed by construction.
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(1), verts=bm.verts, edges=bm.edges)
    raised = bmesh.ops.extrude_face_region(bm, geom=bm.faces[:])
    bmesh.ops.translate(bm, verts=[g for g in raised["geom"] if isinstance(g, bmesh.types.BMVert)], vec=(0, 0, DEPTH))
    bmesh.ops.translate(bm, verts=bm.verts, vec=(0, 0, -DEPTH / 2))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bm.calc_volume(signed=True) < 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    print("BUMPER letter", ch, "open edges", sum(e.is_boundary for e in bm.edges),
          "not manifold", sum(not e.is_manifold for e in bm.edges), "volume", round(bm.calc_volume(signed=True), 2))
    bm.to_mesh(mesh)
    bm.free()
    xs = [v.co.x for v in mesh.vertices]
    mid, width = (min(xs) + max(xs)) / 2, max(xs) - min(xs)
    # a tail under the line (Q) would sink into the floor the letters stand on: such a letter stands on its tail
    sunk = min(0.0, min(v.co.y for v in mesh.vertices))
    for v in mesh.vertices:
        v.co.x -= mid
        v.co.y -= sunk
    mesh.materials.append(ink)
    mesh.materials.append(side)
    mesh.polygons.foreach_set("material_index", [0 if p.normal.z > .7 else 1 for p in mesh.polygons])
    return mesh, width


def row(name, width, max_size, cast):
    """The name's letters in `cast`, each with its offset from the row's middle. The row is made `width` wide,
    unless that needs letters taller than `max_size`. A space is no letter, only a gap of half the letter size."""
    face = bpy.data.fonts.load(os.path.join(HERE, "BricolageGrotesque-800.ttf"), check_existing=True)
    ink = kn_materials.lacquer("BumperInk", "#2a1763", .2, .9)  # the TV header's ink, as lacquer
    # painted sides, not metal: gold leaf mirrored the dark of the studio picture as black ticks on the letters' tops
    side = kn_materials.lacquer("BumperSide", "#ffb72e", .25, .8)
    made, x = [], 0.0
    for ch in name.upper():
        if ch == " ":
            x += SIZE / 2 - GAP
            continue
        mesh, wide = _letter(ch, face, ink, side)
        made.append((ch, mesh, x + wide / 2))
        x += wide + GAP
    total = x - GAP
    fit = min(width / total, max_size / SIZE)
    print("BUMPER row", name, "letters", len(made), "natural width", round(total, 4), "fitted by", round(fit, 4))
    letters = []
    for i, (ch, mesh, centre) in enumerate(made):
        mesh.transform(Matrix.Scale(fit, 4))
        obj = kn_common.place(f"Title_{i:02d}_{ch}", mesh, None, cast)
        obj.rotation_euler.x = math.pi / 2
        edge = obj.modifiers.new("RoundedEdge", "BEVEL")  # the font's own bevel left a hole where each outline starts
        edge.width, edge.segments, edge.limit_method, edge.angle_limit = EDGE * fit, 2, "ANGLE", math.radians(40)
        letters.append((obj, Vector(((centre - total / 2) * fit, 0, 0))))
    return letters
