"""Roofs for the Grundstück town: a tiled gable roof, a slate mansard with dormers, chimneys.

Positions are in a building's ground frame (see gs_mesh): x along its front, y to its back, z up.
"""
import math

import gs_materials as m
from gs_facade import window
from gs_mesh import at, facade

ZINC = "#5d6368"


def gable(b, frame, w, d, eave, pitch, tiles, over=.45, thick=.14):
    """A gable roof over a w x d box, ridge along x: two tiled slabs, a ridge cap, gutters. Returns the ridge's
    height; the caller closes the two gable walls up to it."""
    tan, cos, sin = (f(math.radians(pitch)) for f in (math.tan, math.cos, math.sin))
    ridge, zinc = eave + d / 2 * tan, m.paint(ZINC, .5, .4)
    for x, y, right in ((-over, 0.0, (1, 0)), (w + over, d, (-1, 0))):
        o, r, u, n = facade(frame, x, y, eave, right)
        low = o + n * over - u * (over * tan)                       # the slab's lower edge, out over the wall
        slab = (low, r, u * sin - n * cos, u * cos + n * sin)        # x along the eave, y up the slope, z off it
        b.box((0, 0, 0), (w + 2 * over, (d / 2 + over) / cos, thick), tiles, slab)
        b.box((0, -.02, -.1), (w + 2 * over, .1, .0), zinc, slab)    # gutter under the lower edge
        b.box((over + .15, -eave, -.01), (over + .23, -over * tan, .09), zinc, (o, r, u, n))  # downpipe on the wall
    top = ridge + thick / cos
    b.box((-over, d / 2 - .13, top - .1), (w + over, d / 2 + .13, top + .05), tiles, frame)
    return ridge


def chimney(b, frame, x, y, z0, z1, side=.6):
    """A brick stack with a stone cap and two clay pots."""
    h = side / 2
    b.box((x - h, y - h, z0), (x + h, y + h, z1), m.scan("brick_wall_001", 1.2, relief=.5), frame)
    b.box((x - h - .06, y - h - .06, z1), (x + h + .06, y + h + .06, z1 + .08), m.paint("#b9b2a4", .8), frame)
    for dx in (-.14, .14):
        b.box((x + dx - .08, y - .08, z1 + .08), (x + dx + .08, y + .08, z1 + .34), m.paint("#a5532f", .8), frame)


def mansard(b, frame, x0, y0, x1, y1, z0, rise, inset, slate, lift=.9):
    """A mansard: four steep slate faces in from the cornice, and a low hipped roof over them."""
    z1, mid = z0 + rise, (y0 + y1) / 2
    low = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    up = [(x0 + inset, y0 + inset), (x1 - inset, y0 + inset), (x1 - inset, y1 - inset), (x0 + inset, y1 - inset)]
    for i in range(4):
        j = (i + 1) % 4
        b.poly([at(frame, *low[i], z0), at(frame, *low[j], z0), at(frame, *up[j], z1), at(frame, *up[i], z1)], slate)
    reach = mid - up[0][1]                                            # the hip ends as far in as it is deep
    r0, r1 = at(frame, up[0][0] + reach, mid, z1 + lift), at(frame, up[1][0] - reach, mid, z1 + lift)
    u = [at(frame, *corner, z1) for corner in up]
    for face in ([u[0], u[1], r1, r0], [u[1], u[2], r1], [u[2], u[3], r0, r1], [u[3], u[0], r0]):
        b.poly(face, slate)
    return z1 + lift


def dormer(b, wall_frame, x, trim, width=1.3, foot=.5, head=2.2):
    """A dormer standing on a mansard face, in the frame of the wall under it (y from the cornice). Its front
    is the wall's own plane: flush with the slope at its foot, proud of it at its head."""
    h = width / 2
    b.box((x - h, foot, -1.7), (x + h, head, .02), trim, wall_frame)
    b.box((x - h - .1, head, -1.8), (x + h + .1, head + .1, .14), m.paint(ZINC, .5, .4), wall_frame)
    front = (wall_frame[0] + wall_frame[3] * .02, *wall_frame[1:])
    window(b, front, (x - h + .16, foot + .18, x + h - .16, head - .14), depth=-.02, sill=False)
