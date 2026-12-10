"""The door hall as a film's place, by day for Qual der Wahl and in the evening for Stammpublikum: the four category
doors swing open onto light, and each letter steps out of the door nearest its spot in the row. The walnut looks
over the last door's gable."""
import math

import bpy
from mathutils import Vector

import build_arena
import kn_common
import kn_lighting
import kn_materials
import kn_set_doors
from bumper_film import Place, back_out, smooth, span

ROW_Y, FLOOR = -3.4, .05  # the name stands on the hall floor, in front of the doors
DOOR_XS = [(i - 1.5) * 3.6 for i in range(4)]
DOOR_Y = 1.4
SWING = math.radians(112)
LEAF_Y = kn_set_doors.LEAF_FRONT + .06
LEAF_PARTS = ("DoorLeaf", "DoorMoulding", "DoorSplit", "DoorKnob")


def _hinged(door, double, geo, M):
    """Hang the door's leaf on hinges, so it can swing: (hinge, side) for each leaf. A double door has two."""
    parts = [o for o in door.children if o.name.startswith(LEAF_PARTS)]
    hinges = [(kn_common.empty("DoorHinge", geo, door, (side * 1.08, LEAF_Y, 0)), side)
              for side in ((-1, 1) if double else (-1,))]
    if double:  # the set builds one slab with a bar down its middle; two leaves need two
        slab = next(p for p in parts if p.name.startswith("DoorLeaf"))
        parts.remove(slab)
        bpy.data.objects.remove(slab, do_unlink=True)
        parts += [kn_common.box("DoorLeaf", (side * .54, LEAF_Y, 2.1), (1.08, .12, 4.0), M["goldGlitter"], geo, door, .0)
                  for side in (-1, 1)]
    for part in parts:
        hinge, _ = hinges[1] if double and part.location.x > 0 else hinges[0]
        part.parent = hinge
        part.location = Vector(part.location) - Vector(hinge.location)
    return hinges


def build(scene, M, hall=kn_set_doors, name="Doors", tag="", sky=("#3a2c78", "#2a1f5c", "#100c30"), lamps=1.0):
    """The place in the hall the module `hall` builds: its set is `name`, its doors are named with `tag`. A hall
    meant to be dusky takes `lamps` under 1: the film's own lamps, on the name and at the doors, are that much weaker."""
    geo, fxc, lights = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Geo", "FX", "Lights"))
    fxc.hide_render = True  # the TV's runtime effects: not part of a rendered picture
    root = kn_common.empty("Set_" + name, geo)
    hall.build(root, geo, fxc, lights, M)
    # the set has only as much floor as its own camera sees; the bumper's camera starts lower and further out
    bpy.data.objects.remove(bpy.data.objects["HallFloor"], do_unlink=True)
    kn_common.box("BumperFloor", (0, -14, -.04), (90, 60, .18), M["marble"], geo, root, .0)
    # past the wall's ends the hall is open: a dark studio, not nothing
    kn_common.ball("SkyDome", (0, 0, 0), (75, 75, 75), kn_materials.sky(
        "BumperHallSky", ((0, sky[0]), (.45, sky[1]), (1, sky[2])), low=0.0, high=30.0), lights)
    glow = kn_materials.neon("BumperDoorLight", "#ffbe3d", 3.2)  # gold, and no brighter: stronger, it burns out to white
    hinges, spills = [], []
    for i, x in enumerate(DOOR_XS):
        door = bpy.data.objects[f"{tag}CategoryDoor_{i}"]
        hinges += _hinged(door, i in (0, 3), geo, M)
        kn_common.box("DoorLight", (0, .45, 2.1), (2.5, .1, 4.2), glow, geo, door, .0)  # what an open door shows
        spills.append(kn_lighting.light("LGT_Door_Spill", lights, (x, DOOR_Y - .5, 2.6), "#ffd9a0", 0, 2.0, (x, -4, .3)))
    scene.world = build_arena._world(name, **hall.WORLD)
    kn_lighting.light("LGT_Title_Key", lights, (-8, -19, 11), "#fff4e2", 6000 * lamps, 10, (0, ROW_Y, 1.5))
    kn_lighting.light("LGT_Title_Rim", lights, (9, 0, 8), "#d6ccff", 1800 * lamps, 8, (2, ROW_Y, 1.5))

    def swing_open(f):
        """The doors open just before the first letter steps out, and their light falls on the floor."""
        wide = smooth(span(f, 2, 13))
        for hinge, side in hinges:
            hinge.rotation_euler.z = side * SWING * wide  # towards the audience
            hinge.keyframe_insert("rotation_euler", index=2, frame=f)
        for light in spills:
            light.data.energy = 1500 * lamps * wide
            light.data.keyframe_insert("energy", frame=f)

    def step_out(obj, foot, _index, t):
        """A letter leaves its door small, takes two steps and is full size on its mark."""
        door = Vector((min(DOOR_XS, key=lambda x: abs(x - foot.x)), DOOR_Y - .4, FLOOR + .15))  # on its plinth
        obj.location = door.lerp(foot, smooth(t)) + Vector((0, 0, abs(math.sin(t * math.tau)) * .35 * (1 - t)))
        size = .4 + .6 * back_out(t) if t > 0 else 0
        obj.scale = (size, size, size)
        obj.rotation_euler.z = math.sin(t * math.tau) * .22 * (1 - t)  # it waddles, and stands straight at the end

    return Place(
        origin=Vector((0, ROW_Y, FLOOR)), rise=0.0,
        hidden=Vector((5.4, 3.6, -2.2)),  # under the floor behind the last door
        peek=Vector((5.9, 2.9, 6.2)),     # eyes over its gable
        hover=Vector((5.6, -1.2, 5.4)),   # over the end of the name
        cam_low=Vector((-10.0, -14.5, .7)), aim_low=Vector((-3.5, ROW_Y, 1.7)),  # down on the floor by the first letters
        cam_hold=Vector((0, -27.5, 5.2)), aim_hold=Vector((0, -1, 2.7)),         # the name before all four doors
        arrive=step_out, step=swing_open,
    )
