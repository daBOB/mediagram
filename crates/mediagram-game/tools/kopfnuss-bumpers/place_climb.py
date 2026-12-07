"""Gipfelsturm's place: the candy island with its hill of cubes. The name climbs a stair of small clouds in front
of it, and the walnut peeks over the summit."""
import bpy
from mathutils import Vector

import build_arena
import cube_hill
import kn_common
import kn_lighting
import kn_materials
import kn_set_pyramid
from bumper_film import Place

ROW_Y = -13.0  # the name stands in front of the island
HILL = .5      # the hill is built at its true 17 m and shown at half size, so name, walnut and camera keep their staging
REPLACED = ("PyramidTier", "PyramidNosing", "ClimbNumber", "ClimbSpot", "StartPad", "StarPole", "SummitStar")


def build(scene, M):
    geo, fxc, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "FX", "Lights"))
    fxc.hide_render = True  # the TV's runtime effects: not part of a rendered picture
    root = kn_common.empty("Set_Pyramid", geo)
    kn_set_pyramid.build(root, geo, fxc, lights, M)
    # the hill of cubes, twenty steps, in place of the set's ten slabs
    for obj in list(scene.objects):
        if obj.name.startswith(REPLACED):
            bpy.data.objects.remove(obj, do_unlink=True)
    hill = kn_common.empty("CubeHill", geo)
    hill.scale = (HILL,) * 3
    summit = cube_hill.build(geo, M, hill) * HILL
    root.scale = (1.7 * HILL,) * 3  # the island and its dressing, enlarged to carry twenty steps
    for obj in lights.objects:
        if obj.type == "LIGHT":  # further away and that much stronger: the same light on a taller hill
            obj.location *= 2.2 * HILL
            obj.data.energy *= (2.2 * HILL) ** 2
            obj.data.size *= 2.2 * HILL
    # the set's dome is tuned to light a bake; seen by a camera it comes out grey, so the bumper wears a richer one
    bpy.data.objects["SkyDome"].data.materials[0] = kn_materials.sky(
        "BumperSky", ((0, "#ffb38a"), (.3, "#ff7fc0"), (.62, "#8f7bff"), (1, "#4a66ff")), low=-14.0, high=34.0)
    scene.world = build_arena._world("Pyramid", **kn_set_pyramid.WORLD)
    # the set's lamps stand over the hill; the name stands in front of the island and needs its own
    kn_lighting.light("LGT_Title_Key", lights, (-7, -30, 13), "#fff4e2", 9000, 10, (0, ROW_Y, 3))
    kn_lighting.light("LGT_Title_Rim", lights, (10, -6, 9), "#ffc6e4", 2500, 8, (2, ROW_Y, 3))

    def cloud_stair(feet):
        """Each letter's step: a small cloud its foot sinks into a little."""
        for i, foot in enumerate(feet):
            kn_set_pyramid._cloud((foot.x, foot.y + .1, foot.z - .3), .36, 300 + i, geo, None, M, tex=.2, segments=14)

    return Place(
        origin=Vector((0, ROW_Y, 1.95)), rise=.34,
        hidden=summit + Vector((1.0, 3.0, -7.3)),  # behind the stack, down by its foot
        peek=summit + Vector((2.6, 3.5, .4)),      # eyes over the slope, beside the star
        hover=Vector((5.6, -7.2, 7.8)),            # over the end of the name
        cam_low=Vector((-10.5, -25, .6)), aim_low=Vector((-3, ROW_Y, 2.2)),  # down by the first letters
        cam_hold=Vector((0, -38, 8.5)), aim_hold=Vector((0, -6, 4.6)),       # the whole name under the summit
        dress=cloud_stair,
    )
