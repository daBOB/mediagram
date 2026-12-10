"""The parcel depot (Preisfrage): a corrugated hall under sodium lamps, racks of parcels, a roller door with daylight
under it, and a conveyor across the floor: the article to be priced rides in on it in its opened box."""
import math
import random

from mathutils import Vector

from kn_common import box, cylinder, tube
from kn_dressing import beat, merge, open_box, row, spots
from kn_lighting import light
from kn_set_pyramid import _label

WORLD = {"ambient": "#2a2f38", "strength": .2, "reflections": .3}
BELT_Y, BELT_Z = 1.2, 1.0          # the conveyor's middle and the top of its rollers
PARCEL = Vector((0, BELT_Y, BELT_Z))  # where the opened box stops, its floor on the rollers
LAMPS = (-11.0, -4.6, 4.6, 11.0)
SPOTS = row(-3.2, 0, 8, 1.75, .12)


def _hall(root, geo, M):
    box("DepotFloor", (0, 2, -.1), (44, 28, .2), M["concrete"], geo, root, 0, tex=.6)
    for x, z, w, h in ((-7.05, 6, 29.9, 12), (17.55, 6, 8.9, 12), (10.5, 7.8, 5.2, 8.4)):  # round the door's opening
        box("DepotWall", (x, 10.15, z), (w, .3, h), M["corrugated"], geo, root, 0, tex=.5 * w / 30)
    box("SideWall", (-18, 3, 6), (.3, 14, 12), M["corrugated"], geo, root, 0, tex=.3)
    box("WalkLine", (0, -.6, .005), (44, .16, .01), M["hazard"], geo, root, 0, tex=.3)
    box("SignPlate", (0, 9.95, 6.2), (6.4, .1, 1.3), M["signYellow"], geo, root, .03)
    _label("AnnahmeSign", "ANNAHME", (0, 9.88, 5.9), .75, M["ink"], geo, root)
    # the roller door on the right, half up, daylight under it
    box("DoorOutside", (10.5, 11.2, 2.4), (7, .1, 5), M["daySky"], geo, root, 0, tex=.3)
    for side in (-1, 1):
        box("DoorJamb", (10.5 + side * 2.8, 9.92, 3.5), (.3, .14, 7.0), M["signYellow"], geo, root, .03)
    for k in range(11):
        box("DoorSlat", (10.5, 10.0, 3.75 + k * .3), (5.0, .1, .28), M["steel"], geo, root, .02, tex=.5)
    for x in LAMPS:  # sodium bell lamps on long cables, clear of the sign
        tube("LampCable", [(x, 4.0, 6.6), (x, 4.0, 16)], .02, M["ink"], geo, root, sides=6)
        cylinder("LampBell", (x, 4.0, 6.3), .75, .6, M["steel"], geo, root, 32, .2)
        cylinder("LampGlow", (x, 4.0, 5.98), .66, .04, M["sodium"], geo, root, 32)


def _racks(root, geo, M, rng):
    for bay in range(4):
        x0 = -16.6 + bay * 2.8
        for dx in ((0, 2.8) if bay == 3 else (0,)):  # neighbouring bays share their uprights
            for y in (7.6, 9.2):
                box("RackUpright", (x0 + dx, y, 3.6), (.12, .12, 7.2), M["rackBlue"], geo, root, .01, tex=.4)
        for z in (.2, 2.4, 4.6, 6.8):
            for y in (7.6, 9.2):
                box("RackBeam", (x0 + 1.4, y, z), (2.7, .1, .16), M["rackOrange"], geo, root, .01, tex=.4)
            if z < 6:
                box("RackDeck", (x0 + 1.4, 8.4, z + .1), (2.7, 1.6, .04), M["steel"], geo, root, 0, tex=.3)
                x = x0 + .25
                while x < x0 + 2.5:
                    w, h = rng.uniform(.5, 1.1), rng.uniform(.4, 1.3)
                    if x + w > x0 + 2.6:
                        break
                    box("RackParcel", (x + w / 2, 8.4 + rng.uniform(-.2, .2), z + .12 + h / 2), (w, rng.uniform(.6, 1.2), h),
                        M["cardboard"], geo, root, .02, tex=.3)
                    x += w + rng.uniform(.04, .2)
    box("Pallet", (-9.5, -4.6, .08), (1.4, 1.2, .16), M["wicker"], geo, root, .01)
    for k, (dx, dy, size) in enumerate(((-.31, -.25, (.6, .62, .7)), (.31, -.25, (.6, .62, .7)), (0, .35, (.9, .48, .6)),
                                         (0, -.25, (.9, .5, .5)))):
        z = .16 + size[2] / 2 + (.7 if k == 3 else 0)  # the fourth sits on the first two
        box("PalletParcel", (-9.5 + dx, -4.6 + dy, z), size, M["cardboard"], geo, root, .02)


def _belt(root, geo, M):
    for side in (-1, 1):
        box("BeltRail", (0, BELT_Y + side * .62, BELT_Z - .02), (46, .08, .26), M["steel"], geo, root, .01, tex=.4)
    for k in range(-50, 51):
        roller = cylinder("BeltRoller", (k * .46, BELT_Y, BELT_Z - .08), .08, 1.16, M["steel"], geo, root, 12, tex=.3)
        roller.rotation_euler.x = math.pi / 2
    for x in (x for x in range(-21, 22, 3) if x != -18):  # none inside the side wall the belt comes through
        for side in (-1, 1):
            box("BeltLeg", (x, BELT_Y + side * .55, (BELT_Z - .15) / 2), (.1, .1, BELT_Z - .15), M["steel"], geo, root, 0, tex=.3)


def _parcel(root, geo, M):
    """The opened box, unbevelled so it rides as one piece: four flaps folded out, a label on its side."""
    w, d, h = 1.5, 1.1, .9
    parts = open_box("OpenParcel", PARCEL, (w, d, h), .04, M["cardboard"], geo, root)
    for (dx, dy), lean, size in (((0, -d / 2), (.6, 0), (w, .02, .55)), ((0, d / 2), (-.6, 0), (w, .02, .55)),
                                 ((-w / 2, 0), (0, -.6), (.02, d, .45)), ((w / 2, 0), (0, .6), (.02, d, .45))):
        flap = box("ParcelFlap", PARCEL + Vector((dx + math.sin(lean[1]) * size[2] / 2, dy - math.sin(lean[0]) * size[2] / 2,
                                                  h + math.cos(lean[0] or lean[1]) * size[2] / 2)), size, M["cardboard"], geo, root, 0)
        flap.rotation_euler = (lean[0], lean[1], 0)
        parts.append(flap)
    parts.append(box("ParcelLabel", PARCEL + Vector((.3, -d / 2 - .006, .55)), (.42, .01, .3), M["pastePaper"], geo, root, 0))
    parcel = merge("DepotBeatParcel", parts, geo, root, PARCEL)
    # the beat: the box rides off to the right, and the next one rides in from the left
    off = Vector((19, 0, 0))
    beat("Depot", parcel, "location", [(0, PARCEL), (.45, PARCEL + off, "CONSTANT"), (.5, PARCEL - off), (1.4, PARCEL)])


def build(root, geo, fxc, lights, M):
    _hall(root, geo, M)
    _racks(root, geo, M, random.Random(3))
    _belt(root, geo, M)
    _parcel(root, geo, M)
    spots("Depot", SPOTS, geo, root)
    for x in LAMPS:
        light("LGT_Depot_Sodium", lights, (x, 4.0, 5.9), "#ffb45a", 1500, .6, (x, 2.0, 0), "SPOT", 85)
    light("LGT_Depot_Daylight", lights, (10.5, 12.5, 2.5), "#cfe0ff", 3500, 4, (6, 0, 0))
    light("LGT_Depot_Key", lights, (-7, -18, 12), "#fff0dc", 3600, 12, (0, 1, 1))
    light("LGT_Depot_Parcel", lights, (0, -6, 8), "#fff4e0", 1200, .4, PARCEL + Vector((0, 0, .6)), "SPOT", 24)
