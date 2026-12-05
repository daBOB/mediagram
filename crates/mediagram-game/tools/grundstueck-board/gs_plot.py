"""One building plot of the Grundstück town at each of its six building levels: unbuilt, one to four houses,
or the hotel.

A plot is WIDE metres along the street and lies from FRONT to BACK metres north of the street's middle; `x0` is
its west edge and `y0` the street's middle. The hedges beside and behind a plot belong to the town and not to a level, so a plot's edges look
the same whatever stands on it or next to it, and a picture of one level can take the place of another's.
The houses stand in a row along the street and are built from the west, so the level can be counted.
"""
import gs_ground as g
import gs_materials as m
from gs_hotel import hotel
from gs_house import house
from gs_mesh import turned

from gs_layout import BACK, FRONT, WIDE  # noqa: E402  (one definition for the builder and the photo tools)
HOUSE_W, HOUSE_D, HOUSE_Y, PITCH = 4.6, 8.5, 9.5, 5.7       # a house's size, its front wall, and house to house
LOOKS = [  # a house takes one by its plot and its place in the row
    dict(plaster="#f2e8d2", tiles="clay_roof_tiles_02", shutter="#3f6b52", door_colour="#3d5c47"),
    dict(plaster="#ebe6da", tiles="clay_roof_tiles", door_colour="#7a2f2a", storeys=3),
    dict(plaster="#f3dfb2", tiles="roof_tiles", shutter="#7a2f2a"),
    dict(plaster="#f0ead9", tiles="clay_roof_tiles", shutter="#4b5d78", door_colour="#4b5d78", pitch=46),
    dict(plaster="#e8ddc9", tiles="clay_roof_tiles_02", door_colour="#7a2f2a", storeys=3),
]


def _unbuilt(b, x0, y0):
    """A fence along the pavement, survey stakes in the corners and a blank sign."""
    g.fence(b, x0 + .5, y0 + 6.4, x0 + WIDE - .5, y0 + 6.4)
    g.stakes(b, [(x0 + 1.5, y0 + 7.5), (x0 + WIDE - 1.5, y0 + 7.5), (x0 + WIDE - 1.5, y0 + 34.5), (x0 + 1.5, y0 + 34.5)])
    g.sign(b, x0 + WIDE / 2, y0 + 6.6)
    return [], []


def _houses(coll, b, x0, y0, count, index):
    """The plot's first `count` houses, each with its path, flower bed and terrace; the garden behind them with
    a shed and a kitchen garden; and the hedge along the pavement, open at every path."""
    gravel, paving = m.scan("gravel_floor_02", 1.6, relief=.6), m.scan("rectangular_paving", 1.8, relief=.6)
    gates = []
    for place in range(count):
        x = x0 + (WIDE - 3 * PITCH - HOUSE_W) / 2 + place * PITCH
        house(coll, turned((x, y0 + HOUSE_Y)), f"house_{index}_{place}", w=HOUSE_W, d=HOUSE_D,
              **LOOKS[(index * 2 + place) % len(LOOKS)])
        door = x + HOUSE_W * .75                                       # a house this narrow has its door on the right
        y = y0 + HOUSE_Y
        b.box((door - .6, y0 + FRONT, -.1), (door + .6, y - .2, .04), gravel)
        b.box((x + .2, y - .8, 0), (door - 1.0, y - .1, .35), m.foliage("flowers"))
        b.box((x + .4, y + HOUSE_D + .2, -.1), (x + HOUSE_W - .4, y + HOUSE_D + 2.4, .05), paving)
        gates.append(door)
    g.shed(b, x0 + 20.6, y0 + 31.6)
    g.beds(b, x0 + 13.5, y0 + 24.0, x0 + 19.5, y0 + 27.5)
    ends = [x0 + .4] + [x for gate in gates for x in (gate - .85, gate + .85)] + [x0 + WIDE - .4]
    return ([(lo, y0 + 6.25, hi, y0 + 6.85, .9) for lo, hi in zip(ends[::2], ends[1::2])],
            [("shrub", x0 + 1.4, y0 + 22.6, 1.5), ("shrub", x0 + 22.4, y0 + 23.2, 1.6), ("shrub", x0 + 9.5, y0 + 31.0, 1.4)])


def _hotel(coll, b, x0, y0, index):
    """The hotel behind a paved forecourt with a fountain, low hedges at its sides and two lamps."""
    b.box((x0 + .6, y0 + FRONT, -.1), (x0 + WIDE - .6, y0 + 17.6, .06), m.scan("rectangular_paving", 1.8, relief=.6))
    hotel(coll, turned((x0 + 2.0, y0 + 17.5)), f"hotel_{index}", w=WIDE - 4.0)
    g.fountain(coll, mid := x0 + WIDE / 2, y0 + 10.6, f"_{index}")
    return ([(mid + side * 11.4 - .3, y0 + 6.3, mid + side * 11.4 + .3, y0 + 17.0, .8) for side in (-1, 1)],
            [(kind, mid + side * reach, y0 + y, height) for side in (-1, 1)
             for kind, reach, y, height in (("shrub", 9.2, 16.3, 1.3), ("street_lamp_01", 9.0, 8.0, None))])


def plot(coll, b, x0, level, index, y0=0.0):
    """Build plot number `index` at building level 0 (unbuilt), 1 to 4 (that many houses) or 5 (the hotel): its
    ground goes into the builder `b`, its buildings into `coll`. Returns its hedges (x0, y0, x1, y1, height) and
    what is to be stood on it (kind, x, y, height)."""
    b.box((x0 + .3, y0 + FRONT + .3, -.1), (x0 + WIDE - .3, y0 + BACK - .3, .02), g.lawn(.03))
    if level == 0:
        return _unbuilt(b, x0, y0)
    return _hotel(coll, b, x0, y0, index) if level == 5 else _houses(coll, b, x0, y0, level, index)
