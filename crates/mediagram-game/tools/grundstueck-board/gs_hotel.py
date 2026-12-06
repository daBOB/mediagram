"""The hotel that replaces a Grundstück plot's houses: a town hotel of a stone ground storey, three plastered
storeys with balconies and a slate mansard, its entrance under a canopy in the middle of the front.

It stands in its ground frame with its front-left corner at the origin: x along the front, y to the back.
"""
import gs_materials as m
import gs_scene
from gs_facade import IN, IRON, STONE, awning, balcony, door, surround, wall, window
from gs_mesh import Builder, at, facade, sides, turning
from gs_roof import chimney, dormer, mansard

GROUND, STOREY = 4.2, 3.3


def _joints(b, f, length, openings, top, step=.5):
    """The level joints of a rusticated ground storey: thin dark lines, broken where an opening is."""
    line = m.paint("#b9ab8d", .9)
    for i in range(1, int(top / step)):
        y, x = i * step, 0.0
        for x0, y0, x1, y1 in sorted(q for q in openings if q[1] < y < q[3]) + [(length, 0, length, 0)]:
            if x0 - .16 > x:
                b.box((x, y, IN), (x0 - .16, y + .03, .012), line, f)
            x = x1 + .16


def _entrance(b, coll, f, cx, stone):
    """Steps, a glazed double door under a striped marquee on two posts, and a shrub in a stone tub either side."""
    b.box((cx - 2.3, 0, IN), (cx + 2.3, .16, 2.3), stone, f)
    b.box((cx - 1.95, .16, IN), (cx + 1.95, .32, 1.7), stone, f)
    door(b, f, (cx - 1.1, .32, cx + 1.1, 3.3), "#2f3a33", glazed=True)
    iron = m.paint(IRON, .45, .7)
    awning(b, f, cx - 1.9, cx + 1.9, 4.05, reach=2.7, drop=.55)         # narrower than the gap between the awnings
    for x in (cx - 1.9, cx + 1.82):
        b.box((x, 0, 2.6), (x + .08, 3.46, 2.68), iron, f)
    for x in (cx - 3.15, cx + 3.15):
        b.box((x - .38, 0, .35), (x + .38, .55, 1.11), stone, f)
        if "shrub" in gs_scene._library:
            spot = f[0] + f[1] * x + f[3] * .73
            gs_scene.stand(coll, "shrub", spot.x, spot.y, 1.15, z=.5)


def hotel(coll, frame, name="hotel", w=22.0, d=13.0, bays=7, side_bays=4, storeys=3, flag="#f2f0ea"):
    """One hotel. `flag` is the colour of the flag on its roof; who owns the hotel is not shown on the building,
    since one picture of it serves every player."""
    b = Builder(name)
    stone = m.scan("white_stucco", 2.5, tint="#e2d3b3", relief=.3, depth=.008, grime=True)
    render = m.scan("white_stucco", 2.5, tint="#f4e7c6", relief=.3, depth=.008)
    trim = m.scan("white_stucco", 2.5, tint="#f5efe1", relief=.2, depth=.005)
    top = GROUND + storeys * STOREY
    for i, (x, y, right, length) in enumerate(sides(0, 0, w, d)):
        count = bays if i % 2 == 0 else side_bays
        bay = length / count
        centres = [bay * (k + .5) for k in range(count)]
        low, upper = facade(frame, x, y, 0, right), facade(frame, x, y, GROUND, right)
        entrance = centres[count // 2] if i == 0 else None
        tall = [(c - .95, .9, c + .95, 3.4) for c in centres if c != entrance]
        cut = tall + ([(entrance - 1.1, .32, entrance + 1.1, 3.3)] if entrance else [])
        wall(b, low, length, GROUND, cut, stone)
        _joints(b, low, length, cut, GROUND - .3)
        for q in tall:
            window(b, low, q, bars=(1, 2))
            if i == 0:                         # on the front only: seen from the south, side awnings read as flags
                awning(b, low, q[0] - .12, q[2] + .12, 3.62)
        if entrance:
            _entrance(b, coll, low, entrance, m.paint(STONE, .85))
        french = [(c - .62, j * STOREY + .25, c + .62, j * STOREY + 2.45) for j in range(storeys) for c in centres]
        wall(b, upper, length, storeys * STOREY, french, render)
        for q in french:
            window(b, upper, q, bars=(1, 2), sill=False)
            surround(b, upper, q, trim)
        for j in range(storeys):                                       # a band at every floor line
            b.box((-.06, j * STOREY - .14, IN), (length + .06, j * STOREY + .06, .1), trim, upper)
        b.box((-.32, storeys * STOREY - .32, IN), (length + .32, storeys * STOREY, .36), trim, upper)   # cornice
        b.box((-.2, storeys * STOREY - .5, IN), (length + .2, storeys * STOREY - .32, .2), trim, upper)
        if i == 0:                                                     # one long balcony over the entrance
            balcony(b, upper, bay * (count // 2 - 1) + .35, bay * (count // 2 + 2) - .35, .25, reach=1.2)
        for k, c in enumerate(centres):                                # and single ones in a pattern
            for j in range(storeys):
                lone = (i == 0 and j == 1 and k % 2 == 0) or (i == 0 and j == 2 and k == count // 2) \
                    or (i in (1, 3) and j == 0 and 0 < k < count - 1)
                if lone:
                    balcony(b, upper, c - 1.0, c + 1.0, j * STOREY + .25, reach=.8)
        attic = facade(frame, x, y, top, right)
        for c in centres:
            dormer(b, attic, c, trim)
    slate = m.scan("roof_slates_03", 1.8, tint="#8a8d93", relief=.8, depth=.02)
    peak = mansard(b, frame, -.25, -.25, w + .25, d + .25, top, 3.0, 1.25, slate)
    for x in (w * .2, w * .8):
        for y in (d * .36, d * .64):
            chimney(b, frame, x, y, top + 2.6, peak + .9, side=.75)
    pole = at(frame, w / 2, d / 2, peak - .05)
    turning("flagpole_" + name, [(.05, 0), (.04, 4.5), (.09, 4.5), (.09, 4.6)], m.paint("#e9e6df", .4), coll, pole, 12)
    cloth, a = m.paint(flag, .8), at(frame, w / 2 + .05, d / 2, peak + 3.1)
    ex, ez = frame[1], frame[3]
    quad = [a, a + ex * 2.1, a + ex * 2.1 + ez * 1.3, a + ez * 1.3]
    b.poly(quad, cloth)
    b.poly([p + frame[2] * .01 for p in reversed(quad)], cloth)
    return b.object(coll)
