"""Walls with real openings, and what sits in and on them: windows, doors, shutters, balconies, awnings.

Everything is given in a facade frame (see gs_mesh): x right along the wall, y up, z out. Parts that lie on the
wall start 1 cm inside it, so no two faces share a plane.
"""
import gs_materials as m

IN = -.01
WHITE = "#efece4"
IRON = "#1b1c1f"
STONE = "#cfc9bd"


def wall(b, frame, width, height, openings, mat, depth=.16):
    """A wall face with its openings (x0, y0, x1, y1) cut out and their reveals set `depth` back."""
    o, r, u, n = frame

    def p(x, y, z=0.0):
        return o + r * x + u * y + n * z

    xs = sorted({0.0, width, *(v for q in openings for v in (q[0], q[2]))})
    ys = sorted({0.0, height, *(v for q in openings for v in (q[1], q[3]))})
    for xa, xb in zip(xs, xs[1:]):
        for ya, yb in zip(ys, ys[1:]):
            cx, cy = (xa + xb) / 2, (ya + yb) / 2
            if not any(q[0] < cx < q[2] and q[1] < cy < q[3] for q in openings):
                b.poly([p(xa, ya), p(xb, ya), p(xb, yb), p(xa, yb)], mat)
    d = -depth
    for x0, y0, x1, y1 in openings:
        b.poly([p(x0, y0), p(x1, y0), p(x1, y0, d), p(x0, y0, d)], mat)  # sill, facing up
        b.poly([p(x1, y1), p(x0, y1), p(x0, y1, d), p(x1, y1, d)], mat)  # head, facing down
        b.poly([p(x0, y0), p(x0, y0, d), p(x0, y1, d), p(x0, y1)], mat)  # left jamb
        b.poly([p(x1, y0), p(x1, y1), p(x1, y1, d), p(x1, y0, d)], mat)  # right jamb


def window(b, frame, opening, depth=.16, bars=(1, 1), sill=True, colour=WHITE):
    """Glass at the back of an opening, a frame with glazing bars before it and a sill under it."""
    x0, y0, x1, y1 = opening
    back, face, f, white = -depth, -depth + .05, .06, m.paint(colour)
    b.box((x0, y0, back - .01), (x1, y1, back), m.glass(), frame)
    if hash((round(frame[0].x + x0, 1), round(frame[0].y - x0, 1), round(y0, 1))) % 5 < 3:   # most rooms have curtains
        wide = (x1 - x0) * .2
        for lo in (x0 + f, x1 - f - wide):
            b.box((lo, y0 + f, back), (lo + wide, y1 - f, back + .02), m.paint("#ddd6c6", .9), frame)
    for lo, hi in (((x0, y0), (x1, y0 + f)), ((x0, y1 - f), (x1, y1)), ((x0, y0), (x0 + f, y1)), ((x1 - f, y0), (x1, y1))):
        b.box((*lo, back), (*hi, face), white, frame)
    for i in range(1, bars[0] + 1):  # upright bars
        x = x0 + (x1 - x0) * i / (bars[0] + 1)
        b.box((x - .025, y0, back), (x + .025, y1, face - .01), white, frame)
    for i in range(1, bars[1] + 1):  # level bars
        y = y0 + (y1 - y0) * i / (bars[1] + 1)
        b.box((x0, y - .025, back), (x1, y + .025, face - .01), white, frame)
    if sill:
        b.box((x0 - .07, y0 - .07, IN), (x1 + .07, y0, .08), white, frame)


def surround(b, frame, opening, mat, out=.05, band=.14, hood=True):
    """A moulded frame round an opening, with a small hood over it."""
    x0, y0, x1, y1 = opening
    b.box((x0 - band, y0, IN), (x0, y1, out), mat, frame)
    b.box((x1, y0, IN), (x1 + band, y1, out), mat, frame)
    b.box((x0 - band, y1, IN), (x1 + band, y1 + band, out), mat, frame)
    if hood:
        b.box((x0 - band - .08, y1 + band, IN), (x1 + band + .08, y1 + band + .09, out + .12), mat, frame)


def shutters(b, frame, opening, colour):
    x0, y0, x1, y1 = opening
    wide = (x1 - x0) / 2
    for lo in (x0 - wide - .02, x1 + .02):
        b.box((lo, y0, IN), (lo + wide, y1, .045), m.paint(colour), frame)


def door(b, frame, opening, colour, depth=.16, glazed=False):
    """A door leaf at the back of its opening, with a frame and a stone step before it."""
    x0, y0, x1, y1 = opening
    back = -depth
    b.box((x0, y0, back - .01), (x1, y1, back), m.glass() if glazed else m.paint(colour, .4), frame)
    for lo, hi in (((x0, y1 - .08), (x1, y1)), ((x0, y0), (x0 + .08, y1)), ((x1 - .08, y0), (x1, y1))):
        b.box((*lo, back), (*hi, back + .07), m.paint(colour if glazed else WHITE), frame)
    if glazed:
        b.box(((x0 + x1) / 2 - .04, y0, back), ((x0 + x1) / 2 + .04, y1, back + .06), m.paint(colour), frame)
    b.box((x0 - .25, y0 - .16, IN), (x1 + .25, y0, .9), m.paint(STONE, .85), frame)


def flower_box(b, frame, x0, x1, y):
    """A planter hung under a window or on a rail, with flowers in it."""
    b.box((x0, y - .2, .1), (x1, y, .32), m.paint("#5a3a26", .7), frame)
    b.box((x0 + .03, y - .02, .12), (x1 - .03, y + .16, .3), m.foliage("flowers"), frame)


def balcony(b, frame, x0, x1, y, reach=1.0, flowers=True):
    """A stone slab on brackets with an iron railing of thin bars."""
    stone, iron = m.paint("#e3ddcf", .8), m.paint(IRON, .45, .7)
    b.box((x0, y - .16, IN), (x1, y, reach), stone, frame)
    for x in (x0 + .25, x1 - .37):
        b.box((x, y - .5, IN), (x + .12, y - .16, reach * .7), stone, frame)
    top = y + 1.0
    for lo, hi in (((x0, reach - .05), (x1, reach)), ((x0, 0.0), (x0 + .05, reach)), ((x1 - .05, 0.0), (x1, reach))):
        b.box((lo[0], top - .05, lo[1]), (hi[0], top, hi[1]), iron, frame)       # hand rail
        b.box((lo[0], y + .08, lo[1]), (hi[0], y + .12, hi[1]), iron, frame)     # foot rail
    count = max(2, round((x1 - x0) / .13))
    for i in range(count + 1):
        x = x0 + (x1 - x0 - .02) * i / count
        b.box((x, y, reach - .04), (x + .02, top, reach - .02), iron, frame)
    for z in (i * .13 for i in range(1, int(reach / .13))):
        for x in (x0 + .015, x1 - .035):
            b.box((x, y, z), (x + .02, top, z + .02), iron, frame)
    if flowers:
        flower_box(b, (frame[0] + frame[3] * (reach - .28), *frame[1:]), x0 + .15, x1 - .15, top - .1)


def awning(b, frame, x0, x1, y, reach=1.3, drop=.75, cloth=None):
    """A sloped cloth awning with a hanging front edge, on two iron arms."""
    cloth = cloth or m.awning()
    o, r, u, n = frame

    def p(x, y_, z):
        return o + r * x + u * y_ + n * z

    front = y - drop
    b.poly([p(x0, front, reach), p(x1, front, reach), p(x1, y, .02), p(x0, y, .02)], cloth)           # top
    b.poly([p(x1, front - .02, reach), p(x0, front - .02, reach), p(x0, y - .02, .02), p(x1, y - .02, .02)], cloth)
    b.poly([p(x0, front - .22, reach), p(x1, front - .22, reach), p(x1, front, reach), p(x0, front, reach)], cloth)
    b.poly([p(x1, front - .22, reach - .01), p(x0, front - .22, reach - .01), p(x0, front, reach - .01),
            p(x1, front, reach - .01)], cloth)
    for x in (x0, x1 - .03):
        b.box((x, front - .04, 0.0), (x + .03, front - .01, reach), m.paint(IRON, .45, .7), frame)
