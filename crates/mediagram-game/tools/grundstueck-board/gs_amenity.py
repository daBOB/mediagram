"""Small things of the Grundstück town: the kiosk and the advertising column of the Ereignis fields, benches,
the park's pavilion and pond, and the railway past the station.

All in world metres; meshes go to `coll`, flat ground goes into the Builder `b` given.
"""
import math

import gs_materials as m
from gs_facade import awning, wall, window
from gs_mesh import Builder, facade, sides, turned, turning

POSTERS = ("#d9a43a", "#3f6f9a", "#c4553f", "#e8e2d2", "#5b8a52", "#e0c27a")


def square(b, x0, y0, x1, y1, asset="rectangular_paving", tile=1.8):
    """A paved square, a centimetre over the grass."""
    b.box((x0, y0, -.1), (x1, y1, .05), m.scan(asset, tile, relief=.6))


def bench(coll, x, y, facing=0.0):
    """A park bench: wooden slats on two iron frames."""
    b, f = Builder("bench"), turned((x, y), facing)
    iron, wood = m.paint("#26292c", .5, .6), m.paint("#7a5a3c", .7)
    for px in (.1, 1.7):
        b.box((px, 0, 0), (px + .08, .5, .45), iron, f)
        b.box((px, .42, .45), (px + .08, .5, .9), iron, f)
    for k in range(3):
        b.box((0, k * .16, .45), (1.9, k * .16 + .12, .5), wood, f)
    b.box((0, .46, .62), (1.9, .52, .82), wood, f)
    b.object(coll)


def litfass(coll, x, y, tag):
    """An advertising column: a dark green drum with a crown, its sides pasted with plain coloured bills."""
    turning("litfass_" + tag, [(.72, 0), (.72, .35), (.6, .4), (.6, 3.0), (.7, 3.05), (.7, 3.25), (.45, 3.5),
                               (.12, 3.7), (.02, 3.75)], m.paint("#2f4a3c", .55, .2), coll, (x, y, 0), 32)
    b = Builder("bills_on_litfass_" + tag)
    for k in range(8):
        a0, a1 = math.tau * k / 8 + .05, math.tau * (k + 1) / 8 - .05
        z0, z1 = (.55, 1.6) if k % 2 else (.5, 2.85)
        paper = m.paint(POSTERS[k % len(POSTERS)], .8)
        for lo, hi in ((z0, z1), (1.75, 2.85)) if k % 2 else ((z0, z1),):
            ring = [(x + .615 * math.cos(a), y + .615 * math.sin(a)) for a in (a0 + (a1 - a0) * t / 4 for t in range(5))]
            for (ax, ay), (bx, by) in zip(ring, ring[1:]):
                b.poly([(ax, ay, lo), (bx, by, lo), (bx, by, hi), (ax, ay, hi)], paper)
    b.object(coll)


def kiosk(coll, x, y, tag):
    """A street kiosk facing south: a small plastered box, a serving hatch under a striped awning, a flat roof
    with a deep overhang. (x, y) is its front-left corner."""
    w, d, h = 4.2, 3.2, 2.9
    f = turned((x, y))
    b = Builder("kiosk_" + tag)
    render = m.scan("white_stucco", 2.5, tint="#f0e6cf", relief=.3, depth=.008, grime=True)
    for i, (sx, sy, right, length) in enumerate(sides(0, 0, w, d)):
        face = facade(f, sx, sy, 0, right)
        hatch = [(.5, 1.0, length - .5, 2.2)] if i == 0 else ([(1.0, 0, 1.9, 2.1)] if i == 1 else [])
        wall(b, face, length, h, hatch, render)
        for q in hatch:
            window(b, face, q, bars=(3, 1) if i == 0 else (1, 1), sill=i == 0, colour="#e4dfd2")
        if i == 0:
            awning(b, face, .3, length - .3, 2.45, reach=1.1, drop=.4)
    b.box((-.5, -.6, h), (w + .5, d + .5, h + .22), m.paint("#e8e4da", .6), f)
    b.box((.4, -.45, .0), (w - .4, -.05, .95), m.paint("#7a5a3c", .7), f)                   # the counter
    b.object(coll)


def pavilion(coll, x, y):
    """The park's bandstand: an eight-sided stone base, slender posts and a copper roof with a lantern."""
    stone, iron = m.paint("#cfc8b8", .8), m.paint("#e8e6df", .45, .2)
    turning("pavilion_base", [(5.2, 0), (5.2, .7), (5.0, .8)], stone, coll, (x, y, 0), 8)
    b = Builder("pavilion")
    for k in range(8):
        a = math.tau * k / 8
        px, py = x + 4.5 * math.cos(a), y + 4.5 * math.sin(a)
        b.box((px - .12, py - .12, .8), (px + .12, py + .12, 3.9), iron)
    b.object(coll)
    turning("pavilion_roof", [(5.6, 3.9), (5.6, 4.1), (1.2, 6.0), (.9, 6.2), (.9, 6.9), (.15, 7.6), (.02, 7.9)],
            m.paint("#5f9a86", .55, .35), coll, (x, y, 0), 8)


def pond(coll, x, y, r):
    """A round pond in a stone rim, set into the lawn."""
    turning("pond_rim", [(r + .6, -.05), (r + .6, .25), (r, .25), (r, .05)], m.paint("#c8c0ae", .8), coll, (x, y, 0), 48)
    turning("pond_water", [(r, -.3), (r, .09)], m.water(), coll, (x, y, 0), 48)


def tracks(b, y, x0, x1, gauge=1.45, apart=4.5):
    """Two railway tracks along x on a gravel bed: sleepers every 0.65 m and steel rails."""
    bed = m.scan("gravel_floor_02", 1.4, tint="#8f8a80", relief=.8)
    wood, steel = m.paint("#4b3a2c", .9), m.paint("#7d7b78", .35, .85)    # not the trunks' shared paint
    for mat in (bed, wood, steel):
        mat["street"] = 5                     # taken from the render in the board photo, as the streets are
    b.box((x0, y - apart / 2 - 2.6, -.1), (x1, y + apart / 2 + 2.6, .28), bed)
    for track in (y - apart / 2, y + apart / 2):
        for k in range(int((x1 - x0) / .65)):
            sx = x0 + k * .65
            b.box((sx, track - 1.25, .28), (sx + .24, track + 1.25, .42), wood)
        for side in (-1, 1):
            r = track + side * gauge / 2
            b.box((x0, r - .04, .42), (x1, r + .04, .58), steel)
