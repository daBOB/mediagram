"""The billboard (Poster-Raten): a brick wall at night, a big billboard half pasted strip by strip, the paste-up
crew's ladder, bucket and long brush still there, a street lamp and wet asphalt. The poster itself is never real:
the round's picture is on its card."""
import math

from mathutils import Vector

from kn_common import box, cylinder, ring, tube
from kn_dressing import beat, merge, row, spots
from kn_lighting import light
from kn_pipes import lathe

WORLD = {"ambient": "#101a3a", "strength": .08, "reflections": .3}
LEFT, RIGHT, BOTTOM, TOP, FACE = -7.0, 5.0, 2.2, 7.6, 3.2  # the billboard's edges and the depth of its face
STRIP, PASTED = 1.5, 5  # strip width; how many strips are up
FOOT = Vector((5.4, .7, .15))  # where the paste brush's pole stands
SPOTS = row(-2.6, .15, 8, 1.75, .12)


def _street(root, geo, M):
    box("Road", (0, -9.0, -.05), (44, 8, .1), M["asphalt"], geo, root, 0, tex=.4)
    box("Kerb", (0, -5.0, .07), (44.4, .3, .2), M["concrete"], geo, root, .02, tex=.3)
    box("Pavement", (0, -.85, .075), (44, 8.3, .15), M["concrete"], geo, root, 0, tex=.5)
    box("BrickWall", (0, 3.6, 6.0), (44, .6, 12), M["brick"], geo, root, 0, tex=.5)
    box("WallCoping", (0, 3.5, 12.05), (44.4, .9, .3), M["concrete"], geo, root, .03, tex=.2)
    box("NightBackdrop", (0, 22, 14), (80, .1, 30), M["nightSky"], geo, root, 0, tex=.1)
    for x, lit in ((-9.5, False), (7.5, True)):  # flats above: one still up
        box("UpperWindow", (x, 3.28, 9.6), (2.0, .1, 2.6), M["windowGlow" if lit else "ink"], geo, root, 0)
        box("WindowSill", (x, 3.2, 8.2), (2.4, .35, .12), M["concrete"], geo, root, .02)
    tube("Drainpipe", [(10.2, 3.15, 0), (10.2, 3.15, 12)], .1, M["steel"], geo, root, sides=12)
    tube("LampPost", [(-12.5, -3.8, 0), (-12.5, -3.8, 6.2), (-11.9, -3.8, 6.9), (-11.2, -3.8, 6.95)], .1, M["ink"], geo, root)
    box("LampLantern", (-11.2, -3.8, 6.55), (.6, .6, .7), M["streetLamp"], geo, root, .02)
    box("LampCap", (-11.2, -3.8, 6.95), (.8, .8, .14), M["ink"], geo, root, .03)


def _billboard(root, geo, M):
    width, height = RIGHT - LEFT, TOP - BOTTOM
    box("BillboardBacking", ((LEFT + RIGHT) / 2, FACE + .08, (BOTTOM + TOP) / 2), (width, .12, height), M["boothRoof"], geo, root, 0)
    frame = [(LEFT, FACE, BOTTOM), (RIGHT, FACE, BOTTOM), (RIGHT, FACE, TOP), (LEFT, FACE, TOP)]
    tube("BillboardFrame", frame, .11, M["steel"], geo, root, closed=True)
    middle = (BOTTOM + TOP) / 2
    for i in range(PASTED):
        box("PosterStrip", (LEFT + STRIP * (i + .5), FACE + .01, middle), (STRIP - .02, .02, height - .1), M["ink"], geo, root, 0)
    box("PosterStripHalf", (LEFT + STRIP * (PASTED + .5), FACE + .01, TOP - 1.55), (STRIP - .02, .02, 3.0), M["ink"], geo, root, 0)
    sun = cylinder("PosterDisc", (LEFT + 3.5, FACE - .005, middle + .5), 1.8, .01, M["poster2"], geo, root, 64)
    sun.rotation_euler.x = math.pi / 2
    box("PosterBand", (LEFT + 3.75, FACE - .005, BOTTOM + .8), (7.4, .01, .5), M["poster3"], geo, root, 0)
    for x in (LEFT + 2, (LEFT + RIGHT) / 2, RIGHT - 2):  # three lamps over the board, on arms
        tube("BoardLampArm", [(x, FACE + .1, TOP + .1), (x, FACE - .2, TOP + .9), (x, FACE - 1.4, TOP + 1.0)], .05, M["steel"], geo, root)
        box("BoardLampHead", (x, FACE - 1.6, TOP + .95), (.9, .5, .22), M["steel"], geo, root, .03)
        box("BoardLampGlow", (x, FACE - 1.6, TOP + .83), (.8, .4, .03), M["streetLamp"], geo, root, 0)


def _crew(root, geo, M):
    """What the paste-up crew left: a ladder against the board, a bucket of paste, two rolls of strips, the brush."""
    for dx in (0, .8):
        tube("LadderRail", [(2.6 + dx, 1.5, .15), (2.6 + dx, FACE - .15, 6.8)], .05, M["steel"], geo, root, sides=10)
    for k in range(1, 20):
        t = k / 20
        y, z = 1.5 + (FACE - .15 - 1.5) * t, .15 + 6.65 * t
        tube("LadderRung", [(2.6, y, z), (3.4, y, z)], .035, M["steel"], geo, root, sides=8)
    bucket = lathe("PasteBucket", [(.02, 0), (.3, 0), (.36, .7), (.33, .7), (.28, .05), (.02, .05)], M["signYellow"], geo, root, 32)
    bucket.location = (4.3, 1.1, .15)
    cylinder("Paste", (4.3, 1.1, .6), .32, .04, M["pastePaper"], geo, root, 32)  # inside, half way up
    ring("BucketHandle", (4.3, 1.1, .85), .345, .02, M["steel"], geo, root, start=0, end=math.pi, count=20, vertical=True)
    for dy in (0, .5):
        roll = cylinder("PosterRoll", (6.6, -.2 + dy, .35), .2, 1.6, M["pastePaper"], geo, root, 24)
        roll.rotation_euler = (0, math.pi / 2, .3 - dy)
    tip = Vector((4.3, FACE - .35, 5.6))
    pole = tube("BrushPole", [FOOT, tip], .05, M["wicker"], geo, root, sides=10)
    head = box("BrushHead", tip + Vector((0, -.02, .04)), (1.1, .22, .16), M["wicker"], geo, root, 0)
    head.rotation_euler.y = math.radians(-10)
    brush = merge("BillboardBeatBrush", [pole, head], geo, root, FOOT)
    # the beat: the brush sweeps a strip on and comes back to rest
    beat("Billboard", brush, "rotation_euler", [(0, (0, 0, 0)), (.4, (0, .3, 0)), (.85, (0, -.1, 0)), (1.2, (0, 0, 0))])


def build(root, geo, fxc, lights, M):
    _street(root, geo, M)
    _billboard(root, geo, M)
    _crew(root, geo, M)
    spots("Billboard", SPOTS, geo, root)
    for x in (LEFT + 2, (LEFT + RIGHT) / 2, RIGHT - 2):
        light("LGT_Billboard_Board", lights, (x, FACE - 1.6, TOP + .7), "#fff1d8", 900, .3, (x, FACE, 3.6), "SPOT", 70)
    light("LGT_Billboard_Street", lights, (-11.2, -3.8, 6.2), "#ffb060", 650, .3, (-11, -3, 0), "SPOT", 150)
    light("LGT_Billboard_Moon", lights, (-14, 14, 22), "#7f9bff", 2600, 8, (0, 0, 2))
    light("LGT_Billboard_Fill", lights, (4, -20, 7), "#8fa6ff", 1600, 12, (0, 0, 2.5))
