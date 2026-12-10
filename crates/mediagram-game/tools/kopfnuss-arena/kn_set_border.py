"""The border crossing (Grenzfall): a country road at dusk, a customs booth with its light on, and a striped barrier
boom across the road with a country's outline hung on it. The round's country is on its card: the outline on the
boom is nobody's in particular."""
import math
import random

from mathutils import Vector

from kn_common import add_sphere, box, cylinder, place, prism, pydata, tube
from kn_dressing import beat, cyclorama, merge, row, spots
from kn_lighting import light
from kn_set_pyramid import _label

WORLD = {"ambient": "#e7b9a0", "strength": .22, "reflections": .4}
PIVOT = Vector((-5.0, 2.0, 1.25))  # the boom's hinge, on its post left of the road
BOOM = 10.4
SPOTS = row(-1.4, .05, 8, 1.75, .12)


def _land(root, geo, M, rng):
    box("Meadow", (0, 14, -.1), (90, 60, .2), M["meadow"], geo, root, 0, tex=.4)
    box("Road", (0, 10, 0), (8, 48, .1), M["asphalt"], geo, root, 0, tex=.5)
    for y in range(-12, 34, 3):
        if abs(y - PIVOT.y) > 1.5:
            box("RoadDash", (0, y, .055), (.16, 1.5, .01), M["roadPaint"], geo, root, 0, tex=.2)
    for side in (-1, 1):
        box("RoadEdge", (side * 3.8, 10, .055), (.14, 48, .01), M["roadPaint"], geo, root, 0, tex=.2)
    box("StopLine", (2.0, PIVOT.y - 1.0, .055), (3.6, .35, .01), M["roadPaint"], geo, root, 0)
    cyclorama("DuskSky", 58, math.radians(8), math.radians(172), 34, M["duskSky"], geo, root, z=-1, tex=.15)
    verts, faces = [], []
    for k in range(7):  # hills on the horizon, behind the trees and inside the sky
        add_sphere(verts, faces, (-36 + k * 12 + rng.uniform(-3, 3), 40 + rng.uniform(-2, 2), -2),
                   (rng.uniform(9, 14), 6, rng.uniform(4, 7)), 16)
    place("FarHills", pydata("FarHills", verts, faces), M["pine"], geo, root, smooth=True, tex=.15)
    for k in range(26):  # pines along both sides of the road, thinning towards the camera
        side = -1 if k % 2 else 1
        x, y = side * rng.uniform(7, 24), rng.uniform(9, 34)
        if side > 0 and abs(x - 8.5) < 3 and y < 8:
            continue
        h = rng.uniform(5, 9)
        cylinder("PineTrunk", (x, y, .6), .18, 1.2, M["bark"], geo, root, 8)
        for tier in range(3):
            cylinder("PineTier", (x, y, 1.0 + h * (.18 + tier * .25)), h * (.32 - tier * .07), h * .42, M["pine"], geo, root, 12, .03, tex=.4)


def _booth(root, geo, M):
    x, y = 8.6, 4.4
    box("BoothBody", (x, y, 1.35), (3.2, 2.6, 2.7), M["boothWall"], geo, root, .05)
    box("BoothRoof", (x, y, 2.86), (4.4, 3.8, .26), M["boothRoof"], geo, root, .04)
    box("BoothBand", (x, y, 2.66), (4.2, 3.6, .14), M["signalRed"], geo, root, .02)
    box("BoothWindow", (x - .2, y - 1.31, 1.65), (2.0, .04, 1.0), M["windowGlow"], geo, root, 0)
    box("BoothSill", (x - .2, y - 1.4, 1.1), (2.3, .2, .1), M["boothRoof"], geo, root, .02)
    box("BoothDoor", (x + 1.61, y + .3, 1.05), (.04, .9, 2.0), M["boothRoof"], geo, root, 0)
    box("SignBoard", (x, y - 1.0, 3.38), (2.6, .12, .8), M["boothWall"], geo, root, .03)
    _label("ZollSign", "ZOLL", (x, y - 1.07, 3.2), .55, M["ink"], geo, root)
    tube("FloodMast", [(-6.2, 4.5, 0), (-6.2, 4.5, 6.4), (-5.2, 4.0, 6.8)], .09, M["steel"], geo, root, sides=10)
    box("FloodLamp", (-5.0, 3.9, 6.7), (.7, .5, .3), M["windowGlow"], geo, root, .03)


def _barrier(root, geo, M):
    box("BarrierPost", (PIVOT.x, PIVOT.y, .55), (.45, .45, 1.1), M["boothWall"], geo, root, .03)
    box("BarrierHousing", (PIVOT.x, PIVOT.y, 1.05), (.7, .6, .5), M["signalRed"], geo, root, .04)
    rest = PIVOT.x + BOOM - .3
    box("BoomRest", (rest, PIVOT.y, .5), (.16, .16, 1.0), M["boothWall"], geo, root, .02)
    for dx in (-.14, .14):
        box("BoomRestFork", (rest + dx, PIVOT.y, 1.12), (.05, .14, .26), M["steel"], geo, root, 0)
    parts = [box("BoomArm", PIVOT + Vector((BOOM / 2, 0, .02)), (BOOM, .22, .2), M["boomStripes"], geo, root, 0),
             box("BoomWeight", PIVOT + Vector((-.45, 0, .02)), (.9, .32, .34), M["ink"], geo, root, 0)]
    sign = PIVOT + Vector((5.2, 0, 1.2))  # on a short post on top of the boom, over the players' heads
    parts.append(tube("SignPost", [PIVOT + Vector((5.2, 0, .1)), sign], .05, M["steel"], geo, root, sides=8))
    disc = cylinder("SignDisc", sign, .7, .05, M["boothWall"], geo, root, 48)
    disc.rotation_euler.x = math.pi / 2
    shape = [(sign.x + math.cos(a) * r, sign.z + math.sin(a) * r * .9) for a, r in  # an invented country
             ((math.tau * k / 40, .46 * (1 + .2 * math.sin(3 * math.tau * k / 40 + 1) + .1 * math.cos(5 * math.tau * k / 40)))
              for k in range(40))]
    parts += [disc, prism("SignCountry", shape, sign.y - .045, sign.y - .02, M["countryGreen"], geo, root)]
    boom = merge("BorderBeatBoom", parts, geo, root, PIVOT)
    # the beat: the boom swings up, waits a breath, and comes down again
    beat("Border", boom, "rotation_euler", [(0, (0, 0, 0)), (.55, (0, -1.2, 0)), (.85, (0, -1.2, 0)), (1.5, (0, 0, 0))])


def build(root, geo, fxc, lights, M):
    rng = random.Random(9)
    _land(root, geo, M, rng)
    _booth(root, geo, M)
    _barrier(root, geo, M)
    spots("Border", SPOTS, geo, root)
    light("LGT_Border_Sun", lights, (-34, 44, 7), "#ffb070", 16000, 10, (0, 0, 1))
    light("LGT_Border_Sky", lights, (2, -20, 13), "#c8b8ff", 4200, 16, (0, 2, 1))
    light("LGT_Border_Flood", lights, (-5.0, 3.8, 6.4), "#ffe2b0", 2200, .4, (-.5, 1.5, 0), "SPOT", 75)
    light("LGT_Border_Booth", lights, (8.4, 3.0, 1.7), "#ffd28a", 300, 1.5, (6, -2, 0))
