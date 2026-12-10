"""Kritzelei's stage in the studio arena: one giant yellow pencil stands on its point on a sheet of drawing paper,
in the middle of a line it is drawing."""
import math

from mathutils import Vector

import kn_studio
from kn_common import box, cylinder, tube
from kn_dressing import beat, merge

WORLD = kn_studio.WORLD
TIP = kn_studio.RISER + Vector((-1.5, -.8, .07))  # the pencil's point, on the paper
LEAN = (-.22, .46, 0)                            # how it is held while it draws: its top back and to the right
SIZE = .62                                       # of the 14 m pencil of Kritzelei's film


def pencil(geo, M, parent, tip, size=1.0):
    """The pencil's pieces, standing upright on `tip`."""
    return [cylinder(name, tip + Vector((0, 0, z * size)), low * size, depth * size, M[mat], geo, parent, sides, high * size)
            for name, z, low, high, depth, mat, sides in (
                ("PencilLead", .25, .02, .15, .5, "graphite", 24), ("PencilWood", 1.25, .15, .55, 1.5, "pencilWood", 24),
                ("PencilBody", 7.25, .55, .55, 10.5, "pencilPaint", 6), ("PencilFerrule", 12.9, .57, .57, .8, "ferrule", 24),
                ("PencilEraser", 13.75, .55, .5, .9, "eraser", 24))]


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Desk", root, geo, lights, M, "ringMint", radius=6.0)
    top = kn_studio.RISER
    sheet = box("DrawingPaper", top + Vector((0, 0, .03)), (9.6, 7.0, .06), M["paper"], geo, root, 0)
    sheet.rotation_euler.z = math.radians(-6)  # nobody lays a sheet down square
    # what it has drawn so far: a line that runs across the sheet, loops once, and ends under the point
    end = Vector((TIP.x - top.x, TIP.y - top.y, 0))
    line = [Vector((3.8 - t * .22, 1.9 + .45 * math.sin(t * .55), 0)) for t in range(14)]
    line += [Vector((.2 + math.cos(a) * .9, .9 + math.sin(a) * .75, 0)) for a in (math.pi / 2 + k * math.tau / 20 for k in range(1, 21))]
    line += [line[-1].lerp(end, k / 6) for k in range(1, 7)]
    tube("PencilLine", [top + p + Vector((0, 0, .08)) for p in line], .06, M["graphite"], geo, root)
    stick = merge("DeskBeatPencil", pencil(geo, M, root, TIP, SIZE), geo, root, TIP)
    stick.rotation_euler = LEAN
    # the beat: the pencil scribbles a stroke and holds still again
    beat("Desk", stick, "rotation_euler", [(0, LEAN), (.25, (LEAN[0], LEAN[1] + .07, 0)), (.5, (LEAN[0] - .05, LEAN[1] - .04, 0)),
                                           (.8, (LEAN[0] + .02, LEAN[1] + .03, 0)), (1.1, LEAN)])
    kn_studio.rim("Desk", lights, "#56e3cf", 4200)
