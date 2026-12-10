"""Eulenspiegel's stage in the studio arena: one giant funhouse mirror in a gold frame, its glass bent in waves,
and an owl sitting on top of it: Eulenspiegel's owl and his mirror."""
import math

from mathutils import Matrix, Vector

import kn_studio
from kn_common import ball, box, cylinder, place, pydata
from kn_beat import beat, merge
from kn_dressing import moulding

WORLD = kn_studio.WORLD
WIDTH, HEIGHT, LIFT = 3.4, 4.6, .7  # the mirror's glass, and how high it stands off the riser
FOOT = kn_studio.RISER + Vector((0, .2, 0))
OWL = FOOT + Vector((0, 0, LIFT + HEIGHT + .4))  # on the frame's top, before the mirror is tipped
TIP = .2  # tipped towards the house: a mirror facing the dark shows only the dark; this one shows the lit floor


def _glass(M, geo, root):
    """The glass as a grid bent in waves (+ is away from the house), centred on its own origin."""
    cols, rows = 20, 32
    verts = [((i / cols - .5) * WIDTH, .08 * math.sin(3 * math.pi * (j / rows * 2 - 1)) * (1 - (i / cols * 2 - 1) ** 2),
              (j / rows - .5) * HEIGHT) for j in range(rows + 1) for i in range(cols + 1)]
    faces = [(j * (cols + 1) + i, j * (cols + 1) + i + 1, (j + 1) * (cols + 1) + i + 1, (j + 1) * (cols + 1) + i)
             for j in range(rows) for i in range(cols)]
    return place("MirrorGlass", pydata("MirrorGlass", verts, faces), M["mirror"], geo, root, smooth=True)


def _mirror(root, geo, M):
    """The standing mirror as one piece, so it can wobble on its feet."""
    centre = Vector((0, 0, LIFT + HEIGHT / 2))
    parts = [_glass(M, geo, root), moulding("MirrorFrame", (0, 0, 0), WIDTH + .4, HEIGHT + .4, M["frameGold"], geo, root, .4),
             box("MirrorBack", (0, .24, 0), (WIDTH + .3, .1, HEIGHT + .3), M["walnutDark"], geo, root, 0)]
    for side in (-1, 1):
        parts += [ball("MirrorFoot", (side * (WIDTH / 2 + .2), 0, -HEIGHT / 2 - LIFT + .3), (.3, .45, .3), M["frameGold"], geo, root, segments=16),
                  box("MirrorLeg", (side * (WIDTH / 2 + .2), 0, -HEIGHT / 2 - LIFT / 2 + .2), (.2, .2, LIFT), M["frameGold"], geo, root, 0),
                  ball("MirrorKnob", (side * (WIDTH / 2 + .2), 0, HEIGHT / 2 + .45), (.22, .22, .22), M["frameGold"], geo, root, segments=16)]
    for part in parts:
        part.location = Vector(part.location) + centre + FOOT
    stand = merge("MirrorsBeatStand", parts + _owl(geo, root, M), geo, root, FOOT)  # the owl rides the wobble
    stand.rotation_euler.x = TIP
    # the beat: the mirror wobbles on its feet and settles
    beat("Mirrors", stand, "rotation_euler", [(0, (TIP, 0, 0)), (.25, (TIP, .05, 0)), (.55, (TIP, -.04, 0)), (.85, (TIP, .02, 0)),
                                              (1.1, (TIP, 0, 0))])


def _owl(geo, root, M, size=1.3):
    """Eulenspiegel's owl on the frame, `size` times the size its parts are written at."""
    def at(x, y, z):
        return OWL + Vector((x, y, z)) * size
    parts = [ball("OwlBody", at(0, 0, .52), (.42, .36, .55), M["owlFeather"], geo, root),
             ball("OwlBelly", at(0, -.22, .45), (.3, .16, .4), M["owlBelly"], geo, root),
             ball("OwlHead", at(0, -.02, 1.22), (.38, .33, .33), M["owlFeather"], geo, root)]
    for side in (-1, 1):
        parts += [ball("OwlEye", at(side * .15, -.3, 1.27), (.14, .05, .14), M["ivory"], geo, root, segments=16),
                  ball("OwlPupil", at(side * .15, -.35, 1.27), (.075, .03, .075), M["owlEye"], geo, root, segments=12),
                  ball("OwlFoot", at(side * .14, -.18, .04), (.09, .12, .05), M["signYellow"], geo, root, segments=10),
                  ball("OwlWing", at(side * .4, .02, .55), (.14, .26, .42), M["owlFeather"], geo, root, segments=12)]
        tuft = cylinder("OwlTuft", at(side * .24, 0, 1.6), .09, .3, M["owlFeather"], geo, root, 10, .02)
        tuft.rotation_euler.y = side * .4
        parts.append(tuft)
    beak = cylinder("OwlBeak", at(0, -.38, 1.14), .06, .16, M["signYellow"], geo, root, 10, .01)
    beak.rotation_euler.x = math.pi / 2 + .5
    for part in parts + [beak]:
        part.data.transform(Matrix.Scale(size, 4))  # grown in the mesh itself: a piece keeps a scale of 1
    return parts + [beak]


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Mirrors", root, geo, lights, M, "ringPink", radius=5.2)
    _mirror(root, geo, M)
    # soft glows over the stage and out in the house that only shiny things see: a mirror facing the dark shows only
    # the dark; with these the glass shows a silver sheen wherever it looks
    for sheen in (cylinder("MirrorSheen", (0, 0, 14), 13, .1, M["mirrorSheen"], lights, None, 48),
                  box("MirrorSheenHouse", (0, -46, 9), (80, .1, 34), M["mirrorSheen"], lights, None, 0)):
        sheen.visible_camera = sheen.visible_diffuse = False
    kn_studio.rim("Mirrors", lights, "#ff4e9a", 4200)
