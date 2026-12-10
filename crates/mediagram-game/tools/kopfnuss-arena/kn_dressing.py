"""Set dressing shared by the Kopfnuss stages: curtains, mouldings, marquee bulbs, spotlights with beams."""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kn_common import add_sphere, box, empty, fx, place, pydata

FPS = 30  # the scene's frame rate, so a beat's seconds export as seconds


def curtain(name, start, end, z0, z1, mat, coll, parent=None, folds=10, depth=.28, tex=.6):
    """A hanging drape from `start` to `end` (floor points): deep folds, gathered a little tighter at the top."""
    start, end = Vector((*start, 0)), Vector((*end, 0))
    along = end - start
    out = Vector((along.y, -along.x, 0)).normalized()
    columns = folds * 10
    verts, faces = [], []
    for row, (z, gather) in enumerate(((z0, 1.0), ((z0 + z1) / 2, .85), (z1, .6))):
        for i in range(columns + 1):
            t = i / columns
            wave = math.sin(t * folds * math.tau) + .35 * math.sin(t * folds * math.tau * 2.3 + row)
            p = start + along * t + out * wave * depth * gather
            verts.append((p.x, p.y, z))
    for row in range(2):
        for i in range(columns):
            a = row * (columns + 1) + i
            faces.append((a, a + 1, a + columns + 2, a + columns + 1))
    drape = place(name, pydata(name, verts, faces), mat, coll, parent, smooth=True, tex=tex)
    drape["open"] = True  # a one-sided sheet, seen from whichever side faces the camera
    return drape


def moulding(name, center, width, height, mat, coll, parent, bar=.05, tex=1.0):
    """A raised rectangular frame on a wall or door, in the XZ plane at depth center.y."""
    w, h, b = width / 2, height / 2, bar / 2

    def rect(dx, dz, depth):
        return [(-dx, depth, -dz), (dx, depth, -dz), (dx, depth, dz), (-dx, depth, dz)]
    # one closed frame (outer and inner rectangle, front and back), not four bars overlapping at the corners
    verts = rect(w + b, h + b, -b) + rect(w - b, h - b, -b) + rect(w + b, h + b, b) + rect(w - b, h - b, b)
    faces = []
    for i in range(4):
        n = (i + 1) % 4
        faces += [(i, n, 4 + n, 4 + i), (8 + n, 8 + i, 12 + i, 12 + n), (8 + i, 8 + n, n, i), (4 + i, 4 + n, 12 + n, 12 + i)]
    return place(name, pydata(name, verts, faces), mat, coll, parent, center, tex=tex)


def bulbs(name, points, radius, mat, coll, parent=None, tex=1.0):
    """Marquee bulbs as one mesh, so a hundred of them cost one object."""
    verts, faces = [], []
    for point in points:
        add_sphere(verts, faces, point, (radius,) * 3, 10)
    return place(name, pydata(name, verts, faces), mat, coll, parent, smooth=True, tex=tex)


def beam(name, at, target, radius, color, coll, parent=None, sides=28):
    """A spotlight's light cone, drawn by the TV as an additive haze. UV v runs from the lamp (0) to the floor (1)."""
    at, target = Vector(at), Vector(target)
    axis = (target - at).normalized()
    side = axis.orthogonal().normalized()
    other = axis.cross(side)
    verts, faces, uvs = [], [], []
    for centre, r in ((at, radius * .08), (target, radius)):
        for j in range(sides):
            a = math.tau * j / sides
            verts.append(centre + (side * math.cos(a) + other * math.sin(a)) * r)
    for j in range(sides):
        n = (j + 1) % sides
        faces.append((j, n, sides + n, sides + j))
        uvs += [(j / sides, 0), ((j + 1) / sides, 0), ((j + 1) / sides, 1), (j / sides, 1)]
    mesh = pydata(name, verts, faces)
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", [c for uv in uvs for c in uv])
    return fx(place(name, mesh, None, coll, parent, smooth=True), "beam", color)


def fx_quad(name, at, width, height, kind, color, coll, parent=None, upright=False):
    """A quad the TV fills with an animated effect: flat on the floor (pad rings, sweeps), or upright facing
    the front (door sparkle, star halo)."""
    w, h = width / 2, height / 2
    corners = [(-w, 0, -h), (w, 0, -h), (w, 0, h), (-w, 0, h)] if upright else [(-w, -h, 0), (w, -h, 0), (w, h, 0), (-w, h, 0)]
    mesh = pydata(name, corners, [(0, 1, 2, 3)])
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", [0, 0, 1, 0, 1, 1, 0, 1])
    return fx(place(name, mesh, None, coll, parent, at), kind, color)


def fx_ring(name, z, radius, half, kind, color, coll, parent=None, segments=96):
    """A flat band over a floor light ring, for its animated glow. UV u runs round the ring, v across the band."""
    verts, faces, uvs = [], [], []
    for i in range(segments):
        a = math.tau * i / segments
        for r in (radius - half, radius + half):
            verts.append((math.cos(a) * r, math.sin(a) * r, z))
        n = (i + 1) % segments
        faces.append((i * 2, i * 2 + 1, n * 2 + 1, n * 2))
        uvs += [(i / segments, 0), (i / segments, 1), ((i + 1) / segments, 1), ((i + 1) / segments, 0)]
    mesh = pydata(name, verts, faces)
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", [c for uv in uvs for c in uv])
    return fx(place(name, mesh, None, coll, parent), kind, color)


def cyclorama(name, radius, start, end, height, mat, coll, parent=None, z=0.0, tex=.3, segments=64):
    """The curved studio back wall, seen from the stage centre."""
    verts, faces = [], []
    for i in range(segments + 1):
        a = start + (end - start) * i / segments
        for h in (z, z + height):
            verts.append((math.cos(a) * radius, math.sin(a) * radius, h))
        if i:
            faces.append((i * 2 - 2, i * 2, i * 2 + 1, i * 2 - 1))
    wall = place(name, pydata(name, verts, faces), mat, coll, parent, smooth=True, tex=tex)
    wall["open"] = True
    return wall


def row(y, z=0.0, count=8, step=1.75, bow=.15):
    """Where a full room of players stands: a row across the stage, its ends a little nearer the camera."""
    return [((i - (count - 1) / 2) * step, y - abs(i - (count - 1) / 2) * bow, z) for i in range(count)]


def spots(prefix, points, coll, parent):
    """The players' places, <prefix>Spot_1 … from the left as the stage camera sees them."""
    return [empty(f"{prefix}Spot_{i + 1}", coll, parent, at=at) for i, at in enumerate(points)]


def beat(set_name, obj, path, keys):
    """The world's one move when the round's next item comes: `keys` are (seconds, value[, "CONSTANT"]) on one
    property of one piece, and the last value is the first, so the move can play again and again. A key marked
    CONSTANT holds until the next one: how a piece jumps unseen, off the picture. The piece is baked apart from
    the rest of the set, so it can move."""
    edit = bpy.context.preferences.edit
    was = edit.keyframe_new_interpolation_type
    try:
        for key in keys:
            edit.keyframe_new_interpolation_type = key[2] if len(key) > 2 else "BEZIER"
            setattr(obj, path, key[1])
            obj.keyframe_insert(path, frame=1 + round(key[0] * FPS))
    finally:
        edit.keyframe_new_interpolation_type = was
    obj.animation_data.action.name = "Beat_" + set_name
    setattr(obj, path, keys[0][1])
    obj["beat"] = True
    return obj


def merge(name, parts, coll, parent=None, origin=(0, 0, 0)):
    """Pieces made one mesh, so a beat moves them as one, with its origin (the pivot) at `origin` in the parent's
    space. Parts are taken without their modifiers: build them unbevelled."""
    bm, materials = bmesh.new(), []
    for part in parts:
        matrix, up = part.matrix_basis.copy(), part.parent
        while up and up != parent:
            matrix, up = up.matrix_basis @ matrix, up.parent
        mesh = part.data.copy()
        mesh.transform(Matrix.Translation(-Vector(origin)) @ matrix)
        slots = []
        for mat in mesh.materials:
            if mat not in materials:
                materials.append(mat)
            slots.append(materials.index(mat))
        before = len(bm.faces)
        bm.from_mesh(mesh)
        bm.faces.ensure_lookup_table()
        for face in bm.faces[before:]:
            face.material_index = slots[face.material_index] if slots else 0
        bpy.data.meshes.remove(mesh)
        data = part.data
        bpy.data.objects.remove(part)
        if not data.users:
            bpy.data.meshes.remove(data)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for mat in materials:
        mesh.materials.append(mat)
    return place(name, mesh, None, coll, parent, origin)


def open_box(name, bottom, size, wall, mat, coll, parent=None):
    """A box without a lid, standing on `bottom` (its floor's centre): a tray, a parcel. Unbevelled pieces, so
    they can be merged."""
    (x, y, z), (w, d, h) = bottom, size
    up, tall = z + wall + (h - wall) / 2, h - wall  # the walls stand on the floor, so no two faces share a plane
    return [box(name + "Floor", (x, y, z + wall / 2), (w, d, wall), mat, coll, parent, 0),
            box(name + "Wall", (x, y - d / 2 + wall / 2, up), (w, wall, tall), mat, coll, parent, 0),
            box(name + "Wall", (x, y + d / 2 - wall / 2, up), (w, wall, tall), mat, coll, parent, 0),
            box(name + "Wall", (x - w / 2 + wall / 2, y, up), (wall, d - 2 * wall, tall), mat, coll, parent, 0),
            box(name + "Wall", (x + w / 2 - wall / 2, y, up), (wall, d - 2 * wall, tall), mat, coll, parent, 0)]
