"""The desk (Kritzelei): the players stand on a sheet of drawing paper on a walnut desk, under a red desk lamp,
a pencil as big as a tree lying behind them; the place of Kritzelei's bumper film."""
import math

from mathutils import Vector

from kn_common import ball, box, cylinder, empty, tube
from kn_dressing import beat, merge, row, spots
from kn_lighting import light

WORLD = {"ambient": "#ffdcb8", "strength": .14, "reflections": .35}
PAPER = .04                      # the sheet's top over the desk
LAMP = Vector((8.6, 9.0, 7.4))   # the lamp's head
REST = Vector((8.4, 8.2, .52))   # where the pencil's point rests, behind the players
LAID = (0, -math.pi / 2, .05)    # and how it lies
PILE = Vector((-9.5, 8.0, PAPER))  # fresh sheets, ready on the far corner of the drawing
SPOTS = row(-4.0, PAPER, 8, 1.75, .15)


def pencil(geo, M, parent=None):
    """The pencil, point down at its own origin, 14 m long."""
    handle = empty("DeskPencil", geo, parent)
    for name, z, low, high, depth, mat, sides in (
            ("PencilLead", .25, .01, .15, .5, "graphite", 24), ("PencilWood", 1.25, .15, .55, 1.5, "pencilWood", 24),
            ("PencilBody", 7.25, .55, .55, 10.5, "pencilPaint", 6), ("PencilFerrule", 12.9, .57, .57, .8, "ferrule", 24),
            ("PencilEraser", 13.75, .55, .5, .9, "eraser", 24)):
        cylinder(name, (0, 0, z), low, depth, M[mat], geo, handle, sides, high)
    return handle


def lamp(geo, M, target, parent=None):
    """A desk lamp at the back of the desk, its shade over the paper. Returns the point its light shines from."""
    foot = Vector((13.5, 15.0, 0))
    cylinder("LampFoot", foot + Vector((0, 0, .25)), 2.4, .5, M["lampPaint"], geo, parent, 48)
    down = (Vector(target) - LAMP).normalized()
    tube("LampArm", [foot + Vector((0, 0, .5)), Vector((14.5, 15.5, 8.6)), LAMP - down * 1.5], .22, M["ferrule"], geo, parent)
    shade = cylinder("LampShade", LAMP, 2.5, 2.8, M["lampPaint"], geo, parent, 48, .8)
    shade.rotation_euler = down.to_track_quat("-Z", "Y").to_euler()  # its wide end to the paper
    ball("LampBulb", LAMP + down * 1.45, (.95, .95, .95), M["bulb"], geo, parent)  # in the closed cone's mouth
    return LAMP + down * 2.5


def doodles(geo, M, parent=None):
    """What has been scribbled on the sheet already."""
    def flat(points):
        return [(x, y, PAPER + .03) for x, y in points]
    spiral = [(-9.5 + math.cos(a) * a * .13, 3.0 + math.sin(a) * a * .13) for a in (j * .35 for j in range(64))]
    star = [(9.0 + math.sin(j * math.tau * 2 / 5) * 1.7, -6.0 + math.cos(j * math.tau * 2 / 5) * 1.7) for j in range(6)]
    house = [(-11, -7.2), (-11, -5.4), (-9.9, -4.3), (-8.8, -5.4), (-8.8, -7.2), (-11, -7.2), (-8.8, -5.4), (-11, -5.4)]
    zigzag = [(2.0 + j * .5, 6.6 + (j % 2) * .9) for j in range(9)]
    for name, points in (("Spiral", spiral), ("Star", star), ("House", house), ("Zigzag", zigzag)):
        tube("Doodle" + name, flat(points), .05, M["graphite"], geo, parent)


def _pile(root, geo, M):
    """A pile of fresh sheets, and the beat: its top sheet slides off to the left and a fresh one slides on."""
    for k in range(5):
        sheet = box("FreshSheet", PILE + Vector((k * .05, -k * .04, .015 + k * .03)), (7.4, 5.2, .03),
                    M["paper"], geo, root, 0, tex=.5)
        sheet.rotation_euler.z = math.radians((-3, 2, -1, 4, -2)[k])
    top = PILE + Vector((.3, -.2, .165))  # on the pile's top sheet
    part = box("NextSheet", top, (7.4, 5.2, .03), M["paper"], geo, root, 0)
    sheet = merge("DeskBeatSheet", [part], geo, root, top)
    sheet.rotation_euler.z = math.radians(1.5)
    beat("Desk", sheet, "location", [(0, top), (.45, top + Vector((-24, -2, 1.5)), "CONSTANT"),
                                     (.5, top + Vector((-24, 9, 1.5))), (1.2, top)])


def build(root, geo, fxc, lights, M):
    box("Desk", (0, 0, -.3), (140, 110, .6), M["walnut"], geo, root, .0, tex=.4)
    sheet = box("DrawingPaper", (0, 1.5, PAPER / 2), (28, 20, PAPER), M["paper"], geo, root, .0)
    sheet.rotation_euler.z = math.radians(-2.5)  # nobody lays a sheet down square
    ruler = box("Ruler", (-17.2, 0, .09), (1.6, 22, .18), M["pencilWood"], geo, root, .02, tex=.5)
    ruler.rotation_euler.z = math.radians(4)
    ball("SkyDome", (0, 0, 0), (80, 80, 80), M["roomSky"], lights, None)  # lights the bake; the TV paints the room
    shine_from = lamp(geo, M, (0, -2.5, 0), root)
    hold = pencil(geo, M, root)
    hold.location, hold.rotation_euler = REST, LAID
    doodles(geo, M, root)
    _pile(root, geo, M)
    spots("Desk", SPOTS, geo, root)
    light("LGT_Desk_Lamp", lights, shine_from, "#ffe6bd", 10000, .6, (0, -2.5, 0), "SPOT", 95)
    # low and from the front: it skims the paper and leaves the lamp its pool, but lights what stands on it
    light("LGT_Desk_Fill", lights, (-3, -34, 5), "#dfe8ff", 9000, 12, (4, 4, 6))
