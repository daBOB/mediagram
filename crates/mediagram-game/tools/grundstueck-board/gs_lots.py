"""The lots of the Grundstück board's special side fields, each built as if its street ran west-east at y = 0 with
the lot to its north (x -12..12, y 6..36), as a plot is; gs_town turns and moves it onto its field.

Each builder takes the collection, the lot's ground Builder and the list of things to stand (kind, x, y, height),
and returns whether the lot keeps its back hedge (the station opens onto the railway behind it).
"""
import math

import gs_amenity as a
import gs_civic as c
import gs_materials as m
from gs_block import block
from gs_facade import wall, window
from gs_mesh import Builder, facade, sides, turned, turning

IRON = "#2e4a3c"


def ereignis_kiosk(coll, b, plants, tag):
    a.square(b, -11.7, 6.3, 11.7, 18.0)
    a.kiosk(coll, -2.1, 10.0, tag)
    a.bench(coll, -9.0, 15.6)
    a.bench(coll, 5.5, 15.8)
    plants += [("tree_round", 0.0, 27.0, 7.0), ("shrub", -9.0, 24.0, 1.4), ("shrub", 8.5, 29.0, 1.5)]
    return True


def ereignis_litfass(coll, b, plants, tag):
    a.square(b, -11.7, 6.3, 11.7, 24.0, "cobblestone_floor_08", 1.5)
    a.litfass(coll, 0.0, 14.0, tag)
    a.bench(coll, -8.0, 19.0)
    a.bench(coll, 5.0, 19.0)
    plants += [("tree_wide", -6.0, 29.5, 7.5), ("tree_round", 6.5, 30.0, 7.0)]
    return True


def finanzamt(coll, b, plants, tag):
    a.square(b, -11.7, 6.3, 11.7, 12.0)
    c.finanzamt(coll, -10.0, 12.0, w=20.0)
    plants += [("shrub", -10.5, 30.0, 1.5), ("shrub", 10.5, 30.0, 1.5)]
    return True


def stadtkasse(coll, b, plants, tag):
    a.square(b, -11.7, 6.3, 11.7, 13.0)
    sand = m.scan("large_sandstone_blocks", 2.0, tint="#dccaa3", relief=.5, depth=.01)
    house, _ = block("stadtkasse", turned((-8.0, 13.0)), 16.0, 11.0, 2, floor=3.6, ground=4.2, plaster="#ecdfc6",
                     base=sand, spacing=3.0, win=(1.2, 2.0), entry="#3b2f26", entry_w=2.0, roof="hip",
                     tiles="roof_slates_03", pitch=40)
    house.box((-2.0, -1.2, 0), (2.0, 0, .3), sand, turned((0.0, 13.0)))
    house.object(coll)
    plants += [("tree_round", -7.0, 30.0, 7.0), ("tree_round", 7.0, 30.0, 7.0)]
    return True


def bahnhof(coll, b, plants, tag):
    """The station: its building to the street, its platform and canopy at the back, where the railway runs."""
    a.square(b, -11.7, 6.3, 11.7, 36.5)
    house, eave = block("bahnhof", turned((-10.0, 12.0)), 20.0, 9.0, 2, floor=3.4, ground=4.4, plaster="#e8d0a2",
                        spacing=3.0, win=(1.3, 2.2), entry="#2f3a33", entry_w=2.4, roof="gable",
                        tiles="roof_slates_03", pitch=34)
    house.object(coll)
    stone, iron, roof = m.paint("#b8b2a6", .85), m.paint(IRON, .5, .5), m.paint("#596066", .5, .5)
    deck = Builder("platform_bahnhof")                                              # behind the neighbours' hedges
    deck.box((-14.0, 36.5, 0), (14.0, 42.5, .76), stone)
    deck.box((-14.0, 42.2, .76), (14.0, 42.5, .78), m.paint("#e7e3d6", .6))
    for k in range(6):
        x = -12.0 + k * 4.8
        deck.box((x - .1, 38.9, .76), (x + .1, 39.1, 4.0), iron)
    deck.box((-13.0, 37.0, 4.0), (13.0, 41.0, 4.2), roof)
    deck.object(coll)
    return False


def busbahnhof(coll, b, plants, tag):
    """Bus bays under three flat canopies, a small waiting hall at the back."""
    b.box((-11.7, 6.3, -.1), (11.7, 35.7, .04), m.scan("asphalt_04", 4.0, tint="#6f6f72", relief=.4))
    f = Builder("busbahnhof")
    iron, roof, line = m.paint("#3c4146", .5, .6), m.paint("#d7dadc", .4, .3), m.paint("#e9e7e1", .6)
    for k in range(3):
        x0 = -10.5 + k * 7.3
        f.box((x0, 12.0, .04), (x0 + .12, 25.0, .05), line)
        f.box((x0 + 1.0, 14.0, 3.4), (x0 + 5.6, 24.0, 3.6), roof)
        for y in (15.0, 23.0):
            f.box((x0 + 3.2, y, 0), (x0 + 3.4, y + .2, 3.4), iron)
    f.object(coll)
    hall, _ = block("busbahnhof_hall", turned((-5.0, 28.0)), 10.0, 6.0, 1, floor=3.4, plaster="#dfe2e3",
                    spacing=2.2, win=(1.6, 1.8), entry="#4f5459", roof="flat", trim="#c7c3b8")
    hall.object(coll)
    return True


def strassenbahn(coll, b, plants, tag):
    """The tram depot: a hall with two tall doors to the street and the rails running in."""
    a.square(b, -11.7, 6.3, 11.7, 13.0, "cobblestone_floor_08", 1.5)
    hall = Builder("strassenbahn")
    brick = m.scan("brick_wall_001", 1.2, relief=.5)
    doors = [(3.0, 0, 7.5, 5.5), (10.5, 0, 15.0, 5.5)]
    for i, (x, y, right, length) in enumerate(sides(-9.0, 13.0, 9.0, 33.0)):
        face = facade(turned((0, 0)), x, y, 0, right)
        cut = doors if i == 0 else [(q, 3.0, q + 1.6, 5.0) for q in range(2, int(length) - 2, 4)]
        wall(hall, face, length, 8.0, cut, brick)
        for q in cut:
            window(hall, face, q, depth=.3 if i == 0 else .16, bars=(2, 3), sill=i != 0, colour="#5b2f24" if i == 0 else "#efece4")
    hall.box((-9.3, 12.7, 8.0), (9.3, 33.3, 8.3), m.paint("#4a4b4d", .95))
    steel = m.paint("#7d7b78", .35, .85)
    for x in (-3.7, -2.3, 3.8, 5.2):
        hall.box((x, 6.3, .05), (x + .08, 13.0, .1), steel)
    hall.object(coll)
    return True


def fahrradstation(coll, b, plants, tag):
    """A glass-roofed shelter over rows of bicycle stands."""
    a.square(b, -11.7, 6.3, 11.7, 24.0)
    f = Builder("fahrradstation")
    iron, glass, steel = m.paint("#3c4146", .5, .6), m.paint("#d3dadd", .25, .2), m.paint("#9a9c9e", .4, .8)
    for x in (-9.0, 0.0, 9.0):
        for y in (11.0, 19.0):
            f.box((x - .1, y - .1, 0), (x + .1, y + .1, 3.0), iron)
    f.box((-10.0, 10.0, 3.0), (10.0, 20.0, 3.1), glass)
    for row in (12.5, 15.0, 17.5):
        for k in range(14):
            x = -8.5 + k * 1.3
            f.box((x, row - .4, 0), (x + .05, row + .4, .8), steel)
    f.object(coll)
    plants += [("tree_round", -6.0, 30.0, 7.0), ("tree_round", 6.0, 30.0, 7.0)]
    return True


def gaswerk(coll, b, plants, tag):
    """A gasometer: a tall drum in a frame of upright girders, with a low brick pump house beside it."""
    a.square(b, -11.7, 6.3, 11.7, 35.7, "concrete_floor_02", 3.0)
    grey = m.paint("#7f8a84", .6, .3)
    turning("gasometer", [(8.0, 0), (8.0, 14.0), (7.0, 15.5), (3.0, 16.6), (.1, 16.8)], grey, coll, (0.0, 22.0, 0), 48)
    f = Builder("gasometer_frame")
    girder = m.paint("#56605b", .5, .6)
    for k in range(12):
        t = k * math.tau / 12
        x, y = 8.6 * math.cos(t), 22.0 + 8.6 * math.sin(t)
        f.box((x - .2, y - .2, 0), (x + .2, y + .2, 15.0), girder)
    f.object(coll)
    pump, _ = block("gaswerk_pump", turned((-11.0, 8.0)), 6.0, 4.0, 1, floor=3.6, plaster="#b5654a", spacing=2.0,
                    roof="gable", tiles="clay_roof_tiles", pitch=30)
    pump.object(coll)
    return True


def wasserturm(coll, b, plants, tag):
    """A water tower: a brick shaft carrying a wide tank under a pointed roof."""
    brick = m.scan("brick_wall_001", 1.2, relief=.5)
    turning("wasserturm_shaft", [(4.2, 0), (3.6, 17.0), (.1, 17.0)], brick, coll, (0.0, 21.0, 0), 32)
    turning("wasserturm_tank", [(6.6, 16.5), (6.6, 23.0), (6.9, 23.2), (.3, 23.2)], m.paint("#e5ddc9", .7), coll, (0.0, 21.0, 0), 40)
    turning("wasserturm_roof", [(7.2, 23.0), (6.0, 24.0), (.4, 28.0), (.05, 28.6)], m.scan("roof_slates_03", 1.8, tint="#8a8d93"), coll, (0.0, 21.0, 0), 40)
    plants += [("tree_round", -9.0, 10.0, 6.5), ("shrub", 9.0, 10.0, 1.5)]
    return True


LOTS = {"ereignis_kiosk": ereignis_kiosk, "ereignis_litfass": ereignis_litfass, "finanzamt": finanzamt,
        "stadtkasse": stadtkasse, "bahnhof": bahnhof, "busbahnhof": busbahnhof, "strassenbahn": strassenbahn,
        "fahrradstation": fahrradstation, "gaswerk": gaswerk, "wasserturm": wasserturm}
