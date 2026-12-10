"""Pipework and turned shapes for the Kopfnuss sets. Pipes are plumbed like real ones: a port, a flange, a
straight run, a round elbow, a place to go; they bend only in the picture plane of the stage camera."""
import math

from mathutils import Vector

from kn_common import ball, cylinder, place, pydata, tube


def lathe(name, profile, mat, coll, parent=None, segments=96, tex=1.0):
    """Turn an (r, z) profile round the z axis."""
    verts = [(r * math.cos(math.tau * i / segments), r * math.sin(math.tau * i / segments), z)
             for r, z in profile for i in range(segments)]
    faces = [(j * segments + i, j * segments + (i + 1) % segments, (j + 1) * segments + (i + 1) % segments,
              (j + 1) * segments + i) for j in range(len(profile) - 1) for i in range(segments)]
    return place(name, pydata(name, verts, faces), mat, coll, parent, smooth=True, tex=tex)


def route(points, bend):
    """A pipe's centre line: straight runs joined by round elbows of radius `bend`."""
    points = [Vector(p) for p in points]
    line = [points[0]]
    for a, b, c in zip(points, points[1:], points[2:]):
        u, v = (a - b).normalized(), (c - b).normalized()
        half = u.angle(v) / 2
        reach = bend / math.tan(half)
        centre = b + (u + v).normalized() * (bend / math.sin(half))
        start, end = b + u * reach - centre, b + v * reach - centre
        line += [centre + start.slerp(end, k / 14) * bend for k in range(15)]  # slerp hands back a unit vector
    line.append(points[-1])
    return line


def along(line, share):
    """The point and direction `share` (0..1) of the way along a centre line."""
    lengths = [0.0]
    for a, b in zip(line, line[1:]):
        lengths.append(lengths[-1] + (b - a).length)
    want = lengths[-1] * share
    for i in range(1, len(line)):
        if lengths[i] >= want:
            step = lengths[i] - lengths[i - 1]
            return line[i - 1].lerp(line[i], (want - lengths[i - 1]) / step if step else 0), (line[i] - line[i - 1]).normalized()
    return line[-1], (line[-1] - line[-2]).normalized()


def flange(at, direction, radius, M, coll, parent=None, depth=.3, bolts=12):
    """A bolted joint round a pipe."""
    turn = Vector(direction).to_track_quat("Z", "Y")
    cylinder("PipeFlange", at, radius * 1.22, depth, M["brass"], coll, parent, 40).rotation_euler = turn.to_euler()
    side, up = turn @ Vector((1, 0, 0)), turn @ Vector((0, 1, 0))
    for k in range(bolts):
        a = math.tau * k / bolts
        for face in (-1, 1):
            spot = Vector(at) + (side * math.cos(a) + up * math.sin(a)) * radius * 1.1 + Vector(direction) * face * depth * .5
            ball("PipeBolt", spot, (.075,) * 3, M["copper"], coll, parent, segments=10)


def pipe(name, points, radius, mat, coll, parent=None, bend=1.0, sides=36, tex=1.0):
    line = route(points, bend) if len(points) > 2 else [Vector(p) for p in points]
    tube(name, line, radius, mat, coll, parent, sides=sides, tex=tex)
    return line


def hoop_x(name, at, radius, thick, mat, coll, parent=None):
    """A ring standing across the x axis: the rim of a side port."""
    points = [(at[0], at[1] + math.cos(a) * radius, at[2] + math.sin(a) * radius)
              for a in (math.tau * k / 48 for k in range(48))]
    return tube(name, points, thick, mat, coll, parent, closed=True)
