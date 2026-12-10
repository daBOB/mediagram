"""The orchard (Spruchreif): a white iron glasshouse on terracotta tiles, three pear trees trained flat along its
back wall. Each pear carries a paper tag, a proverb half; when one is ripe it drops into the basket."""
import math
import random

from mathutils import Vector

from kn_common import add_sphere, box, cylinder, place, pydata, tube
from kn_dressing import beat, merge, row, spots
from kn_lighting import light
from kn_pipes import lathe

WORLD = {"ambient": "#eaf4ee", "strength": .45, "reflections": .6}
HALF, WALL, RISE, BACK = 16.0, 3.2, 6.0, 8.6  # glasshouse half width, side wall height, vault rise, back wall
TREES, TREE_Y, ARMS = (-8.0, 0.0, 8.0), 7.7, (1.4, 2.6, 3.8, 5.0)
BASKET = Vector((1.7, 6.3, 0))
DROP = Vector((2.0, TREE_Y - .25, ARMS[0] - .62 - .18 * (2.0 / 3.2) ** 2))  # the pear that drops: under the middle tree's lowest arm
SPOTS = row(-3.0, 0, 8, 1.75, .15)


def _glasshouse(root, geo, M):
    def vault(a):
        return HALF * math.cos(a), WALL + RISE * math.sin(a)
    for y in (-6.0, -2.0, 2.0, 6.0, BACK - .2):
        tube("GlassRib", [(vault(a)[0], y, vault(a)[1]) for a in (math.pi * k / 40 for k in range(41))], .1, M["whiteIron"], geo, root)
    for k in range(1, 6):
        x, z = vault(math.pi * k / 6)
        tube("GlassPurlin", [(x, -8, z), (x, BACK, z)], .06, M["whiteIron"], geo, root)
    for side in (-1, 1):
        tube("GlassEave", [(side * HALF, -8, WALL), (side * HALF, BACK, WALL)], .09, M["whiteIron"], geo, root)
        for y in range(-6, 9, 2):
            tube("GlassMullion", [(side * HALF, y, 0), (side * HALF, y, WALL)], .05, M["whiteIron"], geo, root)
        box("OutsideSide", (side * (HALF + 1.5), 0, 6), (.1, 20, 14), M["daySky"], geo, root, 0, tex=.15)
    box("BackSill", (0, BACK, .45), (2 * HALF, .5, .9), M["brick"], geo, root, .03, tex=.4)
    for x in range(-14, 15, 2):
        top = WALL + RISE * math.sin(math.acos(max(-1, min(1, x / HALF))))
        tube("BackMullion", [(x, BACK, .9), (x, BACK, top)], .05, M["whiteIron"], geo, root)
    for z in (WALL, 6.4):
        span = HALF * math.cos(math.asin(min(1, (z - WALL) / RISE))) if z > WALL else HALF
        tube("BackTransom", [(-span, BACK, z), (span, BACK, z)], .06, M["whiteIron"], geo, root)
    box("OutsideBack", (0, BACK + 1.2, 6), (36, .1, 14), M["daySky"], geo, root, 0, tex=.2)
    box("TileFloor", (0, .3, -.1), (2 * HALF, 17.6, .2), M["terracotta"], geo, root, 0, tex=.6)


def _pear(verts, faces, at):
    """A pear: a round bottom, a narrower shoulder, a small top."""
    add_sphere(verts, faces, at, (.27, .27, .27), 16)
    add_sphere(verts, faces, at + Vector((0, 0, .2)), (.2, .2, .22), 14)
    add_sphere(verts, faces, at + Vector((0, 0, .38)), (.11, .11, .13), 10)


def _tree(root, geo, M, x, rng, skip=None):
    tube("EspalierTrunk", [(x, TREE_Y, 0), (x + .05, TREE_Y, 2.0), (x, TREE_Y, ARMS[-1] + .2)], .13, M["bark"], geo, root)
    leaves, pears, tags = ([], []), ([], []), []
    for z in ARMS:
        for side in (-1, 1):
            arm = [(x + side * t, TREE_Y, z - .18 * (t / 3.2) ** 2) for t in (0, 1.1, 2.2, 3.2)]  # the tips droop a little
            tube("EspalierArm", arm, .07, M["bark"], geo, root)
            for t in [k * .32 for k in range(1, 11)]:
                at = Vector((x + side * t, TREE_Y + rng.uniform(-.3, -.1), z + rng.uniform(.0, .25) - .18 * (t / 3.2) ** 2))
                add_sphere(*leaves, at, (rng.uniform(.18, .26), .1, rng.uniform(.1, .15)), 8)
            for t in (.9, 2.3):
                t += rng.uniform(-.25, .25)
                hang = Vector((x + side * t, TREE_Y - .25, z - .62 - .18 * (t / 3.2) ** 2))
                if skip and (hang - skip).length < .5 or not skip and rng.random() < .2:
                    continue  # the ripe one is built apart; here and there a pear has already gone
                _pear(*pears, hang)
                tube("PearStalk", [hang + Vector((0, 0, .5)), hang + Vector((0, .2, .66))], .025, M["bark"], geo, root)
                tags.append(box("PearTag", hang + Vector((.36, -.06, .02)), (.5, .02, .32), M["tag"], geo, root, 0))
    place("EspalierLeaves", pydata("EspalierLeaves", *leaves), M["leaf"], geo, root, smooth=True)
    place("EspalierPears", pydata("EspalierPears", *pears), M["pear"], geo, root, smooth=True)
    for tag in tags:
        tag.rotation_euler.z = rng.uniform(-.25, .25)


def _beds(root, geo, M, rng):
    for side in (-1, 1):
        box("RaisedBed", (side * 12.6, .4, .3), (4.6, 12, .6), M["brick"], geo, root, .03, tex=.5)
        box("BedSoil", (side * 12.6, .4, .6), (4.2, 11.6, .06), M["soil"], geo, root, 0, tex=.4)
        verts, faces = [], []
        for k in range(18):
            add_sphere(verts, faces, (side * 12.6 + rng.uniform(-1.6, 1.6), rng.uniform(-5, 5.8), .7), (.42, .42, .3), 10)
        place("BedPlants", pydata("BedPlants", verts, faces), M["leafDeep"], geo, root, smooth=True, tex=.5)
        pot = cylinder("ClayPot", (side * 8.6, -6.4, .45), .55, .9, M["potClay"], geo, root, 32, .7)
        verts, faces = [], []
        add_sphere(verts, faces, pot.location + Vector((0, 0, 1.05)), (.75, .75, .7), 16)
        place("PotShrub", pydata("PotShrub", verts, faces), M["leaf"], geo, root, smooth=True)


def _basket(root, geo, M):
    basket = lathe("PearBasket", [(.02, .02), (.55, .02), (.72, .7), (.66, .72), (.5, .1), (.02, .1)], M["wicker"], geo, root, 40)
    basket.location = BASKET
    verts, faces = [], []
    for dx, dy in ((-.2, .1), (.18, -.08), (0, .22)):
        _pear(verts, faces, BASKET + Vector((dx, dy, .42)))
    place("BasketPears", pydata("BasketPears", verts, faces), M["pear"], geo, root, smooth=True)
    # the beat: the ripe pear drops into the basket, then hangs ripe again on its branch
    verts, faces = [], []
    _pear(verts, faces, DROP)
    pear = merge("OrchardBeatPear", [place("RipePear", pydata("RipePear", verts, faces), M["pear"], geo, root, smooth=True)],
                 geo, root, DROP)
    into = BASKET + Vector((-.1, .05, .45))
    beat("Orchard", pear, "location", [(0, DROP), (.5, into, "CONSTANT"), (1.2, DROP)])


def build(root, geo, fxc, lights, M):
    rng = random.Random(5)
    _glasshouse(root, geo, M)
    for x in TREES:
        _tree(root, geo, M, x, rng, DROP if x == 0 else None)
    _beds(root, geo, M, rng)
    _basket(root, geo, M)
    spots("Orchard", SPOTS, geo, root)
    light("LGT_Orchard_Sun", lights, (20, -6, 22), "#fff1d6", 16000, 2, (0, 2, 0))  # small: the bars cast crisp shadows
    light("LGT_Orchard_Sky", lights, (-6, -16, 14), "#d6ecff", 3800, 14, (0, 2, 2))
    light("LGT_Orchard_Back", lights, (0, BACK - 1, 9), "#fff6e6", 1400, 10, (0, 4, 2))
