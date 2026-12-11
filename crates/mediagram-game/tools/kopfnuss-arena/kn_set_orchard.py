"""Spruchreif's stage in the studio arena: a pear tree in a clay pot, bent over the riser, with two giant pears on
its bough. Each carries a paper tag, a proverb half; the ripe one drops into the basket under it."""
from mathutils import Vector

import kn_studio
from kn_common import add_sphere, box, cylinder, place, pydata, tube
from kn_beat import beat, merge
from kn_pipes import lathe

WORLD = kn_studio.WORLD
POT = kn_studio.RISER + Vector((-3.6, .4, 0))
BOUGH = [POT + Vector(p) for p in ((0, 0, 1.2), (-.2, 0, 3.2), (.3, 0, 4.9), (1.6, 0, 6.1), (3.8, 0, 6.6), (6.2, 0, 6.3), (7.6, 0, 5.8))]
TWIGS = ((BOUGH[2], Vector((-1.4, 0, 1.3))), (BOUGH[3], Vector((.2, .3, 1.3))), (BOUGH[5], Vector((1.0, -.2, 1.1))))
# a pear's outline, hanging from its stalk: radius and depth, from the bottom up so that its faces look outward
PEAR = ((.02, -3.1), (.3, -3.06), (.66, -2.9), (.9, -2.55), (.96, -2.15), (.86, -1.75), (.64, -1.3), (.44, -.85), (.3, -.4),
        (.16, -.08), (.02, .02))
HANG = (BOUGH[4] + Vector((-.5, -.1, -.25)), BOUGH[5] + Vector((.3, -.1, -.2)))  # where the two pears' stalks leave the bough
BASKET = Vector((HANG[1].x, HANG[1].y, kn_studio.RISER.z))


def _rounded(points, rounds=2):
    """The corners of a line cut off, twice: a bough bends, it does not kink."""
    for _ in range(rounds):
        points = [points[0]] + [a.lerp(b, t) for a, b in zip(points, points[1:]) for t in (.25, .75)] + [points[-1]]
    return points


def _fruit(name, hang, root, geo, M):
    """A pear on its stalk with its tag on a string, as one piece."""
    body = lathe("PearBody", PEAR, M["pear"], geo, root, 32)
    body.location = hang + Vector((0, 0, -.3))
    tag = box("PearTag", hang + Vector((1.3, -.5, -2.0)), (1.3, .04, .85), M["tag"], geo, root, 0)
    tag.rotation_euler = (0, .12, -.2)
    return merge(name, [body,
                        tube("PearStalk", [hang + Vector((0, 0, -.5)), hang + Vector((0, 0, .15))], .06, M["bark"], geo, root, sides=8),
                        tube("TagString", [hang + Vector((.1, -.1, -.4)), hang + Vector((1.05, -.48, -1.6))], .02, M["tag"], geo, root, sides=6),
                        tag], geo, root, hang)


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Orchard", root, geo, lights, M, "ringGreen", radius=6.2)
    pot = lathe("TreePot", [(.02, 0), (1.0, 0), (1.45, 1.6), (1.6, 1.6), (1.6, 1.9), (1.3, 1.9), (1.2, 1.3), (.02, 1.3)], M["potClay"], geo, root, 48)
    pot.location = POT
    cylinder("PotSoil", POT + Vector((0, 0, 1.35)), 1.22, .2, M["soil"], geo, root, 32)
    bough = _rounded(BOUGH)
    tube("TreeBough", bough, .26, M["bark"], geo, root, sides=12)
    for start, reach in TWIGS:
        tube("TreeTwig", [start + Vector((0, 0, -.1)), start + reach], .1, M["bark"], geo, root, sides=8)
    # leaves sit on the upper half of the bough, by turns before and behind it, and at the twigs' ends
    on = [p + Vector((0, .3 if k % 2 else -.3, .4)) for k, p in enumerate(bough[len(bough) // 2::2])]
    on += [start + reach * f + Vector((0, 0, .2)) for start, reach in TWIGS for f in (.6, 1.0)]
    light_green, deep = ([], []), ([], [])
    for k, at in enumerate(on):
        add_sphere(*(deep if k % 3 == 0 else light_green), at, (.85, .3, .5), 12)
    place("TreeLeaves", pydata("TreeLeaves", *light_green), M["leaf"], geo, root, smooth=True)
    place("TreeLeavesDeep", pydata("TreeLeavesDeep", *deep), M["leafDeep"], geo, root, smooth=True)
    _fruit("OrchardPear", HANG[0], root, geo, M)
    ripe = _fruit("OrchardBeatPear", HANG[1], root, geo, M)
    basket = lathe("PearBasket", [(.02, 0), (1.3, 0), (1.75, 1.4), (1.62, 1.44), (1.2, .12), (.02, .12)], M["wicker"], geo, root, 48)
    basket.location = BASKET
    # the beat: the ripe pear drops into the basket and shrinks away there; a new one grows on the bough
    landed = BASKET + Vector((0, 0, 3.55))
    beat("Orchard", ripe, "location", [(0, HANG[1]), (15 / 30, landed), (24 / 30, landed), (26 / 30, HANG[1]), (36 / 30, HANG[1])],
         scale=[(0, (1, 1, 1)), (20 / 30, (1, 1, 1)), (24 / 30, (.001,) * 3), (26 / 30, (.001,) * 3), (36 / 30, (1, 1, 1))])
    kn_studio.rim("Orchard", lights, "#7ed957", 4200)
