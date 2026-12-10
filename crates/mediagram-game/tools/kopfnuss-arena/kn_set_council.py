"""The council chamber (Letztes Wort): walnut panelling, a horseshoe of desks with green leather tops and a
microphone each, the speaker's tall red chair in the middle, and a wall clock that has no hands: the last word
has no time limit."""
import math

from mathutils import Euler, Vector

from kn_common import ball, box, cylinder, ring, tube
from kn_dressing import beat, merge, moulding, spots
from kn_lighting import light

WORLD = {"ambient": "#3a2a1e", "strength": .2, "reflections": .3}
CENTRE, DESKS, STAND = Vector((0, -5.5, 0)), 9.0, 9.9  # the horseshoe's centre, its desks' and its players' radius
SEATS = [math.radians(28 + i * 124 / 7) for i in range(8)]  # from the right, round the back, to the left
CHAIR, TURN = Vector((0, -.6, 0)), math.radians(-28)  # turned a little, so its seat and side show
CLOCK = Vector((0, 7.94, 6.3))  # its back on the panelling


def _room(root, geo, M):
    box("CouncilCarpet", (0, 1.5, -.1), (32, 24, .2), M["councilCarpet"], geo, root, 0, tex=.5)
    box("PanelWall", (0, 8.15, 4.5), (32, .3, 9), M["walnut"], geo, root, 0, tex=.5)
    for side in (-1, 1):
        box("SideWall", (side * 15.5, 1.5, 4.5), (.3, 24, 9), M["walnut"], geo, root, 0, tex=.3)
    for k in range(-3, 4):
        if k:
            moulding("WallPanel", (k * 4.2, 7.97, 3.4), 3.2, 4.6, M["walnutDark"], geo, root, .08, tex=.4)
    box("DadoRail", (0, 7.95, 1.0), (32, .1, .1), M["brass"], geo, root, .02, tex=.4)
    box("Cornice", (0, 7.92, 8.6), (31.6, .3, .4), M["walnutDark"], geo, root, .03, tex=.3)
    for x in (-8.4, 8.4):
        box("SconcePlate", (x, 7.97, 6.0), (.4, .06, .7), M["brass"], geo, root, .02)
        ball("SconceGlobe", (x, 7.68, 6.3), (.28, .28, .28), M["warmGlow"], geo, root)
    face = cylinder("ClockFace", CLOCK, 1.25, .12, M["ivory"], geo, root, 64)
    face.rotation_euler.x = math.pi / 2
    ring("ClockRim", CLOCK + Vector((0, -.07, 0)), 1.3, .09, M["brass"], geo, root, count=64, vertical=True)
    for h in range(12):
        a = math.tau * h / 12
        mark = box("ClockMark", CLOCK + Vector((math.sin(a) * 1.0, -.07, math.cos(a) * 1.0)),
                   (.07, .02, .28 if h % 3 == 0 else .16), M["ink"], geo, root, 0)
        mark.rotation_euler.y = a
    ball("ClockBoss", CLOCK + Vector((0, -.08, 0)), (.08, .04, .08), M["brass"], geo, root)  # where the hands would be


def _desks(root, geo, M):
    for i, a in enumerate(SEATS):
        out = Vector((math.cos(a), math.sin(a), 0))
        turn = Euler((0, 0, a - math.pi / 2))  # the desk's back to its player, its front to the chair

        def at(local):
            return CENTRE + out * DESKS + turn.to_matrix() @ Vector(local)

        for name, local, size, mat in (("CouncilDesk", (0, 0, .4), (1.8, .85, .8), "walnut"),
                                       ("DeskLeather", (0, .02, .82), (1.6, .7, .04), "greenLeather"),
                                       ("DeskPlate", (0, -.44, .66), (.9, .04, .2), "ivory")):
            box(name, at(local), size, M[mat], geo, root, .03 if name == "CouncilDesk" else 0).rotation_euler = turn
        tube("Microphone", [at((.45, .15, .84)), at((.45, .05, 1.1)), at((.45, -.25, 1.25))], .025, M["brass"], geo, root, sides=8)
        ball("MicrophoneHead", at((.45, -.29, 1.26)), (.06, .06, .06), M["ink"], geo, root, segments=12)


def _chair(root, geo, M):
    """The speaker's chair, unbevelled so it can turn as one piece."""
    parts = [box("ChairSeat", CHAIR + Vector((0, 0, .55)), (1.0, .95, .2), M["velvetRed"], geo, root, 0),
             box("ChairBack", CHAIR + Vector((0, .42, 1.5)), (.9, .14, 1.7), M["velvetRed"], geo, root, 0),
             box("ChairCrest", CHAIR + Vector((0, .42, 2.42)), (1.2, .22, .16), M["gold"], geo, root, 0),
             ball("ChairFinial", CHAIR + Vector((0, .42, 2.62)), (.14, .14, .14), M["gold"], geo, root, segments=12)]
    for side in (-1, 1):  # gold posts frame the back, so it reads as a chair and not as a panel
        parts.append(box("ChairBackPost", CHAIR + Vector((side * .5, .42, 1.45)), (.1, .18, 1.86), M["gold"], geo, root, 0))
    for side in (-1, 1):
        parts.append(box("ChairArm", CHAIR + Vector((side * .55, 0, .85)), (.1, .9, .1), M["walnutDark"], geo, root, 0))
        parts.append(box("ChairArmPost", CHAIR + Vector((side * .55, -.38, .7)), (.08, .08, .3), M["walnutDark"], geo, root, 0))
    parts.append(cylinder("ChairColumn", CHAIR + Vector((0, 0, .29)), .08, .42, M["brass"], geo, root, 16))  # stands on the foot
    parts.append(cylinder("ChairFoot", CHAIR + Vector((0, 0, .04)), .55, .08, M["brass"], geo, root, 32))
    chair = merge("CouncilBeatChair", parts, geo, root, CHAIR)
    # the beat: the chair turns once round on its foot
    chair.rotation_euler.z = TURN
    beat("Council", chair, "rotation_euler", [(0, (0, 0, TURN)), (1.2, (0, 0, TURN + math.tau))])


def build(root, geo, fxc, lights, M):
    _room(root, geo, M)
    _desks(root, geo, M)
    _chair(root, geo, M)
    spots("Council", [CENTRE + Vector((math.cos(a), math.sin(a), 0)) * STAND for a in reversed(SEATS)], geo, root)
    light("LGT_Council_Key", lights, (-8, -15, 12), "#ffe2b8", 11000, 10, (0, 1, 1))
    light("LGT_Council_Fill", lights, (10, -12, 7), "#ffd7a8", 3600, 10, (0, 1, 1))
    light("LGT_Council_Clock", lights, (0, 2.5, 8.6), "#fff0d6", 900, .4, CLOCK, "SPOT", 30)
    for x in (-8.4, 8.4):
        light("LGT_Council_Sconce", lights, (x, 7.3, 6.3), "#ffcf8f", 260, .6, (x, 4, 3))
    light("LGT_Council_Chair", lights, (0, -7, 9), "#fff2dc", 1500, .5, CHAIR + Vector((0, 0, 1.2)), "SPOT", 26)
