"""The buildings of the Grundstück town's special fields: Rathaus, Finanzamt, Notar, Bahnhof and Baumarkt.

Each takes the world point of its front-left corner and the way its front faces (0 south, 90 east, -90 west),
and leaves its meshes in `coll`. None carries a word, a number or a sign: one photo serves every language.
"""
import math

import gs_materials as m
from gs_block import PLINTH, block
from gs_facade import IN, wall, window
from gs_house import house
from gs_mesh import Builder, at, facade, sides, turned, turning

COPPER = "#5f9a86"


def _dial(b, frame, cx, cy, r=1.25):
    """A clock face on a wall: a white disc in a dark ring, its hands at ten past ten."""
    for radius, z, colour in ((r + .18, .05, "#2c2d30"), (r, .08, "#f1eee6")):
        b.poly([at(frame, cx + radius * math.cos(a), cy + radius * math.sin(a), z)
                for a in (math.tau * k / 32 for k in range(32))], m.paint(colour, .4, .3 if z < .06 else 0))
    for angle, length in ((math.radians(60), .65), (math.radians(150), .95)):
        dx, dy = math.cos(angle), math.sin(angle)
        nx, ny = -dy * .05, dx * .05
        b.poly([at(frame, cx + nx, cy + ny, .1), at(frame, cx - nx, cy - ny, .1),
                at(frame, cx - nx + dx * length, cy - ny + dy * length, .1),
                at(frame, cx + nx + dx * length, cy + ny + dy * length, .1)], m.paint("#1d1e20", .4, .5))


def rathaus(coll, x, y, facing=0.0):
    """The town hall: a sandstone ground storey, two plastered storeys and a hipped tile roof, and in front of
    its middle a clock tower that ends in a green copper spire."""
    w, d = 30.0, 15.0
    f = turned((x, y), facing)
    sand = m.scan("large_sandstone_blocks", 2.0, tint="#dccaa3", relief=.5, depth=.01)
    b, eave = block("rathaus", f, w, d, 3, floor=3.6, ground=4.4, plaster="#efe2c4", base=sand, spacing=3.4,
                    win=(1.3, 2.1), entry=None, roof="hip", tiles="clay_roof_tiles_02", pitch=46)
    tx, ty, side, top = w / 2 - 3.4, -1.4, 6.8, 26.0
    render = m.scan("white_stucco", 2.5, tint="#efe2c4", relief=.3, depth=.008, grime=True)
    for i, (sx, sy, right, length) in enumerate(sides(tx, ty, tx + side, ty + side)):
        low, up = facade(f, sx, sy, 0, right), facade(f, sx, sy, 4.8, right)
        gate = [(side / 2 - 1.3, .3, side / 2 + 1.3, 3.6)] if i == 0 else [(side / 2 - .6, 1.4, side / 2 + .6, 3.2)]
        wall(b, low, length, 4.8, gate, sand)
        lights = [(side / 2 - .55, 2.0, side / 2 + .55, 4.2), (side / 2 - .55, 7.4, side / 2 + .55, 9.6)]
        louvres = [(side / 2 - 1.9, 16.4, side / 2 - .5, 19.0), (side / 2 + .5, 16.4, side / 2 + 1.9, 19.0)]
        wall(b, up, length, top - 4.8, lights + louvres, render)
        for q in lights:
            window(b, up, q, bars=(1, 2))
        for q in louvres:
            window(b, up, q, depth=.3, bars=(1, 4), sill=False, colour="#3a3027")
        if i == 0:
            window(b, low, gate[0], depth=.5, bars=(2, 3), sill=False, colour="#3b2f26")
        else:
            window(b, low, gate[0], bars=(1, 2))
        _dial(b, up, side / 2, 12.6)
        b.box((-.25, top - 4.8 - .4, IN), (length + .25, top - 4.8, .3), sand, up)            # cornice
        b.box((-.15, 15.6 - .2, IN), (length + .15, 15.6, .18), sand, up)                       # belfry sill
    copper = m.paint(COPPER, .55, .35)
    c = [at(f, px, py, top) for px, py in ((tx - .3, ty - .3), (tx + side + .3, ty - .3),
                                           (tx + side + .3, ty + side + .3), (tx - .3, ty + side + .3))]
    apex = at(f, tx + side / 2, ty + side / 2, top + 9.5)
    for k in range(4):
        b.poly([c[k], c[(k + 1) % 4], apex], copper)
    b.poly(c[::-1], copper)
    turning("finial_on_rathaus", [(.05, 0), (.04, 2.2), (.22, 2.4), (.26, 2.6), (.2, 2.85), (.02, 3.0)],
            m.paint("#c9a44a", .3, .9), coll, (apex.x, apex.y, apex.z - .4), 16)
    b.box((tx + side / 2 - 2.0, ty - 1.4, 0), (tx + side / 2 + 2.0, ty, .18), sand, f)            # the steps
    b.box((tx + side / 2 - 1.6, ty - .7, .18), (tx + side / 2 + 1.6, ty, .36), sand, f)
    return b.object(coll)


def finanzamt(coll, x, y, facing=0.0, w=30.0):
    """The tax office: a plain block of four storeys from the sixties, long rows of windows, a flat roof and a
    concrete canopy over the door."""
    d = 14.0
    f = turned((x, y), facing)
    b, eave = block("finanzamt", f, w, d, 4, floor=3.3, plaster="#d9d5ca", spacing=1.9, win=(1.55, 1.55),
                    bars=(2, 1), entry="#4f5459", entry_w=3.2, roof="flat", trim="#c7c3b8")
    concrete = m.scan("concrete_floor_02", 3.0, tint="#c9c6bf", relief=.3, depth=.006)
    b.box((w / 2 - 3.6, -3.0, 3.1), (w / 2 + 3.6, 0, 3.35), concrete, f)
    for px in (w / 2 - 3.3, w / 2 + 3.1):
        b.box((px, -2.8, PLINTH), (px + .2, -2.6, 3.1), m.paint("#3c3f43", .5, .6), f)
    b.box((w / 2 - 4.5, -4.5, 0), (w / 2 + 4.5, 0, .12), concrete, f)
    return b.object(coll)


def notar(coll, x, y, facing=0.0):
    """The notary's villa: two storeys under a tile roof, dark green shutters, a gravel drive to the door."""
    f = turned((x, y), facing)
    house(coll, f, "notar_villa", w=13.0, d=10.5, storeys=2, plaster="#f0e0c3", tiles="roof_tiles",
          shutter="#2f4a3a", door_colour="#2f4a3a", pitch=38.0)
    b = Builder("notar_drive")
    b.box((5.0, -6.0, -.1), (8.0, 0, .04), m.scan("gravel_floor_02", 1.6, relief=.6), f)
    return b.object(coll)


def bahnhof(coll, x, y, facing=0.0):
    """The station: a long building of two storeys under a slate roof, with a platform and its canopy along
    the front, where the tracks run."""
    w, d = 32.0, 11.0
    f = turned((x, y), facing)
    b, eave = block("bahnhof", f, w, d, 2, floor=3.4, ground=4.4, plaster="#e8d0a2", spacing=3.0, win=(1.3, 2.2),
                    entry="#2f3a33", entry_w=2.4, roof="gable", tiles="roof_slates_03", pitch=34)
    stone = m.paint("#b8b2a6", .85)
    b.box((-6.0, -6.0, 0), (w + 6.0, 0, .76), stone, f)                                         # the platform
    b.box((-6.0, -6.0, .76), (w + 6.0, -5.7, .78), m.paint("#e7e3d6", .6), f)                  # its edge line
    iron = m.paint("#2e4a3c", .5, .5)
    for k in range(9):
        px = -4.0 + k * (w + 8.0) / 8
        b.box((px - .1, -3.2, .76), (px + .1, -3.0, 4.2), iron, f)
    roof = m.paint("#596066", .5, .5)
    b.poly([at(f, -5.0, -4.6, 4.0), at(f, w + 5.0, -4.6, 4.0), at(f, w + 5.0, 0, 4.6), at(f, -5.0, 0, 4.6)], roof)
    b.poly([at(f, -5.0, 0, 4.58), at(f, w + 5.0, 0, 4.58), at(f, w + 5.0, -4.6, 3.98), at(f, -5.0, -4.6, 3.98)], roof)
    return b.object(coll)


def baumarkt(coll, x, y, facing=0.0):
    """The builders' merchant: a low hall of grey cladding with an orange band, a glazed entrance under a canopy,
    and pallets of bricks and stacked timber by the door."""
    w, d, h = 34.0, 22.0, 7.5
    f = turned((x, y), facing)
    b = Builder("baumarkt")
    clad = m.scan("concrete_floor_02", 2.0, tint="#a9adb0", relief=.4, depth=.008)
    band = m.paint("#d8742c", .5)
    for i, (sx, sy, right, length) in enumerate(sides(0, 0, w, d)):
        face = facade(f, sx, sy, 0, right)
        door = [(length / 2 - 4.0, 0, length / 2 + 4.0, 3.6)] if i == 0 else []
        wall(b, face, length, h, door, clad)
        b.box((-.05, h - 1.6, IN), (length + .05, h - .7, .06), band, face)
        if door:
            window(b, face, door[0], depth=.2, bars=(4, 2), sill=False, colour="#d9dcdf")
    b.box((0, 0, h), (w, d, h + .1), m.paint("#55585b", .9), f)
    b.box((w / 2 - 5.0, -3.5, 3.7), (w / 2 + 5.0, 0, 4.0), m.paint("#e9e8e4", .6), f)
    wood, brick = m.scan("brown_planks_05", 1.4, relief=.6), m.scan("brick_wall_001", 1.2, relief=.5)
    for k in range(4):
        px = 2.5 + k * 2.4
        b.box((px, -5.0, 0), (px + 1.2, -3.8, .15), wood, f)
        b.box((px + .05, -4.95, .15), (px + 1.15, -3.85, 1.0), brick, f)
    for k in range(3):
        b.box((w - 9.0 + k * 2.2, -5.5, 0), (w - 7.4 + k * 2.2, -1.5, .5 + .25 * k), wood, f)
    return b.object(coll)
