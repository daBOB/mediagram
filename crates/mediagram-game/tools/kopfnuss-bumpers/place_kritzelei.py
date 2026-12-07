"""Kritzelei's place: a sheet of drawing paper on a desk under a desk lamp. A pencil as big as a tree draws a line,
the letters stand up along it, and the pencil falls over behind them. The walnut comes out from behind the lamp."""
import math

from mathutils import Vector

import build_arena
import bumper_letters
import kn_common
import kn_lighting
import kn_materials
from bumper_film import LUNGE_TO, Place, back_out, smooth, span
from bumper_timeline import FLIGHT, letter_frames

ROW_Y, PAPER = -2.5, .04       # the name stands on the paper, whose top is this high over the desk
LINE_Y = ROW_Y - .5            # the pencil's line runs along the letters' feet, on the camera's side
LAMP = Vector((8.6, 9.0, 7.4))  # the lamp's head
LEAN = (-.25, .35, 0)          # how the pencil is held while it draws: top to the back and to the right
LAID = (0, -math.pi / 2, .05)  # and how it lies when it has fallen
REST = Vector((8.4, 8.2, .52))  # where its point comes to rest, behind the name
FILL_W = 12000


def _pencil(geo):
    """The pencil, point down at its own origin, 14 m long."""
    pencil = kn_common.empty("Pencil", geo)
    wood = kn_materials.flat("BumperPencilWood", "#e8c08a", Roughness=.7)
    lead = kn_materials.flat("BumperGraphite", "#34343c", Roughness=.45)
    for name, z, low, high, depth, mat, sides in (
            ("PencilLead", .25, .01, .15, .5, lead, 24),
            ("PencilWood", 1.25, .15, .55, 1.5, wood, 24),
            ("PencilBody", 7.25, .55, .55, 10.5, kn_materials.lacquer("BumperPencilPaint", "#ffc21f", .25, .8), 6),
            ("PencilFerrule", 12.9, .57, .57, .8, kn_materials.metal("BumperFerrule", "#c9ccd6", .3), 24),
            ("PencilEraser", 13.75, .55, .5, .9, kn_materials.flat("BumperEraser", "#ff8fa8", Roughness=.85), 24)):
        kn_common.cylinder(name, (0, 0, z), low, depth, mat, geo, pencil, sides, high)
    return pencil, lead


def _lamp(geo, lights):
    """A desk lamp at the back of the desk, its shade over the paper; the bumper's key light sits in it."""
    paint = kn_materials.lacquer("BumperLampPaint", "#e2504a", .25, .8)
    foot = Vector((13.5, 15.0, 0))
    kn_common.cylinder("LampFoot", foot + Vector((0, 0, .25)), 2.4, .5, paint, geo, None, 48)
    down = (Vector((0, ROW_Y, 0)) - LAMP).normalized()
    kn_common.tube("LampArm", [foot + Vector((0, 0, .5)), Vector((14.5, 15.5, 8.6)), LAMP - down * 1.5], .22,
                   kn_materials.metal("BumperLampArm", "#c9ccd6", .3), geo)
    shade = kn_common.cylinder("LampShade", LAMP, 2.5, 2.8, paint, geo, None, 48, .8)
    shade.rotation_euler = down.to_track_quat("-Z", "Y").to_euler()  # its wide end to the paper
    # the shade is a closed cone, so the bulb sits in its mouth and the light just outside it
    kn_common.ball("LampBulb", LAMP + down * 1.45, (.95, .95, .95), kn_materials.neon("BumperBulb", "#fff0cc", 14), geo)
    kn_lighting.light("LGT_Lamp", lights, LAMP + down * 2.5, "#ffe6bd", 10000, .6, (0, ROW_Y, 0), "SPOT", 95)


def _doodles(geo, lead):
    """What else has been scribbled on the sheet."""
    def flat(points):
        return [(x, y, PAPER + .03) for x, y in points]
    spiral = [(-9.5 + math.cos(a) * a * .13, 5.5 + math.sin(a) * a * .13) for a in (j * .35 for j in range(64))]
    star = [(9.0 + math.sin(j * math.tau * 2 / 5) * 1.7, -6.0 + math.cos(j * math.tau * 2 / 5) * 1.7) for j in range(6)]
    house = [(-11, -7.2), (-11, -5.4), (-9.9, -4.3), (-8.8, -5.4), (-8.8, -7.2), (-11, -7.2), (-8.8, -5.4), (-11, -5.4)]
    zigzag = [(2.0 + j * .5, 6.6 + (j % 2) * .9) for j in range(9)]
    for name, points in (("Spiral", spiral), ("Star", star), ("House", house), ("Zigzag", zigzag)):
        kn_common.tube("Doodle" + name, flat(points), .05, lead, geo)


def build(scene, M):
    geo, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "Lights"))
    kn_common.box("Desk", (0, 0, -.3), (140, 110, .6), M["walnut"], geo, None, .0)
    sheet = kn_common.box("DrawingPaper", (0, 1.5, PAPER / 2), (28, 20, PAPER), kn_materials.flat("BumperPaper", "#fbf7ec", Roughness=.9), geo, None, .0)
    sheet.rotation_euler.z = math.radians(-2.5)  # nobody lays a sheet down square
    kn_common.ball("SkyDome", (0, 0, 0), (80, 80, 80), kn_materials.sky(
        "BumperRoomSky", ((0, "#4a2e1c"), (.4, "#2a1a12"), (1, "#0e0907")), low=0.0, high=34.0), lights)
    scene.world = build_arena._world("Kritzelei", ambient="#ffdcb8", strength=.14, reflections=.35)
    _lamp(geo, lights)
    # low and from the front: it skims the paper and leaves the lamp its pool, but lights what stands or floats
    fill = kn_lighting.light("LGT_Front_Fill", lights, (-3, -34, 5), "#dfe8ff", FILL_W, 12, (4, 4, 6))
    pencil, lead = _pencil(geo)
    _doodles(geo, lead)
    row = {}

    def line_under(feet):
        """The line the pencil will draw, as long as the name and a little more."""
        row["ends"] = (feet[0].x - 1.5, feet[-1].x + 1.5)
        row["starts"] = [land - FLIGHT for _, land in letter_frames(len(feet))]
        row["line"] = kn_common.box("PencilLine", (0, LINE_Y, PAPER + .01), (row["ends"][1] - row["ends"][0], .14, .02), lead, geo, None, .0)

    def draw(f):
        """The pencil draws just ahead of the letters, then falls over backwards and lies behind the name."""
        left, right = row["ends"]
        drawn = span(f, row["starts"][0] - 3, row["starts"][-1] + 2)
        tip = Vector((left + (right - left) * drawn, LINE_Y + math.sin(f * 1.9) * .03, PAPER + .02))
        fall = smooth(span(f, row["starts"][-1] + 3, 52))  # it lands on the sting's big chord
        pencil.location = tip.lerp(REST, fall) + Vector((0, 0, math.sin(fall * math.pi) * 2.2))
        pencil.rotation_euler = [a + (b - a) * fall ** 1.6 for a, b in zip(LEAN, LAID)]
        row["line"].scale.x = max(drawn, 1e-4)
        row["line"].location.x = left + (right - left) * drawn / 2
        for obj, path in ((pencil, "location"), (pencil, "rotation_euler"), (row["line"], "location"), (row["line"], "scale")):
            obj.keyframe_insert(path, frame=f)
        # the fill goes out once his mouth is most of the picture: it would shine into it, and the dark in there is the cut
        fill.data.energy = FILL_W * (1 - smooth(span(f, LUNGE_TO - 12, LUNGE_TO - 4)))
        fill.data.keyframe_insert("energy", frame=f)

    def stand_up(obj, foot, _index, t):
        """A letter lies drawn on the paper, then tips up on its foot."""
        up = back_out(t, 1.4) * math.pi / 2
        obj.rotation_euler.x = up
        obj.location = foot + Vector((0, 0, bumper_letters.DEPTH / 2 * abs(math.cos(up))))  # lying, it rests on the sheet
        size = smooth(t / .3) if t > 0 else 0
        obj.scale = (size, size, size)

    return Place(
        origin=Vector((0, ROW_Y, PAPER)), rise=0.0,
        hidden=LAMP + Vector((1.2, 3.6, .9)),   # behind the lamp's shade
        peek=LAMP + Vector((-4.2, 1.4, .5)),    # beside it
        hover=Vector((5.6, 1.6, 6.2)),          # over the end of the name
        cam_low=Vector((-11.0, -13.0, 1.0)), aim_low=Vector((-3.5, ROW_Y, 1.4)),  # down on the paper by the first letters
        cam_hold=Vector((0, -31, 11.5)), aim_hold=Vector((0, 1.5, 3.2)),          # the sheet from above, as its drawer sees it
        arrive=stand_up, dress=line_under, step=draw,
    )
