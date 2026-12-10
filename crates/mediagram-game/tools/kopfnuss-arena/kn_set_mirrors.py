"""The hall of mirrors (Eulenspiegel): five funhouse mirrors in gold frames on a big checkerboard floor, circus
stripes behind them, and an owl sitting on the middle frame: Eulenspiegel's owl and his mirror."""
import math

from mathutils import Matrix, Vector

from kn_common import ball, box, cylinder, place, pydata
from kn_dressing import beat, bulbs, merge, moulding, row, spots
from kn_lighting import light

WORLD = {"ambient": "#2a1830", "strength": .2, "reflections": .5}
WIDTH, HEIGHT, LIFT = 2.4, 4.4, .55  # a mirror's glass, and how high it stands off the floor
# how each glass bends (u across, v up, both -1..1; + is away from the camera): bowl, belly, waves, hourglass, wedge
SHAPES = (lambda u, v: .35 * (1 - u * u) * (1 - v * v), lambda u, v: -.32 * (1 - u * u) * (1 - v * v),
          lambda u, v: .18 * math.sin(3 * math.pi * v) * (1 - u * u), lambda u, v: .3 * math.cos(math.pi * u / 2) * (1 - v * v) * abs(v),
          lambda u, v: .25 * (1 - u * u) * (v + 1) / 2)
OWL = Vector((0, 6.6, LIFT + HEIGHT + .22))
SPOTS = row(-2.6, 0, 8, 1.75, .12)


def _glass(name, shape, M, geo, root):
    """The mirror's glass as a bent grid, centred on its own origin."""
    cols, rows = 16, 28
    verts = [((i / cols - .5) * WIDTH, shape(i / cols * 2 - 1, j / rows * 2 - 1), (j / rows - .5) * HEIGHT)
             for j in range(rows + 1) for i in range(cols + 1)]
    faces = [(j * (cols + 1) + i, j * (cols + 1) + i + 1, (j + 1) * (cols + 1) + i + 1, (j + 1) * (cols + 1) + i)
             for j in range(rows) for i in range(cols)]
    return place(name, pydata(name, verts, faces), M["mirror"], geo, root, smooth=True)


def _mirror(i, geo, root, M):
    """One standing mirror: its glass, a gold frame, a crest and two feet. Returns its pieces and its foot point."""
    x, y = (i - 2) * 3.6, 6.6 - .45 * (i - 2) ** 2
    turn = -x / 14  # each one looks a little towards the middle
    centre = Vector((0, 0, LIFT + HEIGHT / 2))
    parts = [_glass("MirrorGlass", SHAPES[i], M, geo, root),
             moulding("MirrorFrame", (0, 0, 0), WIDTH + .22, HEIGHT + .22, M["gold"], geo, root, .22),
             ball("MirrorCrest", (0, 0, HEIGHT / 2 + .32), (.24, .12, .24), M["gold"], geo, root, segments=16)]
    for side in (-1, 1):
        parts.append(ball("MirrorFoot", (side * (WIDTH / 2 - .1), 0, -HEIGHT / 2 - LIFT + .2), (.16, .2, .2), M["gold"], geo, root, segments=12))
        parts.append(box("MirrorLeg", (side * (WIDTH / 2 - .1), 0, -HEIGHT / 2 - LIFT / 2 + .2), (.12, .12, LIFT), M["gold"], geo, root, 0))
    for part in parts:
        part.location = Vector(part.location) + centre
    mirror = merge(f"MirrorStand_{i}", parts, geo, root, (0, 0, 0))
    mirror.location, mirror.rotation_euler.z = (x, y, 0), turn
    return mirror


def _owl(geo, root, M, size=1.35):
    """Eulenspiegel's owl on the middle frame, `size` times the size its parts are written at."""
    def at(x, y, z):
        return OWL + Vector((x, y, z)) * size
    parts = [ball("OwlBody", at(0, 0, .52), (.42, .36, .55), M["owlFeather"], geo, root),
             ball("OwlBelly", at(0, -.22, .45), (.3, .16, .4), M["owlBelly"], geo, root),
             ball("OwlHead", at(0, -.02, 1.22), (.38, .33, .33), M["owlFeather"], geo, root)]
    for side in (-1, 1):
        parts += [ball("OwlEye", at(side * .15, -.3, 1.27), (.14, .05, .14), M["ivory"], geo, root, segments=16),
                  ball("OwlPupil", at(side * .15, -.35, 1.27), (.075, .03, .075), M["owlEye"], geo, root, segments=12),
                  ball("OwlFoot", at(side * .14, -.18, .04), (.09, .12, .05), M["signYellow"], geo, root, segments=10)]
        tuft = cylinder("OwlTuft", at(side * .24, 0, 1.6), .09, .3, M["owlFeather"], geo, root, 10, .02)
        tuft.rotation_euler.y = side * .4
        parts.append(tuft)
    beak = cylinder("OwlBeak", at(0, -.38, 1.14), .06, .16, M["signYellow"], geo, root, 10, .01)
    beak.rotation_euler.x = math.pi / 2 + .5
    for part in parts + [beak]:
        part.data.transform(Matrix.Scale(size, 4))  # grown in the mesh itself: a piece keeps a scale of 1


def build(root, geo, fxc, lights, M):
    box("CheckerFloor", (0, 1.5, -.1), (34, 22, .2), M["checkerFloor"], geo, root, 0, tex=.6)
    box("CircusWall", (0, 8.65, 5), (34, .3, 10), M["circusWall"], geo, root, 0, tex=.5)
    for side in (-1, 1):
        box("CircusSide", (side * 16.5, 1.5, 5), (.3, 22, 10), M["circusWall"], geo, root, 0, tex=.3)
    box("Pelmet", (0, 8.45, 9.55), (33.6, .2, .8), M["gold"], geo, root, .03, tex=.3)
    bulbs("PelmetBulbs", [(x * .8 - 16, 8.3, 9.25) for x in range(41)], .09, M["warmGlow"], geo, root, tex=.4)
    for i in range(5):
        stand = _mirror(i, geo, root, M)
        if i == 3:  # the beat: this one wobbles on its feet and settles
            stand.name = "MirrorsBeatStand"
            z = stand.rotation_euler.z
            beat("Mirrors", stand, "rotation_euler", [(0, (0, 0, z)), (.25, (0, .06, z)), (.55, (0, -.05, z)),
                                                      (.85, (0, .025, z)), (1.1, (0, 0, z))])
    _owl(geo, root, M)
    spots("Mirrors", SPOTS, geo, root)
    for i in range(5):
        x, y = (i - 2) * 3.6, 6.6 - .45 * (i - 2) ** 2
        light("LGT_Mirrors_Spot", lights, (x * .7, y - 9, 9), "#ffe6c8", 650, .4, (x, y, 2.6), "SPOT", 34)
    light("LGT_Mirrors_Key", lights, (-6, -18, 10), "#fff0e0", 3200, 12, (0, 1, 1.5))
    light("LGT_Mirrors_Pink", lights, (-14, 6, 7), "#ff5a9f", 1400, 4, (0, 0, 1.5))
    light("LGT_Mirrors_Blue", lights, (14, 6, 7), "#5aa8ff", 1400, 4, (0, 0, 1.5))
