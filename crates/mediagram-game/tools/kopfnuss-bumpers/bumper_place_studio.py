"""A studio stage as a film's place: the name lands on the dark floor before the riser, the walnut waits behind the
stage's giant prop and looks over it, and once the name stands the prop makes the one move it makes in the game."""
import bpy
from mathutils import Vector

import build_arena
import kn_common
import kn_lighting
from bumper_film import Place
from kn_studio import RISER

ROW_Y, FLOOR = -5.4, .05     # the name stands on the floor, in front of the footlights
MOVE_AT = 54                 # the frame the prop's move starts on: the name has just landed
STAGE = ("StudioFloor", "PropRiser", "FloorGlow", "Footlight", "HouseTerrace", "AisleLights", "Rig")


def delay(obj, frames):
    """Start the move keyed on `obj` that many frames later."""
    for layer in obj.animation_data.action.layers:
        for strip in layer.strips:
            for bag in strip.channelbags:
                for curve in bag.fcurves:
                    for key in curve.keyframe_points:
                        for point in (key.co, key.handle_left, key.handle_right):
                            point.x += frames


def prop_top(geo):
    """The highest point of what stands on the riser, and where over the riser it is."""
    bpy.context.view_layer.update()
    top = Vector((RISER.x, RISER.y, 0))
    for obj in geo.objects:
        if obj.type != "MESH" or obj.name.startswith(STAGE):
            continue
        corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
        middle = sum(corners, Vector()) / 8
        if (middle.xy - RISER.xy).length < 4.6:
            high = max(corners, key=lambda c: c.z)
            if high.z > top.z:
                top = Vector((middle.x, middle.y, high.z))
    return top


def build(scene, M, stage, name, peek=None):
    """The place on the stage the module `stage` builds as the set `name`. `peek` overrides where the walnut's
    eyes come up, for a prop whose highest point is no good place to look over."""
    geo, fxc, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "FX", "Lights"))
    fxc.hide_render = True  # the TV's runtime effects: not part of a rendered picture
    root = kn_common.empty("Set_" + name, geo)
    stage.build(root, geo, fxc, lights, M)
    scene.world = build_arena._world(name, **stage.WORLD)
    for obj in geo.objects:
        if obj.get("beat"):
            delay(obj, MOVE_AT)
    # the stage's lamps are on its prop; the name stands in front of the footlights and needs its own
    kn_lighting.light("LGT_Title_Key", lights, (-8, -22, 11), "#fff4e2", 7000, 10, (0, ROW_Y, 1.5))
    kn_lighting.light("LGT_Title_Rim", lights, (9, -1, 8), "#d6ccff", 2200, 8, (2, ROW_Y, 1.5))
    top = prop_top(geo)
    eyes = Vector(peek) if peek else Vector((top.x + 1.3, top.y + 1.2, top.z - .3))
    return Place(
        origin=Vector((0, ROW_Y, FLOOR)), rise=0.0,
        hidden=Vector((eyes.x, eyes.y + 1.5, -2.4)),  # under the floor behind the prop
        peek=eyes,
        hover=Vector((5.6, ROW_Y + 2.4, 5.2)),        # over the end of the name
        cam_low=Vector((-10.0, ROW_Y - 11, .7)), aim_low=Vector((-3.5, ROW_Y, 1.7)),  # down on the floor by the first letters
        cam_hold=Vector((0, ROW_Y - 25, 5.6)), aim_hold=Vector((0, ROW_Y + 4, 3.4)),  # the name before the prop
    )
