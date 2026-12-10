"""The darkroom (Im Bilde): red safelights, a long wet bench with three developing trays, an enlarger at its end,
prints drying on a line, brown bottles on a shelf. The picture that rises in the middle tray is the round's card;
the trays hold only blank paper."""
from mathutils import Vector

from kn_common import ball, box, cylinder, tube
from kn_dressing import beat, merge, open_box, row, spots
from kn_lighting import light

WORLD = {"ambient": "#300806", "strength": .15, "reflections": .2}
BENCH_Y, BENCH_TOP = 5.0, .96
TRAYS = (-3.3, 0.0, 3.3)
SPOTS = row(-2.8, 0, 8, 1.75, .12)


def _room(root, geo, M):
    box("DarkFloor", (0, 1, -.1), (32, 22, .2), M["concrete"], geo, root, 0, tex=.5)
    box("DarkWall", (0, 7.65, 4.5), (32, .3, 9), M["darkWall"], geo, root, 0, tex=.4)
    for side in (-1, 1):
        box("DarkSide", (side * 15.5, 1, 4.5), (.3, 22, 9), M["darkWall"], geo, root, 0, tex=.3)
    box("BenchBody", (0, BENCH_Y, (BENCH_TOP - .04) / 2), (22, 1.7, BENCH_TOP - .04), M["walnutDark"], geo, root, .03, tex=.5)
    box("BenchTop", (0, BENCH_Y, BENCH_TOP - .02), (22.2, 1.8, .04), M["steel"], geo, root, 0, tex=.5)
    box("Splashback", (0, BENCH_Y + .95, BENCH_TOP + .4), (22.2, .1, .8), M["steel"], geo, root, 0, tex=.3)
    for x, z in ((0, 5.6), (-8.6, 4.8)):  # the safelights on the wall
        box("SafelightBox", (x, 7.35, z), (1.2, .3, .7), M["ink"], geo, root, .03)
        box("SafelightPane", (x, 7.19, z), (1.0, .04, .5), M["safelight"], geo, root, 0)
    for z in (2.2, 3.1, 4.0):
        box("Shelf", (10.6, 7.2, z), (3.4, .6, .06), M["walnut"], geo, root, .01, tex=.4)
        for k in range(6):
            x = 9.3 + k * .52
            tall = .42 + (k % 3) * .1
            cylinder("Bottle", (x, 7.2, z + .03 + tall / 2), .13, tall, M["bottle"], geo, root, 16)
            cylinder("BottleNeck", (x, 7.2, z + .03 + tall + .08), .05, .16, M["bottle"], geo, root, 10)


def _enlarger(root, geo, M):
    x = -8.6
    box("EnlargerBoard", (x, BENCH_Y - .1, BENCH_TOP + .03), (1.6, 1.3, .06), M["ivory"], geo, root, .01)
    tube("EnlargerColumn", [(x, BENCH_Y + .55, BENCH_TOP), (x, BENCH_Y + .55, 3.6)], .08, M["steel"], geo, root, sides=12)
    box("EnlargerArm", (x, BENCH_Y + .3, 2.75), (.25, .55, .2), M["steel"], geo, root, .02)
    box("EnlargerHead", (x, BENCH_Y, 2.75), (.85, .8, .7), M["ink"], geo, root, .04)
    cylinder("EnlargerBellows", (x, BENCH_Y, 2.15), .3, .5, M["ink"], geo, root, 24)
    cylinder("EnlargerLens", (x, BENCH_Y, 1.82), .14, .16, M["steel"], geo, root, 20)
    box("EnlargerLamp", (x, BENCH_Y, 3.3), (.5, .5, .4), M["steel"], geo, root, .03)
    box("Timer", (6.2, BENCH_Y + .2, BENCH_TOP + .3), (.6, .4, .6), M["ink"], geo, root, .04)
    box("TimerFace", (6.2, BENCH_Y - .005, BENCH_TOP + .32), (.42, .02, .42), M["owlEye"], geo, root, 0)  # it glows, as they do


def _line(root, geo, M):
    tube("DryingLine", [(-6.5, 4.6, 3.45), (10.0, 4.6, 3.35)], .02, M["steel"], geo, root, sides=6)
    for x, z in ((-6.5, 3.45), (10.0, 3.35)):  # two posts on the bench carry it
        tube("LinePost", [(x, 4.6, BENCH_TOP - .02), (x, 4.6, z + .05)], .04, M["steel"], geo, root, sides=8)
    for k in range(7):
        x = -4.6 + k * 2.1
        z = 3.45 - (x + 6.5) / 16.5 * .1
        box("HangingPrint", (x, 4.6, z - .6), (.95, .01, 1.15), M["printPaper" if k % 2 else "printGrey"], geo, root, 0)
        box("Clothespin", (x, 4.6, z - .02), (.06, .08, .16), M["wicker"], geo, root, 0)


def _trays(root, geo, M):
    for i, x in enumerate(TRAYS):
        bottom = Vector((x, BENCH_Y - .15, BENCH_TOP))
        parts = open_box("Tray", bottom, (1.8, 1.3, .16), .04, M["trayWhite"], geo, root)
        parts.append(box("TrayBath", bottom + Vector((0, 0, .075)), (1.72, 1.22, .07), M["developer"], geo, root, 0))
        if i == 1:
            parts.append(box("TrayPrint", bottom + Vector((0, 0, .115)), (1.1, .8, .01), M["printPaper"], geo, root, 0))
            tray = merge("DarkroomBeatTray", parts, geo, root, bottom)
            # the beat: the tray is rocked, as a print is, so the developer washes over it
            beat("Darkroom", tray, "rotation_euler", [(0, (0, 0, 0)), (.3, (.06, 0, 0)), (.65, (-.05, 0, 0)),
                                                      (1.0, (.025, 0, 0)), (1.3, (0, 0, 0))])
        else:  # tongs rest in the other two
            tube("Tongs", [bottom + Vector((.5, .45, .12)), bottom + Vector((.85, .75, .5))], .025, M["wicker"], geo, root,
                 sides=6)


def build(root, geo, fxc, lights, M):
    _room(root, geo, M)
    _enlarger(root, geo, M)
    _line(root, geo, M)
    _trays(root, geo, M)
    spots("Darkroom", SPOTS, geo, root)
    for x, z in ((0, 5.4), (-8.6, 4.6)):
        light("LGT_Darkroom_Safe", lights, (x, 6.9, z), "#ff2a10", 2400, 1.2, (x, 1, 0))
    light("LGT_Darkroom_Fill", lights, (3, -18, 8), "#ff3a22", 2200, 14, (0, 2, 1))
    light("LGT_Darkroom_Tray", lights, (0, 2.5, 5.5), "#ff5030", 700, .5, (0, BENCH_Y, BENCH_TOP), "SPOT", 40)
