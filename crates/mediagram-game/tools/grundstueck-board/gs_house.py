"""A detached house for a Grundstück plot: plastered walls with real window openings under a tiled gable roof.

The house stands in its ground frame with its front-left corner at the origin: x along the front, y to the back.
"""
import gs_materials as m
from gs_facade import IN, door, flower_box, shutters, wall, window
from gs_mesh import Builder, facade, sides
from gs_roof import chimney, gable

FLOOR, PLINTH = 2.8, .3


def _bays(length, count, width):
    """Centres of `count` openings spread evenly along a wall, clear of its corners."""
    return [length * (i + .5) / count for i in range(count)] if length / count > width + .5 else [length / 2]


def house(coll, frame, name, w=8.5, d=7.5, storeys=2, plaster="#f2e8d2", tiles="clay_roof_tiles_02",
          shutter=None, door_colour="#3d5c47", pitch=42.0, flowers=True):
    """One house. `shutter` is a paint colour for window shutters, or None for none."""
    b = Builder(name)
    render = m.scan("white_stucco", 2.5, tint=plaster, relief=.3, depth=.008, grime=True)
    stone = m.paint("#c4beb1", .85)
    height = storeys * FLOOR + .25
    b.box((-.04, -.04, 0), (w + .04, d + .04, PLINTH), stone, frame)
    for i, (x, y, right, length) in enumerate(sides(0, 0, w, d)):
        f = facade(frame, x, y, PLINTH, right)
        centres = _bays(length, 3 if length > 7.8 else 2, 1.1)
        entrance = centres[len(centres) // 2] if i == 0 else None
        openings = []
        for storey in range(storeys):
            for c in centres:
                if storey == 0 and c == entrance:
                    continue
                openings.append((c - .55, storey * FLOOR + .95, c + .55, storey * FLOOR + 2.25))
        cut = openings + ([(entrance - .5, 0.0, entrance + .5, 2.1)] if entrance else [])
        wall(b, f, length, height, cut, render)
        for q in openings:
            window(b, f, q)
            if shutter and i in (0, 2):
                shutters(b, f, q, shutter)
            if flowers and i == 0 and q[1] > FLOOR:
                flower_box(b, f, q[0], q[2], q[1] - .08)
        if entrance:
            door(b, f, (entrance - .5, 0.0, entrance + .5, 2.1), door_colour)
            b.box((entrance - .9, -PLINTH, IN), (entrance + .9, -.16, 1.25), stone, f)          # the lower step
            b.box((entrance - .85, 2.3, IN), (entrance + .85, 2.38, 1.0), m.paint("#6b4a33", .6), f)  # porch roof
    ridge = gable(b, frame, w, d, PLINTH + height, pitch, m.scan(tiles, 1.6, relief=.9, depth=.04))
    for x, y, right, length in sides(0, 0, w, d)[1::2]:                                          # the gable ends
        o, r, u, n = facade(frame, x, y, PLINTH + height, right)
        b.poly([o, o + r * length, o + r * (length / 2) + u * (ridge - PLINTH - height)], render)
    chimney(b, frame, w * .72, d * .62, PLINTH + height, ridge + .7)
    return b.object(coll)
