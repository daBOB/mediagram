"""A plain building of the Grundstück town, for the special fields: plastered walls with rows of windows on every
side, a door in the middle of the front, a cornice, and a gable, hipped or flat roof.

It stands in its ground frame (see gs_mesh) with its front-left corner at the origin: x along the front, y to the
back. `block` returns the Builder and the height of its eaves, so a caller can add a tower or a canopy to it.
"""
import math

import gs_materials as m
from gs_facade import IN, door, wall, window
from gs_mesh import Builder, facade, sides
from gs_roof import gable, mansard

PLINTH = .3


def _row(length, spacing):
    count = max(1, int(length / spacing))
    return [length * (k + .5) / count for k in range(count)]


def block(name, frame, w, d, storeys, floor=3.2, ground=None, plaster="#efe6d2", base=None, spacing=3.2,
          win=(1.2, 1.7), bars=(1, 2), entry="#3d5c47", entry_w=1.8, roof="hip", tiles="clay_roof_tiles",
          pitch=38.0, trim="#f3ede0"):
    """The building's walls and roof in a Builder named `name`. `ground` is the ground storey's height (default
    `floor`), `base` a material for the ground storey's walls (default the plaster), `roof` one of gable, hip, flat.
    """
    b = Builder(name)
    render = m.scan("white_stucco", 2.5, tint=plaster, relief=.3, depth=.008, grime=True)
    trim_mat = m.scan("white_stucco", 2.5, tint=trim, relief=.2, depth=.005)
    ground = ground or floor
    height = ground + (storeys - 1) * floor
    b.box((-.05, -.05, 0), (w + .05, d + .05, PLINTH), m.paint("#b9b2a4", .85), frame)
    for i, (x, y, right, length) in enumerate(sides(0, 0, w, d)):
        f = facade(frame, x, y, PLINTH, right)
        centres = _row(length, spacing)
        entrance = centres[len(centres) // 2] if i == 0 and entry else None
        ww, wh = win
        lower, upper = [], []
        for s in range(storeys):
            z, fh = (0.0, ground) if s == 0 else (ground + (s - 1) * floor, floor)
            for c in centres:
                if s == 0 and c == entrance:
                    continue
                (lower if s == 0 else upper).append((c - ww / 2, z + fh * .28, c + ww / 2, z + fh * .28 + min(wh, fh * .62)))
        gate = [(entrance - entry_w / 2, 0.0, entrance + entry_w / 2, min(2.7, ground - .4))] if entrance else []
        if base:
            wall(b, f, length, ground, lower + gate, base)
            up = facade(frame, x, y, PLINTH + ground, right)
            wall(b, up, length, height - ground, [(q[0], q[1] - ground, q[2], q[3] - ground) for q in upper], render)
            for q in upper:
                window(b, up, (q[0], q[1] - ground, q[2], q[3] - ground), bars=bars)
            b.box((-.08, -.12, IN), (length + .08, .1, .14), trim_mat, up)        # the band over the ground storey
        else:
            wall(b, f, length, height, lower + upper + gate, render)
            for q in upper:
                window(b, f, q, bars=bars)
        for q in lower:
            window(b, f, q, bars=bars)
        if gate:
            door(b, f, gate[0], entry, glazed=True)
        b.box((-.2, height - .35, IN), (length + .2, height, .28), trim_mat, f)                  # cornice
    eave = PLINTH + height
    if roof == "gable":
        mat = m.scan(tiles, 1.6, relief=.9, depth=.04)
        ridge = gable(b, frame, w, d, eave, pitch, mat)
        for x, y, right, length in sides(0, 0, w, d)[1::2]:
            o, r, u, n = facade(frame, x, y, eave, right)
            b.poly([o, o + r * length, o + r * (length / 2) + u * (ridge - eave)], render)
    elif roof == "hip":
        reach = d / 2 + .3
        tan = math.tan(math.radians(pitch))
        slate = "slate" in tiles
        mat = m.scan(tiles, 1.8 if slate else 1.6, tint="#8a8d93" if slate else None, relief=.9, depth=.03)
        mansard(b, frame, -.3, -.3, w + .3, d + .3, eave, reach * .5 * tan, reach * .5, mat, lift=reach * .5 * tan * .98)
    else:                                                       # flat: a felt roof inside a parapet
        b.box((0, 0, eave - .05), (w, d, eave + .05), m.paint("#4a4b4d", .95), frame)
        for x0, y0, x1, y1 in ((-.15, -.15, w + .15, .25), (-.15, d - .25, w + .15, d + .15),
                               (-.15, .25, .25, d - .25), (w - .25, .25, w + .15, d - .25)):
            b.box((x0, y0, eave - .1), (x1, y1, eave + .7), trim_mat, frame)
    return b, eave
