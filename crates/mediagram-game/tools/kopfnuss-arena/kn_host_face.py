"""The walnut host's face and dress: googly eyes, brows, tongue and the bow tie."""
import math

import bmesh
from mathutils import Vector

from kn_common import ball, place, pydata
from kn_materials import flat

EYE = .34  # eyeball radius; the eye is drawn a little taller than wide
TALL = 1.15
UP = Vector((0, 0, 1))


def solid(mesh):
    """Join doubled points and turn every face of a closed mesh outward."""
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bm.calc_volume(signed=True) < 0:  # thin, folded shapes can come out of the recalculation inside out
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()
    return mesh


def _eye(side, shell, M, coll, root, pupil=.36, segs=40):
    """A googly eye as one ball: the pupil is a band of the same surface as the white, so nothing lies on top of
    anything and nothing can flicker."""
    centre = shell(side * .47, 1.06, .7) * .8  # from the shell's mean height, so both eyes sit level
    gaze = (Vector((side * .1, -9, 1.2)) - centre).normalized()  # a little up, to where the stage cameras stand
    across = gaze.orthogonal().normalized()
    other = gaze.cross(across)
    angles = [pupil * k / 4 for k in range(1, 5)] + [pupil + (math.pi - pupil) * k / 13 for k in range(1, 13)]
    verts = [gaze * EYE]
    for b in angles:
        verts += [(gaze * math.cos(b) + (across * math.cos(math.tau * s / segs) + other * math.sin(math.tau * s / segs))
                   * math.sin(b)) * EYE for s in range(segs)]
    verts.append(-gaze * EYE)
    faces, slots = [], []
    last = 1 + (len(angles) - 1) * segs
    for s in range(segs):
        n = (s + 1) % segs
        faces.append((0, 1 + s, 1 + n))
        slots.append(0)
        for k in range(len(angles) - 1):
            a = 1 + k * segs
            faces.append((a + s, a + segs + s, a + segs + n, a + n))
            slots.append(0 if k < 3 else 1)  # the first four rings are the pupil
        faces.append((len(verts) - 1, last + n, last + s))
        slots.append(1)
    for v in verts:
        v.z *= TALL
    mesh = pydata("EyeWhite", verts, faces)
    mesh.polygons.foreach_set("material_index", slots)
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    place("EyeWhite", mesh, M["pupil"], coll, root, centre)
    mesh.materials.append(M["white"])
    up = (UP - gaze * UP.dot(gaze)).normalized()
    shine = (gaze + up * .2 - Vector((.12, 0, 0))).normalized() * EYE * .97
    ball("EyeGlint", centre + Vector((shine.x, shine.y, shine.z * TALL)), (EYE * .11,) * 3, M["glint"], coll, root, segments=12)
    return centre, gaze


def _brow(centre, gaze, side, mat, coll, root, steps=12, sides=12):
    """A soft brow resting on top of the eye: heavy at the nose, running out to a point at the temple. On the
    shell it would sit on the crown of the head, because the eyes are tall and the forehead leans back."""
    up = (UP - gaze * UP.dot(gaze)).normalized()
    outer = up.cross(gaze) * side
    path = []
    for k in range(steps + 1):
        s = k / steps
        r = (.085 - .045 * s) * math.sin(math.pi * (.05 + .9 * s)) ** .45
        round_eye = -.7 + 1.55 * s  # from the nose side over the top to the temple
        d = gaze * math.cos(1.35) + (up * math.cos(round_eye) + outer * math.sin(round_eye)) * math.sin(1.35)
        path.append((centre + Vector((d.x, d.y, d.z * TALL)) * EYE + d * r * .45, d, r))
    verts, faces = [], []
    for i, (p, out, r) in enumerate(path):
        along = (path[min(i + 1, steps)][0] - path[max(i - 1, 0)][0]).normalized()
        out = (out - along * out.dot(along)).normalized()
        across = along.cross(out)
        for j in range(sides):
            g = math.tau * j / sides
            verts.append(p + out * (r * .5 * math.cos(g)) + across * (math.sin(g) * r * 1.15))
    for i in range(steps):
        for j in range(sides):
            n = (j + 1) % sides
            faces.append((i * sides + j, i * sides + n, (i + 1) * sides + n, (i + 1) * sides + j))
    for end, ring in ((0, 0), (steps, steps * sides)):
        p, _, r = path[end]
        verts.append(p + (p - path[1 if end == 0 else steps - 1][0]).normalized() * r * .8)
        faces += [(ring + j, ring + (j + 1) % sides, len(verts) - 1) for j in range(sides)]
    return place("ExpressiveBrow", solid(pydata("ExpressiveBrow", verts, faces)), mat, coll, root, smooth=True)


def _tie(at, M, coll, jaw, pivot):
    """A bow tie under the chin. It hangs on the jaw, so it moves when he talks instead of being run through."""
    along, across = 14, 12
    for side in (-1, 1):
        verts, faces = [], []
        for face in (-1, 1):
            base = len(verts)
            for i in range(along + 1):
                t = i / along
                half = .065 + .15 * (t * (2 - t)) ** .9
                thick = .1 * math.sin(math.pi * (.14 + .86 * t)) ** .6
                for j in range(across + 1):
                    s = -1 + 2 * j / across
                    fold = 1 + .28 * math.cos(3 * math.pi * s) * (1 - t) ** 1.5  # gathered into pleats at the knot
                    verts.append(Vector((side * (.04 + .5 * t * (1 - .13 * s * s)),
                                         face * thick * math.sqrt(max(1 - s * s, 0)) * fold + .16 * t * t, s * half)))
            for i in range(along):
                for j in range(across):
                    a = base + i * (across + 1) + j
                    faces.append((a, a + 1, a + across + 2, a + across + 1))
        back = (along + 1) * (across + 1)
        faces += [(j, j + 1, back + j + 1, back + j) for j in range(across)]  # closed inside the knot
        wing = place("BowTieWing", solid(pydata("BowTieWing", verts, faces)), M["tie"], coll, jaw, at - pivot, smooth=True)
        wing.rotation_euler = (math.radians(-12), 0, side * math.radians(-7))
    ball("BowTieKnot", at - pivot, (.09, .1, .1), M["tie"], coll, jaw, segments=20)


def build(coll, root, jaw, pivot, shell, floor):
    """`shell(a, theta, level=None)` is a point of the shell (level 1: on top of the lobes), `floor` the height of
    the mouth's floor."""
    M = dict(white=flat("HostEye", "#fbf9f2", Roughness=.1), pupil=flat("HostPupil", "#0b0b10", Roughness=.12),
             glint=flat("HostGlint", "#ffffff", Roughness=.2, Emission_Color=(1, 1, 1, 1), Emission_Strength=1.0),
             brow=flat("HostBrow", "#3a2010", Roughness=.75), tongue=flat("HostTongue", "#e35f80", Roughness=.42),
             tie=flat("HostTie", "#f0508f", Roughness=.4))
    for side in (-1, 1):
        _brow(*_eye(side, shell, M, coll, root), side, M["brow"], coll, root)
    tongue = ball("Tongue", Vector((0, -.2, floor + .09)) - pivot, (.44, .46, .1), M["tongue"], coll, jaw, segments=28)
    tongue.rotation_euler.x = math.radians(7)  # the tip a little raised
    chin = shell(0.0, 2.5)
    _tie(chin + chin.normalized() * .07, M, coll, jaw, pivot)
