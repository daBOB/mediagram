"""Grenzfall's stage in the studio arena: one giant barrier boom across the riser, red and white, with a round
sign on it that shows a country's outline. The round's country is on its card: the outline on the sign is nobody's
in particular."""
import math

from mathutils import Vector

import kn_studio
from kn_common import ball, box, cylinder, prism, ring, tube
from kn_dressing import beat, merge

WORLD = kn_studio.WORLD
PIVOT = kn_studio.RISER + Vector((-5.2, 0, 3.3))  # the boom's hinge, on its post
BOOM = 10.8


def _barrier(root, geo, M):
    foot = kn_studio.RISER
    box("BarrierPost", foot + Vector((-5.2, 0, 1.5)), (1.0, 1.0, 3.0), M["boothWall"], geo, root, .08)
    box("BarrierHousing", foot + Vector((-5.2, 0, 3.1)), (1.6, 1.4, 1.2), M["signalRed"], geo, root, .12)
    ball("BarrierLamp", foot + Vector((-5.2, 0, 3.9)), (.3, .3, .3), M["ringRed"], geo, root)
    box("BoomRest", foot + Vector((5.2, 0, 1.45)), (.4, .9, 2.9), M["boothWall"], geo, root, .05)
    for dy in (-.36, .36):
        box("BoomRestFork", foot + Vector((5.2, dy, 3.1)), (.4, .12, .6), M["steel"], geo, root, 0)
    sign = PIVOT + Vector((BOOM / 2, 0, 2.7))  # on a post on top of the boom, over everybody's head
    parts = [box("BoomArm", PIVOT + Vector((BOOM / 2 - .3, 0, 0)), (BOOM, .5, .5), M["boomStripes"], geo, root, 0),
             box("BoomWeight", PIVOT + Vector((-1.0, 0, 0)), (1.6, .8, .9), M["ink"], geo, root, 0),
             tube("SignPost", [PIVOT + Vector((BOOM / 2, 0, .2)), sign], .1, M["steel"], geo, root, sides=10),
             ring("SignRim", sign, 1.75, .14, M["signalRed"], geo, root, count=64, vertical=True)]
    disc = cylinder("SignDisc", sign, 1.75, .12, M["boothWall"], geo, root, 64)
    disc.rotation_euler.x = math.pi / 2
    shape = [(sign.x + math.cos(a) * r, sign.z + math.sin(a) * r * .9) for a, r in  # an invented country
             ((math.tau * k / 48, 1.12 * (1 + .2 * math.sin(3 * math.tau * k / 48 + 1) + .1 * math.cos(5 * math.tau * k / 48)))
              for k in range(48))]
    parts += [disc, prism("SignCountry", shape, sign.y - .1, sign.y - .05, M["countryGreen"], geo, root)]
    boom = merge("BorderBeatBoom", parts, geo, root, PIVOT)
    # the beat: the boom swings up, waits a breath, and comes down again
    beat("Border", boom, "rotation_euler", [(0, (0, 0, 0)), (.55, (0, -1.1, 0)), (.85, (0, -1.1, 0)), (1.5, (0, 0, 0))])


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Border", root, geo, lights, M, "ringRed", radius=6.4)
    _barrier(root, geo, M)
    kn_studio.rim("Border", lights, "#ff5a36")
