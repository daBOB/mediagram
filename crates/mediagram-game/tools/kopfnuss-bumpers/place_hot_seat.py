"""Hot Seat's place: a black stage and one red armchair in one spotlight. The name stands there in the dark; a
follow spot runs along it, and each letter's own lamp comes on as the spot passes. Then the spot finds the walnut,
who has been behind the chair's back all along."""
import bpy
from mathutils import Vector

import build_arena
import kn_common
import kn_lighting
import kn_materials
from bumper_film import Place, smooth, span
from bumper_timeline import FIRST_LANDS, LAST_LANDS, letter_frames

ROW_Y = -3.0
CHAIR = Vector((0, 4.6, .5))   # where the chair's feet stand: on its riser
FOLLOW = Vector((-7, -27, 15))  # the follow spot, up behind the audience
LAMP_W = 2200                  # a letter's footlight, once it is on
HOST = "Showmaster"            # the walnut's name in the cast (kn_host.build)


def _chair(geo, M):
    """An armchair for a giant: its seat is as high as a letter, so it is seen over the name."""
    chair = kn_common.empty("HotSeat", geo, None, CHAIR)
    velvet, brass = M["velvetRed"], M["brass"]
    for x in (-1.9, 1.9):
        for y in (-1.5, 1.5):
            kn_common.cylinder("ChairLeg", (x, y, .45), .2, .9, brass, geo, chair, 24, .3)
        kn_common.box("ChairArm", (x * 1.02, -.1, 2.7), (.95, 3.7, 1.5), velvet, geo, chair, .32)
        kn_common.ball("ChairArmStud", (x * 1.02, -1.97, 2.7), (.2, .2, .2), brass, geo, chair)
    kn_common.box("ChairSeat", (0, 0, 1.45), (4.7, 4.0, 1.1), velvet, geo, chair, .28)
    kn_common.box("ChairCushion", (0, -.25, 2.2), (2.85, 3.3, .55), velvet, geo, chair, .25)
    back = kn_common.box("ChairBack", (0, 1.75, 4.4), (4.7, .95, 4.8), velvet, geo, chair, .34)
    back.rotation_euler.x = -.1  # it leans back a little
    for x in (-1.2, 0, 1.2):
        for z in (-.9, .3, 1.5):
            kn_common.ball("ChairButton", (x, -.5, z), (.13, .07, .13), brass, geo, back)


def build(scene, M):
    geo, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "Lights"))
    # painted grey, not black: only a floor that takes light shows where a spot is pointing
    kn_common.box("StageFloor", (0, -8, -.1), (120, 90, .2), kn_materials.lacquer("BumperStageFloor", "#6c6c78", .35, .4), geo, None, .0)
    kn_common.cylinder("ChairRiser", (CHAIR.x, CHAIR.y, .25), 4.7, .5, M["ink"], geo, None, 64)
    # the round's own stage has a glowing ring round the seat's plate
    kn_common.ring("ChairRiserGlow", (CHAIR.x, CHAIR.y, .5), 4.7, .07, kn_materials.neon("BumperRiserGlow", "#ff5a36", 7), geo)
    _chair(geo, M)
    # no dome: past the light there is nothing, which is what a dark house looks like from the stage
    scene.world = build_arena._world("HotSeat", ambient="#5a66c8", strength=.012, reflections=.04)
    kn_lighting.light("LGT_Chair_Spot", lights, CHAIR + Vector((5, -7, 14)), "#fff1d6", 9000, .25,  # from one side: shape
                      CHAIR + Vector((0, 0, 3.6)), "SPOT", 42)
    bulb = kn_materials.neon("BumperFootlight", "#ffe9c4", 10)
    kn_lighting.light("LGT_Stage_Fill", lights, (10, -24, 12), "#5a78ff", 700, 16, (0, ROW_Y, 2))
    follow = kn_lighting.light("LGT_Follow_Spot", lights, FOLLOW, "#ffffff", 60000, .2, (0, ROW_Y, 1.3), "SPOT", 11)
    follow.rotation_mode = "QUATERNION"
    row = {}

    def footlights(feet):
        """A footlight on the boards before each letter, dark for now. From below, so that the walnut can fly
        over the name without throwing it into shadow."""
        row["ends"] = (feet[0].x, feet[-1].x)
        row["lands"] = [land for _, land in letter_frames(len(feet))]
        row["lamps"] = [kn_lighting.light("LGT_Footlight", lights, foot + Vector((0, -3.0, .3)), "#fff0d8", 0, .2,
                                          foot + Vector((0, 0, 1.5)), "SPOT", 58) for foot in feet]
        row["bulbs"] = [kn_common.ball("Footlight", foot + Vector((0, -3.4, .16)), (.16, .16, .16), bulb, geo)
                        for foot in feet]

    def stand_dark(obj, foot, _index, _t):
        """A letter is on its mark from the first frame; what arrives is its light."""
        obj.location, obj.scale = foot, (1, 1, 1)

    def light_up(f):
        """The follow spot passes each letter on the frame its lamp comes on, then goes looking for the walnut."""
        for lamp, glass, land in zip(row["lamps"], row["bulbs"], row["lands"]):
            on = span(f, land - 1, land)
            lamp.data.energy = LAMP_W * on
            lamp.data.keyframe_insert("energy", frame=f)
            glass.scale = (on, on, on)  # one shared glowing material: a bulb that is off is not there
            glass.keyframe_insert("scale", frame=f)
        left, right = row["ends"]
        along = (f - FIRST_LANDS) / (LAST_LANDS - FIRST_LANDS)  # runs on before and after the name: it sweeps
        on_row = Vector((left + (right - left) * along, ROW_Y, 1.3))
        target = on_row.lerp(bpy.data.objects[HOST].location, smooth(span(f, LAST_LANDS + 2, 61)))
        turn = (target - FOLLOW).to_track_quat("-Z", "Y")
        if "turn" in row and turn.dot(row["turn"]) < 0:
            turn.negate()  # the short way round, or a frame's blur would spin the lamp
        follow.rotation_quaternion = row["turn"] = turn
        follow.keyframe_insert("rotation_quaternion", frame=f)

    return Place(
        origin=Vector((0, ROW_Y, 0)), rise=0.0,
        hidden=CHAIR + Vector((.2, 4.3, -4.5)),  # under the stage, a walnut's width behind the chair's back
        peek=CHAIR + Vector((1.0, 4.3, 8.2)),    # straight up from there: eyes over its top
        hover=Vector((5.6, -1.2, 5.6)),         # over the end of the name
        cam_low=Vector((-10.5, -13.5, .8)), aim_low=Vector((-3.5, ROW_Y, 1.7)),  # on the boards by the first letters
        cam_hold=Vector((0, -27.5, 5.6)), aim_hold=Vector((0, -.5, 3.6)),        # the name, and the chair over it
        arrive=stand_dark, dress=footlights, step=light_up,
    )
