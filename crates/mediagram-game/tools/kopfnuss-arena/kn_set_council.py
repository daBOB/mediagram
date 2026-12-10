"""Letztes Wort's stage in the studio arena: the speaker's tall red chair on its swivel foot, and behind it, on a
brass post, a giant clock that has no hands: the last word has no time limit."""
import math

from mathutils import Vector

import kn_studio
from kn_common import ball, box, cylinder, ring, tube
from kn_dressing import beat, merge

WORLD = kn_studio.WORLD
CHAIR = kn_studio.RISER + Vector((1.5, -.8, 0))
TURN = math.radians(-24)  # turned a little, so its seat and side show
CLOCK = kn_studio.RISER + Vector((-2.3, 1.4, 5.6))  # beside the chair and over it, so neither hides the other
FACE = 2.0                # the clock face's radius


def _clock(root, geo, M):
    foot = Vector((CLOCK.x, CLOCK.y + .25, kn_studio.RISER.z))
    cylinder("ClockFoot", foot + Vector((0, 0, .15)), .9, .3, M["brass"], geo, root, 32)
    tube("ClockPost", [foot, Vector((foot.x, foot.y, CLOCK.z))], .16, M["brass"], geo, root, sides=16)
    case = cylinder("ClockCase", CLOCK + Vector((0, .12, 0)), FACE + .1, .4, M["walnutDark"], geo, root, 64)
    face = cylinder("ClockFace", CLOCK + Vector((0, -.1, 0)), FACE, .06, M["ivory"], geo, root, 64)
    case.rotation_euler.x = face.rotation_euler.x = math.pi / 2
    ring("ClockRim", CLOCK + Vector((0, -.1, 0)), FACE + .08, .14, M["brass"], geo, root, count=64, vertical=True)
    for h in range(12):
        a = math.tau * h / 12
        mark = box("ClockMark", CLOCK + Vector((math.sin(a) * FACE * .8, -.14, math.cos(a) * FACE * .8)),
                   (.13, .03, .46 if h % 3 == 0 else .26), M["ink"], geo, root, 0)
        mark.rotation_euler.y = a
    ball("ClockBoss", CLOCK + Vector((0, -.16, 0)), (.14, .07, .14), M["brass"], geo, root)  # where the hands would be


def _chair(root, geo, M):
    """The speaker's chair, unbevelled so it turns as one piece."""
    parts = [box("ChairSeat", CHAIR + Vector((0, 0, 1.35)), (2.3, 2.2, .5), M["velvetRed"], geo, root, 0),
             box("ChairBack", CHAIR + Vector((0, .95, 3.4)), (2.0, .34, 3.6), M["velvetRed"], geo, root, 0),
             box("ChairCrest", CHAIR + Vector((0, .95, 5.32)), (2.7, .5, .36), M["gold"], geo, root, 0),
             ball("ChairFinial", CHAIR + Vector((0, .95, 5.72)), (.3, .3, .3), M["gold"], geo, root, segments=16),
             cylinder("ChairColumn", CHAIR + Vector((0, 0, .65)), .2, .94, M["brass"], geo, root, 20),  # stands on the foot
             cylinder("ChairFoot", CHAIR + Vector((0, 0, .09)), 1.3, .18, M["brass"], geo, root, 40)]
    for side in (-1, 1):  # gold posts frame the back, so it reads as a chair and not as a panel
        parts += [box("ChairBackPost", CHAIR + Vector((side * 1.12, .95, 3.3)), (.24, .42, 4.1), M["gold"], geo, root, 0),
                  box("ChairArm", CHAIR + Vector((side * 1.27, -.05, 2.2)), (.24, 2.1, .24), M["walnutDark"], geo, root, 0),
                  box("ChairArmPost", CHAIR + Vector((side * 1.27, -.95, 1.85)), (.2, .2, .7), M["walnutDark"], geo, root, 0)]
    for x in (-.55, 0, .55):  # buttons in the velvet
        for z in (2.6, 3.5, 4.4):
            parts.append(ball("ChairButton", CHAIR + Vector((x, .77, z)), (.1, .05, .1), M["gold"], geo, root, segments=10))
    chair = merge("CouncilBeatChair", parts, geo, root, CHAIR)
    chair.rotation_euler.z = TURN
    # the beat: the chair turns once round on its foot
    beat("Council", chair, "rotation_euler", [(0, (0, 0, TURN)), (1.2, (0, 0, TURN + math.tau))])


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Council", root, geo, lights, M, "ringGold", radius=5.4)
    _clock(root, geo, M)
    _chair(root, geo, M)
    kn_studio.rim("Council", lights, "#ffd34e", 4200)
