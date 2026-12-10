"""Poster-Raten's stage in the studio arena: one giant billboard on two steel legs, half pasted strip by strip, with
the paste-up crew's ladder, bucket and long brush left at it. The poster itself is never real: the round's picture
is on its card."""
import math

from mathutils import Vector

import kn_studio
from kn_common import box, cylinder, ring, tube
from kn_dressing import beat, merge
from kn_lighting import light
from kn_pipes import lathe

WORLD = kn_studio.WORLD
FACE = kn_studio.RISER.y + .6          # the depth of the board's face
LEFT, RIGHT, BOTTOM, TOP = -5.2, 4.4, kn_studio.RISER.z + 1.9, kn_studio.RISER.z + 6.9
STRIP, PASTED = 1.6, 4                 # strip width; how many strips are up
FOOT = Vector((5.1, FACE - 2.3, kn_studio.RISER.z))  # where the paste brush's pole stands


def _board(root, geo, M):
    width, height, middle = RIGHT - LEFT, TOP - BOTTOM, (BOTTOM + TOP) / 2
    for x in (LEFT + 1.6, RIGHT - 1.6):
        box("BoardLeg", (x, FACE + .3, (kn_studio.RISER.z + BOTTOM) / 2 + .1), (.4, .4, BOTTOM - kn_studio.RISER.z + .2), M["steel"], geo, root, .03)
    box("BoardBacking", ((LEFT + RIGHT) / 2, FACE + .12, middle), (width, .2, height), M["boothRoof"], geo, root, 0)
    tube("BoardFrame", [(LEFT, FACE, BOTTOM), (RIGHT, FACE, BOTTOM), (RIGHT, FACE, TOP), (LEFT, FACE, TOP)], .13, M["steel"], geo, root, closed=True)
    for i in range(PASTED):
        box("PosterStrip", (LEFT + STRIP * (i + .5), FACE + .01, middle), (STRIP - .03, .02, height - .12), M["ink"], geo, root, 0)
    box("PosterStripHalf", (LEFT + STRIP * (PASTED + .5), FACE + .01, TOP - 1.56), (STRIP - .03, .02, 3.0), M["ink"], geo, root, 0)
    sun = cylinder("PosterDisc", (LEFT + 3.3, FACE - .005, middle + .5), 1.7, .01, M["poster2"], geo, root, 64)
    sun.rotation_euler.x = math.pi / 2
    box("PosterBand", (LEFT + STRIP * PASTED / 2, FACE - .005, BOTTOM + .85), (STRIP * PASTED - .2, .01, .5), M["poster3"], geo, root, 0)
    for x in (LEFT + 1.8, (LEFT + RIGHT) / 2, RIGHT - 1.8):  # three lamps over the board, on arms
        tube("BoardLampArm", [(x, FACE + .1, TOP + .1), (x, FACE - .2, TOP + .9), (x, FACE - 1.4, TOP + 1.0)], .06, M["steel"], geo, root)
        box("BoardLampHead", (x, FACE - 1.6, TOP + .95), (1.0, .55, .25), M["steel"], geo, root, .03)
        box("BoardLampGlow", (x, FACE - 1.6, TOP + .82), (.9, .45, .03), M["footlight"], geo, root, 0)


def _crew(root, geo, M):
    """What the paste-up crew left: a ladder against the board, a bucket of paste, and the brush on its pole."""
    floor = kn_studio.RISER.z
    for dx in (0, .9):
        tube("LadderRail", [(2.3 + dx, FACE - 1.9, floor), (2.3 + dx, FACE - .15, TOP - .5)], .06, M["steel"], geo, root, sides=10)
    for k in range(1, 18):
        t = k / 18
        y, z = FACE - 1.9 + 1.75 * t, floor + (TOP - .5 - floor) * t
        tube("LadderRung", [(2.3, y, z), (3.2, y, z)], .04, M["steel"], geo, root, sides=8)
    bucket = lathe("PasteBucket", [(.02, 0), (.42, 0), (.5, .95), (.46, .95), (.39, .06), (.02, .06)], M["signYellow"], geo, root, 32)
    bucket.location = (4.2, FACE - 2.6, floor)
    cylinder("Paste", (4.2, FACE - 2.6, floor + .75), .47, .05, M["pastePaper"], geo, root, 32)
    ring("BucketHandle", (4.2, FACE - 2.6, floor + .95), .48, .025, M["steel"], geo, root, start=0, end=math.pi, count=20, vertical=True)
    tip = Vector((3.9, FACE - .35, TOP - 1.3))
    head = box("BrushHead", tip + Vector((0, -.02, .05)), (1.5, .28, .2), M["wicker"], geo, root, 0)
    head.rotation_euler.y = math.radians(-10)
    brush = merge("BillboardBeatBrush", [tube("BrushPole", [FOOT, tip], .06, M["wicker"], geo, root, sides=10), head], geo, root, FOOT)
    # the beat: the brush sweeps a strip on and comes back to rest
    beat("Billboard", brush, "rotation_euler", [(0, (0, 0, 0)), (.4, (0, .22, 0)), (.85, (0, -.08, 0)), (1.2, (0, 0, 0))])


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Billboard", root, geo, lights, M, "ringBlue", radius=6.2)
    _board(root, geo, M)
    _crew(root, geo, M)
    kn_studio.rim("Billboard", lights, "#52a8ff", 4200)
    for x in (LEFT + 1.8, (LEFT + RIGHT) / 2, RIGHT - 1.8):
        light("LGT_Billboard_Board", lights, (x, FACE - 1.6, TOP + .7), "#fff1d8", 800, .3, (x, FACE, BOTTOM + 1.5), "SPOT", 70)
