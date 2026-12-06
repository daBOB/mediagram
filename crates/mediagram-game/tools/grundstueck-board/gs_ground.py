"""The ground of the Grundstück town: the street with its fields, pavements, lawns, and what stands on a plot
besides its buildings and plants (fences, survey stakes, a shed, a fountain).

All in world metres. Layers are stacked a centimetre or more apart, so no two share a plane.
"""
import gs_materials as m
from gs_mesh import turning

WOOD = "#6f4f37"


def lawn(stripes=0.0):
    """A plot's mown lawn; with no stripes, the rougher grass of the land around the plots."""
    return m.grass(stripes) if stripes else m.grass(meadow=True)


def street(b, x0, x1, bands, half=3.5, walk=2.5):
    """A street along x, centred on y = 0. `bands` are the x of the pale sett bands that part it into fields."""
    b.box((x0, -half, -.2), (x1, half, .03), m.scan("asphalt_04", 4.0, tint="#77777a", relief=.4, depth=.01))
    setts = m.scan("cobblestone_floor_08", 1.5, relief=.9, depth=.03)
    for x in bands:
        b.box((x - .5, -half, -.1), (x + .5, half, .045), setts)
    for side in (1, -1):
        for near, far, top, mat in ((half, half + .2, .16, m.paint("#bfbab0", .85)),
                                    (half + .2, half + walk, .14, m.scan("concrete_pavement", 2.4, tint="#cfcfcd", relief=.5, depth=.01))):
            lo, hi = sorted((side * near, side * far))
            b.box((x0, lo, -.2), (x1, hi, top), mat)


def _band(b, xa, ya, xb, yb, width, top, mat):
    """A band `width` metres wide just inside the rectangle (xa, ya)-(xb, yb), as four boxes that do not overlap."""
    b.box((xa, ya, -.2), (xb, ya + width, top), mat)
    b.box((xa, yb - width, -.2), (xb, yb, top), mat)
    b.box((xa, ya + width, -.2), (xa + width, yb - width, top), mat)
    b.box((xb - width, ya + width, -.2), (xb, yb - width, top), mat)


def ring_road(b, x0, y0, x1, y1, cuts, half=3.5, walk=2.5):
    """A closed loop of four streets whose middles run round the rectangle (x0, y0)-(x1, y1): asphalt with a pale
    sett band across it at every field boundary (`cuts`: distances from the side's lower end), a kerb and a
    pavement on both sides. The west-east streets run through the crossings, the others end at them, so nothing
    overlaps."""
    asphalt = m.scan("asphalt_04", 4.0, tint="#77777a", relief=.4, depth=.01)
    setts = m.scan("cobblestone_floor_08", 1.5, relief=.9, depth=.03)
    kerb = m.paint("#bfbab0", .85)
    pave = m.scan("concrete_pavement", 2.4, tint="#cfcfcd", relief=.5, depth=.01)
    for k, mat in enumerate((asphalt, setts, kerb, pave), 1):
        mat["street"] = k                     # build_town --streets draws each surface in its own value
    h = half
    for y in (y0, y1):
        b.box((x0 - h, y - h, -.2), (x1 + h, y + h, .03), asphalt)
        for cut in cuts:
            b.box((x0 + cut - .5, y - h, -.1), (x0 + cut + .5, y + h, .045), setts)
    for x in (x0, x1):
        b.box((x - h, y0 + h, -.2), (x + h, y1 - h, .03), asphalt)
        for cut in cuts:
            b.box((x - h, y0 + cut - .5, -.1), (x + h, y0 + cut + .5, .045), setts)
    out, cut = h + walk, h + .2
    _band(b, x0 - cut, y0 - cut, x1 + cut, y1 + cut, .2, .16, kerb)
    _band(b, x0 - out, y0 - out, x1 + out, y1 + out, walk - .2, .14, pave)
    _band(b, x0 + h, y0 + h, x1 - h, y1 - h, .2, .16, kerb)
    _band(b, x0 + cut, y0 + cut, x1 - cut, y1 - cut, walk - .2, .14, pave)


def shed(b, x, y, w=2.6, d=2.0):
    """A garden shed: planked walls, a painted door to the south, a dark felt roof."""
    b.box((x, y, 0), (x + w, y + d, 2.05), m.scan("brown_planks_05", 1.4, relief=.6))
    b.box((x - .15, y - .15, 2.05), (x + w + .15, y + d + .15, 2.15), m.paint("#3b3d40", .9))
    b.box((x + .3, y - .02, 0), (x + 1.1, y, 1.9), m.paint("#4f6b57", .6))


def beds(b, x0, y0, x1, y1, rows=4):
    """A kitchen garden: dark soil with rows of greens."""
    b.box((x0, y0, 0), (x1, y1, .06), m.paint("#3a2a1e", 1.0))
    step = (y1 - y0) / rows
    for i in range(rows):
        b.box((x0 + .2, y0 + step * (i + .3), .06), (x1 - .2, y0 + step * (i + .7), .3), m.foliage())


def fence(b, x0, y0, x1, y1, height=1.0):
    """A post-and-rail fence along a level or upright line on the map."""
    wood = m.paint(WOOD, .75)
    along_x = abs(x1 - x0) >= abs(y1 - y0)
    length = (x1 - x0) if along_x else (y1 - y0)
    count = max(1, round(abs(length) / 2.2))
    for i in range(count + 1):
        x, y = (x0 + length * i / count, y0) if along_x else (x0, y0 + length * i / count)
        b.box((x - .05, y - .05, 0), (x + .05, y + .05, height), wood)
    for z in (height * .45, height * .88):
        lo, hi = (min(x0, x1), y0 - .02), (max(x0, x1), y0 + .02)
        if not along_x:
            lo, hi = (x0 - .02, min(y0, y1)), (x0 + .02, max(y0, y1))
        b.box((*lo, z - .05), (*hi, z + .05), wood)


def stakes(b, corners, height=.9):
    """Survey stakes with red heads and a string between them: an unbuilt plot."""
    white, red = m.paint("#e8e4da", .7), m.paint("#c8372d", .6)
    for x, y in corners:
        b.box((x - .03, y - .03, 0), (x + .03, y + .03, height - .15), white)
        b.box((x - .035, y - .035, height - .15), (x + .035, y + .035, height), red)
    for (ax, ay), (bx, by) in zip(corners, corners[1:] + corners[:1]):
        lo, hi = (min(ax, bx) - .006, min(ay, by) - .006), (max(ax, bx) + .006, max(ay, by) + .006)
        b.box((*lo, height - .25), (*hi, height - .238), white)


def sign(b, x, y, colour="#f2f0ea"):
    """A plot's sign by the pavement: a post and an enamel plate with a dark rim, no words."""
    b.box((x - .04, y - .04, 0), (x + .04, y + .04, 1.7), m.paint("#3a3d42", .5, .6))
    b.box((x - .42, y - .07, 1.15), (x + .42, y - .04, 1.75), m.paint("#2d3035", .5))
    b.box((x - .38, y - .08, 1.19), (x + .38, y - .07, 1.71), m.paint(colour, .35))


def fountain(coll, x, y, tag=""):
    """A round stone basin with water in it and a two-bowl column in the middle."""
    stone = m.paint("#cbc3b2", .75)
    turning("fountain_basin" + tag, [(2.6, 0), (2.7, .1), (2.6, .5), (2.65, .6), (2.3, .6), (2.3, .2)], stone, coll, (x, y, 0))
    turning("fountain_water" + tag, [(2.3, .1), (2.3, .47)], m.water(), coll, (x, y, 0))
    turning("fountain_column" + tag, [(.4, .1), (.32, 1.0), (1.0, 1.25), (1.05, 1.36), (.3, 1.3), (.22, 2.0), (.55, 2.15),
                                (.58, 2.22), (.1, 2.2), (.07, 2.6)], stone, coll, (x, y, 0))
