"""The players' street: one asphalt ribbon through the fields, laid on the ground.

The prototype's road is a flat strip from field to field, each overlapping the next: fine for gravel, but a painted
line needs one surface that knows where its middle is. So the street is laid anew through the fields. Its UV map is
(metres from the middle, dashes passed): the shader paints the edge lines by the first and the centre dashes by the
second. `lw_marks` is 0 on whatever lies inside another street, so the mouth of a fork stays bare asphalt.
"""
import math

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

from lw_scene import up

WIDTH = .82  # the prototype's gravel was .78: room for an edge line outside the discs. The prototype keeps trees and rocks
# .43 off the straight line from field to field; the curve leaves that line by up to 11 cm, so qa_board.py counts what stands in it
LIFT = .014  # over the ground (the prototype's road: .008). The road's last stretch climbs 13 % round a tight bend:
# on that twisted ledge the middle of a piece lies up to 9 mm lower than its corners, and qa_board.py wants 3 mm of air
PIECE = .09  # about the length of one piece of the ribbon (the curve is cut by its parameter, not by its length)
RUN_OUT = .31  # past a dead end's last field, as far as the prototype's strips ran
MOUTH = .6  # of a branch from where it leaves another street: so near, the two are one surface and nothing is taken off
DOWN = Vector((0, 0, -1))


def world_tree(objects):
    """One BVH over the given mesh objects, in world space."""
    points, faces = [], []
    for obj in objects:
        mesh, start = obj.data, len(points)
        co = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
        mesh.vertices.foreach_get("co", co)
        matrix = np.array(obj.matrix_world)
        world = co.reshape(-1, 3) @ matrix[:3, :3].T + matrix[:3, 3]
        points.extend(map(tuple, world.tolist()))
        faces.extend([start + v for v in polygon.vertices] for polygon in mesh.polygons)
    return BVHTree.FromPolygons(points, faces)


def _middle(fields, typical, dead_ends):
    """The street's middle as a smooth curve through the fields: [(point, dashes passed, metres from the start)].
    A stretch between two fields holds one dash; a long one (a short branch's fields lie further apart) as many as fit."""
    ends, points, passed = [fields[0]] + fields + [fields[-1]], [], 0.0
    for i in range(len(fields) - 1):
        a, b, c, d = ends[i:i + 4]
        dashes, pieces = max(1, round((c - b).length / typical)), max(2, math.ceil((c - b).length / PIECE))
        for k in range(pieces):
            t = k / pieces  # Catmull-Rom from b to c
            point = .5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)
            points.append((point, passed + t * dashes))
        passed += dashes
    points.append((fields[-1], passed))
    # A dead end runs straight on past its field, a stretch of its own whose dash hides under the disc. Straight, not a
    # knot of the curve: so short a last stretch made the curve overshoot and, after a long one, fold over itself.
    if dead_ends[0]:
        out = (fields[0] - fields[1]).normalized() * RUN_OUT
        points = [(fields[0] + out * (1 - k / 4), k / 4 - 1) for k in range(4)] + points
    if dead_ends[1]:
        out = (fields[-1] - fields[-2]).normalized() * RUN_OUT
        points += [(fields[-1] + out * (k / 4), passed + k / 4) for k in range(1, 5)]
    line, metres = [], 0.0
    for point, dashes in points:
        metres += (point - line[-1][0]).length if line else 0.0
        line.append((point, dashes, metres))
    return line


def lay(streets, ground):
    """The street as one mesh object named `road`. `streets` are centre lines of field positions in the prototype's
    coordinates: the main way first, then each branch from the field it leaves at to the field it comes back at."""
    tree = world_tree(ground)
    lines = [[up(point) for point in line] for line in streets]
    typical = float(np.median([(b - a).length for a, b in zip(lines[0], lines[0][1:])]))
    middles, others = [], []
    for index, line in enumerate(lines):
        joined = [index > 0 and any((end - field).length < .01 for field in lines[0]) for end in (line[0], line[-1])]
        middle = _middle(line, typical, [not j for j in joined])
        length = middle[-1][2]
        seen = [point for point, _, metres in middle
                if not (joined[0] and metres < MOUTH) and not (joined[1] and metres > length - MOUTH)]
        kd = KDTree(len(seen))
        for i, point in enumerate(seen):
            kd.insert(point, i)
        kd.balance()
        middles.append(middle)
        others.append(kd)
    verts, faces, uvs, marks = [], [], [], []
    for index, middle in enumerate(middles):
        start = len(verts)
        lift = LIFT + .001 * bool(index)  # a branch lies a millimetre over the main way where the two overlap
        for k, (point, passed, _) in enumerate(middle):
            ahead = middle[min(k + 1, len(middle) - 1)][0] - middle[max(k - 1, 0)][0]
            side = Vector((-ahead.y, ahead.x, 0)).normalized() * (WIDTH / 2)
            for across in (-1, 0, 1):
                at = point + side * across
                hit = tree.ray_cast(at + Vector((0, 0, .6)), DOWN, 1.5)[0]
                verts.append((at.x, at.y, (hit.z if hit else point.z) + lift))
                uvs.append((across * WIDTH / 2, passed))
                apart = min((kd.find(at)[2] for j, kd in enumerate(others) if j != index), default=9.0)
                marks.append(min(1.0, max(0.0, (apart - WIDTH / 2 - .03) / .1)))  # paint only clear of the other street
        for k in range(len(middle) - 1):
            row = start + 3 * k
            faces += [(row, row + 3, row + 4, row + 1), (row + 1, row + 4, row + 5, row + 2)]
    mesh = bpy.data.meshes.new("road")
    mesh.from_pydata(verts, [], faces)
    layer = mesh.uv_layers.new(name="UVMap")
    for loop in mesh.loops:
        layer.data[loop.index].uv = uvs[loop.vertex_index]
    mesh.attributes.new("lw_marks", "FLOAT", "POINT").data.foreach_set("value", marks)
    return bpy.data.objects.new("road", mesh)
