"""The showmaster: a floating walnut whose lower shell is the talking jaw.

Exported on its own and lit by the TV at runtime, because it moves between the stages. The shell's lumps
and creases come from one height field (kn_host_skin); it is thick where it is cut open, with a mouth inside.
The TV turns `WalnutJaw` about its X axis to make it talk; the hinge is the back of the mouth line.
"""
import math
import os

import bmesh
from mathutils import Vector

from kn_common import empty, place, pydata
from kn_materials import CACHE, Shader, flat
import kn_host_face
import kn_host_skin as skin

RX, RY, RZ_UP, RZ_LOW = 1.05, .9, 1.18, 1.0
AMP = .16   # how far the lobes stand out of the creases, as a share of the radius
WALL = .09  # the shell's thickness where it is cut open
LON, LAT, BOWL = 144, 48, 7
MOUTH_Z, DEPTH = -.1, .32  # the mouth's middle height, and how deep palate and floor are hollowed


def cut(a):
    """Height of the mouth line on the unit sphere at azimuth `a` (0 = front): a grin, lowest in the middle."""
    return -.05 - .15 * max(math.cos(a), 0.0) ** 1.5


def unit(a, theta):
    s = math.sin(theta)
    return Vector((s * math.sin(a), -s * math.cos(a), math.cos(theta)))


def shaped(u, r=1.0):
    """The walnut's proportions: wider than deep, the upper half taller than the lower."""
    return Vector((RX * u.x * r, RY * u.y * r, (RZ_UP if u.z > 0 else RZ_LOW) * u.z * r))


def rim(a, r=1.0):
    """The mouth line's point at azimuth `a`, on a shell `r` times the size (below 1: inside the wall)."""
    return shaped(unit(a, math.acos(cut(a))), r)


def surface(soft, a, theta, level=None):
    """A point of the shell's outside. `level` replaces the height field there (1 = on top of the lobes)."""
    u = unit(a, theta)
    height = skin.sample(soft, a, theta) if level is None else level
    lip = math.exp(-((u.z - cut(a)) / .09) ** 2)  # along the mouth the lumps flatten into a lip: a clean edge
    seam = .035 * math.exp(-(u.x / .07) ** 2)  # the ridge a walnut carries over its top, front and back
    return shaped(u, 1 + AMP * (height - .45) * (1 - .75 * lip) + .05 * lip + seam)


def _half(name, upper, soft, mats, coll, parent):
    """One half of the nut as a solid: the lobed outside, the cut face, and the hollow of the mouth."""
    angle = lambda i: -math.pi + math.tau * (i % LON) / LON
    pole = 0.0 if upper else math.pi
    lat = lambda i, j: pole + (math.acos(cut(angle(i))) - pole) * j / LAT
    ring = lambda j, i: 1 + (j - 1) * LON + i % LON
    uv = lambda i, j: (i / LON, 1 - lat(i, j) / math.pi)
    verts, faces, uvs = [surface(soft, 0.0, pole)], [], []
    for j in range(1, LAT + 1):
        verts += [surface(soft, angle(i), lat(i, j)) for i in range(LON)]
    for i in range(LON):
        faces.append((0, ring(1, i), ring(1, i + 1)))
        uvs += [((i + .5) / LON, 1 - pole / math.pi), uv(i, 1), uv(i + 1, 1)]
        for j in range(1, LAT):
            faces.append((ring(j, i), ring(j + 1, i), ring(j + 1, i + 1), ring(j, i + 1)))
            uvs += [uv(i, j), uv(i, j + 1), uv(i + 1, j + 1), uv(i + 1, j)]
    slots = [0] * len(faces)

    inner = len(verts)  # the cut face runs from the outside in to this ring
    verts += [rim(angle(i), 1 - WALL) for i in range(LON)]
    faces += [(ring(LAT, i), inner + i, inner + (i + 1) % LON, ring(LAT, i + 1)) for i in range(LON)]
    slots += [1] * LON
    sign, last = (1 if upper else -1), inner
    for k in range(1, BOWL):
        t, start = k / BOWL, len(verts)
        for i in range(LON):
            p = verts[inner + i]
            # steep at the wall, flat in the middle: a deep mouth from the front, with a floor for the tongue
            verts.append(Vector((p.x * (1 - t), p.y * (1 - t), p.z + (MOUTH_Z - p.z) * t + sign * DEPTH * (1 - (1 - t) ** 4))))
        faces += [(last + i, start + i, start + (i + 1) % LON, last + (i + 1) % LON) for i in range(LON)]
        last = start
    verts.append(Vector((0, 0, MOUTH_Z + sign * DEPTH)))
    faces += [(last + i, len(verts) - 1, last + (i + 1) % LON) for i in range(LON)]
    plain = len(slots)  # cut face and hollow carry plain colours; their UVs are the view from above
    slots += [2] * (len(faces) - plain)
    uvs += [(.5 + verts[v].x / 2.4, .5 + verts[v].y / 2.4) for face in faces[plain - LON:] for v in face]

    mesh = pydata(name, verts, faces)
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", [c for pair in uvs for c in pair])
    mesh.polygons.foreach_set("material_index", slots)
    kn_host_face.solid(mesh)
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    # smooth all over, hard only round the cut: an angle test would also crease the furrows
    edges = (set(ring(LAT, i) for i in range(LON)), set(range(inner, inner + LON)))
    sharp = mesh.attributes.new("sharp_edge", "BOOLEAN", "EDGE")
    sharp.data.foreach_set("value", [any(e.vertices[0] in r and e.vertices[1] in r for r in edges) for e in mesh.edges])
    obj = place(name, mesh, mats[0], coll, parent)
    for mat in mats[1:]:
        mesh.materials.append(mat)
    return obj


def _shell_material(images):
    s = Shader("WalnutShell")

    def picture(key):
        node = s.node("ShaderNodeTexImage")
        node.image = images[key]
        return node.outputs["Color"]

    s.link(picture("colour"), "Base Color")
    split = s.node("ShaderNodeSeparateColor")  # glTF reads roughness from the green channel
    s.link(picture("rough"), split.inputs["Color"])
    s.link(split.outputs["Green"], "Roughness")
    bumps = s.node("ShaderNodeNormalMap")
    s.link(picture("normal"), bumps.inputs["Color"])
    s.link(bumps.outputs["Normal"], "Normal")
    return s.mat


def build(coll):
    soft, images = skin.make(os.path.join(CACHE, "host"), AMP)
    mats = (_shell_material(images), flat("HostShellCut", "#e2bc8a", Roughness=.7), flat("HostMouth", "#4b0f1f", Roughness=.55))
    root = empty("Showmaster", coll)
    root["role"] = "walnut-host"
    back = rim(math.pi)
    pivot = Vector((0, back.y - .03, back.z))
    _half("WalnutUpperShell", True, soft, mats, coll, root)
    jaw = empty("WalnutJaw", coll, root, at=pivot)
    _half("WalnutLowerShell", False, soft, mats, coll, jaw).location = -pivot
    kn_host_face.build(coll, root, jaw, pivot, lambda a, theta, level=None: surface(soft, a, theta, level),
                       MOUTH_Z - DEPTH)
    return root
