"""Mesh building for the Grundstück town. A Builder gathers flat polygons per material into one mesh and gives
each a UV in metres (u level along the face, v up it), so a scan's courses run level on walls and roof slopes alike.

Frames are (origin, x, y, z) with x, y, z a right-handed set of unit vectors: a ground frame has z up, a facade
frame has x to the right along the wall, y up and z out towards whoever looks at it.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kn_common import from_bmesh, place

UP = Vector((0, 0, 1))
WORLD = (Vector((0, 0, 0)), Vector((1, 0, 0)), Vector((0, 1, 0)), UP)


def turned(origin, degrees=0.0):
    """A ground frame at `origin` (x, y on the ground, or x, y, z), turned anticlockwise about the vertical."""
    a = math.radians(degrees)
    return Vector(origin).to_3d(), Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0)), UP


def at(frame, x, y, z=0.0):
    o, ex, ey, ez = frame
    return o + ex * x + ey * y + ez * z


def facade(frame, x, y, z, right):
    """A wall's frame inside a ground frame, starting at the wall's bottom left as seen from outside. `right` is
    the wall's direction as the ground frame's (x, y)."""
    _, ex, ey, ez = frame
    r = (ex * right[0] + ey * right[1]).normalized()
    return at(frame, x, y, z), r, ez, r.cross(ez)


def sides(x0, y0, x1, y1):
    """The four walls of a box in a ground frame, each as (corner x, corner y, direction, length), walking
    anticlockwise from the south wall, so every wall faces outward."""
    return ((x0, y0, (1, 0), x1 - x0), (x1, y0, (0, 1), y1 - y0),
            (x1, y1, (-1, 0), x1 - x0), (x0, y1, (0, -1), y1 - y0))


class Builder:
    """Flat polygons gathered per material; `object` turns them into one mesh with metre UVs."""

    def __init__(self, name):
        self.name, self.verts, self.faces, self.slots, self.mats = name, [], [], [], []

    def poly(self, points, mat):
        """A flat polygon, anticlockwise as seen from the side it faces."""
        if mat not in self.mats:
            self.mats.append(mat)
        start = len(self.verts)
        self.verts += [Vector(p) for p in points]
        self.faces.append(tuple(range(start, start + len(points))))
        self.slots.append(self.mats.index(mat))

    def box(self, lo, hi, mat, frame=WORLD):
        """A box between two corners given in `frame`."""
        (x0, y0, z0), (x1, y1, z1) = lo, hi
        for quad in (((x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0)),
                     ((x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)),
                     ((x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)),
                     ((x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1)),
                     ((x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1)),
                     ((x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1))):
            self.poly([at(frame, *corner) for corner in quad], mat)

    def object(self, coll, parent=None):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata([tuple(v) for v in self.verts], [], self.faces)
        for mat in self.mats:
            mesh.materials.append(mat)
        mesh.polygons.foreach_set("material_index", self.slots)
        uvs = []
        for face in self.faces:
            points = [self.verts[i] for i in face]
            normal = (points[1] - points[0]).cross(points[-1] - points[0]).normalized()
            level = UP.cross(normal)
            level = level.normalized() if level.length > 1e-4 else Vector((1, 0, 0))  # a flat face: u is world x
            rise = normal.cross(level)
            uvs += [c for p in points for c in (p.dot(level), p.dot(rise))]
        mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", uvs)
        mesh.update()
        return place(self.name, mesh, None, coll, parent)


def turning(name, profile, mat, coll, origin=(0, 0, 0), segments=40):
    """A lathe shape: (radius, height) pairs turned about the vertical, closed top and bottom, smooth-shaded.
    Its UV is the default 0..1 wrap, so give it a flat or procedural material."""
    bm = bmesh.new()
    rings = [[bm.verts.new((r * math.cos(math.tau * i / segments), r * math.sin(math.tau * i / segments), z))
              for i in range(segments)] for r, z in profile]
    for low, high in zip(rings, rings[1:]):
        for i in range(segments):
            bm.faces.new((low[i], low[(i + 1) % segments], high[(i + 1) % segments], high[i]))
    bm.faces.new(rings[0][::-1])
    bm.faces.new(rings[-1])
    bmesh.ops.transform(bm, matrix=Matrix.Translation(origin), verts=bm.verts)
    return place(name, from_bmesh(name, bm), mat, coll, smooth=True)
