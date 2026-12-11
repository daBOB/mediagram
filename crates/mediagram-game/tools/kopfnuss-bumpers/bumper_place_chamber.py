"""The chamber as a film's place, for Gleich und Gleich and Der Reihe nach: the name lands on the floor before the
glass, the walnut comes up behind the dome and looks over it, and a puff of cards blows in once the name stands."""
from mathutils import Vector

import build_arena
import kn_common
import kn_lighting
import kn_materials
import kn_set_chamber
from bumper_film import Place
from bumper_place_studio import MOVE_AT, delay

ROW_Y, FLOOR = -9.0, .09  # in front of the plinth, on a step of its own
TOP = kn_set_chamber.WALL_TOP + kn_set_chamber.DOME


def build(scene, M):
    geo, fxc, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "FX", "Lights"))
    fxc.hide_render = True  # the TV's runtime effects: not part of a rendered picture
    root = kn_common.empty("Set_Chamber", geo)
    kn_set_chamber.build(root, geo, fxc, lights, M)
    scene.world = build_arena._world("Chamber", **kn_set_chamber.WORLD)
    for obj in geo.objects:
        if obj.get("beat"):
            delay(obj, MOVE_AT)
    # the hall's floor is polished: the name would stand on its own mirror image and read double
    kn_common.box("BumperStep", (0, ROW_Y - 2.6, .04), (20, 9.5, .08), kn_materials.flat("BumperChamberStep", "#0b2a31", Roughness=.95), geo, root, .0)
    kn_lighting.light("LGT_Title_Key", lights, (-8, -26, 11), "#fff4e2", 7000, 10, (0, ROW_Y, 1.5))
    kn_lighting.light("LGT_Title_Rim", lights, (9, -4, 8), "#a9ecff", 2200, 8, (2, ROW_Y, 1.5))
    return Place(
        origin=Vector((0, ROW_Y, FLOOR)), rise=0.0,
        hidden=Vector((2.8, 4.5, -2.4)),        # under the floor behind the chamber
        peek=Vector((2.8, 2.2, TOP + .5)),      # eyes over the dome, beside the top pipe
        hover=Vector((5.6, ROW_Y + 2.4, 5.4)),  # over the end of the name
        cam_low=Vector((-10.0, ROW_Y - 11, .7)), aim_low=Vector((-3.5, ROW_Y, 1.7)),  # down on the floor by the first letters
        cam_hold=Vector((0, ROW_Y - 25, 6.0)), aim_hold=Vector((0, ROW_Y + 5, 3.8)),  # the name before the chamber
    )
