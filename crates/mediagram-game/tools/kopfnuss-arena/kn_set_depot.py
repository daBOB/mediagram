"""Preisfrage's stage in the studio arena: a roller conveyor runs across the riser out of the dark, and on it
stands one giant opened parcel with light coming out of it: the article to be priced."""
import math

from mathutils import Vector

import kn_studio
from kn_common import box, cylinder
from kn_beat import beat, merge
from kn_dressing import open_box
from kn_lighting import light

WORLD = kn_studio.WORLD
BELT_Z = 1.6                                           # the top of the rollers
PARCEL = kn_studio.RISER + Vector((0, 0, BELT_Z - .5))  # where the parcel stops, its floor on the rollers
W, D, H = 4.6, 3.2, 2.8


def _belt(root, geo, M):
    y = kn_studio.RISER.y
    for side in (-1, 1):
        box("BeltRail", (0, y + side * 1.95, BELT_Z - .2), (30, .24, .6), M["steel"], geo, root, .03, tex=.5)
    for k in range(-24, 25):
        roller = cylinder("BeltRoller", (k * .62, y, BELT_Z - .22), .22, 3.7, M["steel"], geo, root, 16, tex=.4)
        roller.rotation_euler.x = math.pi / 2
    for x in (-13, -9, -4, 4, 9, 13):  # the middle legs stand on the riser, the others on the floor
        low = .5 if abs(x) < 5 else 0
        for side in (-1, 1):
            box("BeltLeg", (x, y + side * 1.95, (low + BELT_Z - .5) / 2), (.3, .3, BELT_Z - .5 - low), M["steel"], geo, root, 0, tex=.3)


def _parcel(root, geo, M):
    """The opened parcel, unbevelled so it rides as one piece: four flaps folded out, tape and a label."""
    parts = open_box("OpenParcel", PARCEL, (W, D, H), .1, M["cardboard"], geo, root)
    for (dx, dy), lean, size in (((0, -D / 2), (.6, 0), (W, .06, 1.5)), ((0, D / 2), (-.6, 0), (W, .06, 1.5)),
                                 ((-W / 2, 0), (0, -.6), (.06, D, 1.3)), ((W / 2, 0), (0, .6), (.06, D, 1.3))):
        flap = box("ParcelFlap", PARCEL + Vector((dx + math.sin(lean[1]) * size[2] / 2, dy - math.sin(lean[0]) * size[2] / 2,
                                                  H + math.cos(lean[0] or lean[1]) * size[2] / 2)), size, M["cardboard"], geo, root, 0)
        flap.rotation_euler = (lean[0], lean[1], 0)
        parts.append(flap)
    parts += [box("ParcelTape", PARCEL + Vector((0, -D / 2 - .009, H / 2)), (.5, .02, H), M["tape"], geo, root, 0),
              box("ParcelLabel", PARCEL + Vector((1.25, -D / 2 - .009, 1.5)), (1.3, .02, .9), M["pastePaper"], geo, root, 0)]
    parcel = merge("DepotBeatParcel", parts, geo, root, PARCEL)
    # the beat: the parcel rides off to the right, and the next one rides in from the left
    off = Vector((17, 0, 0))  # out of the picture on either side; it changes sides shrunk to nothing
    beat("Depot", parcel, "location", [(0, PARCEL), (13 / 30, PARCEL + off), (16 / 30, PARCEL - off), (42 / 30, PARCEL)],
         scale=[(0, (1, 1, 1)), (13 / 30, (1, 1, 1)), (14 / 30, (.001,) * 3), (16 / 30, (.001,) * 3), (17 / 30, (1, 1, 1)),
                (42 / 30, (1, 1, 1))])


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Depot", root, geo, lights, M, "ringAmber", radius=5.6)
    _belt(root, geo, M)
    _parcel(root, geo, M)
    kn_studio.rim("Depot", lights, "#ffb030")
    # what is in the parcel lights its flaps from inside
    light("LGT_Depot_Inside", lights, PARCEL + Vector((0, 0, .4)), "#ffd9a0", 900, 2.0, PARCEL + Vector((0, 0, 4)))
