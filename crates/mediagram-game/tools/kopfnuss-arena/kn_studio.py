"""The TV studio arena a guest round plays in, after the Hot Seat's stage: a dark floor that takes light, the round's
one big prop on a round riser with a glowing ring, footlights before it, one hard spot from the side, and the house
beyond lost in the dark but for its aisle lights and the lamps of the rig."""
import math

from mathutils import Vector

from kn_common import cylinder, ring, tube
from kn_dressing import bulbs, row, spots
from kn_lighting import light

WORLD = {"ambient": "#5a66c8", "strength": .012, "reflections": .04}  # past the light there is nothing
RISER = Vector((0, 4.6, .5))  # the middle of the riser's top, where the round's prop stands
SPOTS = row(-3.0, 0, 8, 1.75, .15)


def arena(name, root, geo, lights, M, glow, radius=5.2, key="#fff1d6"):
    """Build the arena for the set `name` round a riser of `radius`, glowing in the material `glow`. The prop is
    the caller's: it stands on RISER and is lit by the key spot from the right and a rim in the round's colour."""
    # painted grey, not black: only a floor that takes light shows where a spot is pointing
    cylinder("StudioFloor", (0, 0, -.1), 30, .2, M["studioFloor"], geo, root, 96, tex=.7)
    cylinder("PropRiser", (RISER.x, RISER.y, .25), radius, .5, M["ink"], geo, root, 64)
    ring("PropRiserGlow", RISER, radius, .07, M[glow], geo, root, count=96)
    ring("FloorGlow", (RISER.x, RISER.y, .02), radius + 1.5, .04, M[glow], geo, root, count=96)
    front = [(RISER.x + math.cos(a) * (radius + 2.6), RISER.y + math.sin(a) * (radius + 2.6), .16)
             for a in (math.radians(205 + k * 130 / 14) for k in range(15))]
    bulbs("Footlights", front, .16, M["footlight"], geo, root)
    for cup in front:  # each bulb in a small brass cup, so it stands on the floor
        cylinder("FootlightCup", (cup[0], cup[1], .05), .2, .1, M["brass"], geo, root, 16, tex=.3)
    # the house: three terraces in the dark, each drawn only by its row of aisle lights
    for k, (reach, z) in enumerate(((21.0, .9), (23.2, 1.8), (25.4, 2.7))):
        arc = [(math.cos(a) * reach, math.sin(a) * reach, z) for a in (math.radians(18 + j * 144 / 40) for j in range(41))]
        tube("HouseTerrace", [(x, y, z - .45) for x, y, z in arc], .45, M["ink"], geo, root, sides=8, tex=.2)
        bulbs("AisleLights", arc[::2], .07, M["footlight"], geo, root, tex=.3)
    # the rig: a ring of lamps high over the stage, seen as their glowing faces
    ring("RigTruss", (0, 2, 12.5), 13.0, .12, M["ink"], geo, root, count=96, tex=.2)
    for j in range(9):
        a = math.radians(30 + j * 15)
        at = Vector((math.cos(a) * 13.0, 2 + math.sin(a) * 13.0, 12.2))
        can = cylinder("RigLamp", at, .32, .6, M["ink"], geo, root, 16, tex=.3)
        can.rotation_euler = (RISER - at).to_track_quat("-Z", "Y").to_euler()
        face = cylinder("RigLampFace", at + (RISER - at).normalized() * .31, .26, .03, M[glow if j % 2 else "footlight"], geo, root, 16)
        face.rotation_euler = can.rotation_euler
    spots(name, SPOTS, geo, root)
    aim = RISER + Vector((0, 0, 3.2))
    light(f"LGT_{name}_Key", lights, RISER + Vector((6, -8, 14)), key, 9000, .25, aim, "SPOT", 46)  # from one side: shape
    light(f"LGT_{name}_Fill", lights, (10, -24, 12), "#5a78ff", 700, 16, (0, -3, 2))
    light(f"LGT_{name}_Players", lights, (-4, -17, 9), "#fff0e0", 2400, 10, (0, -3, 1.2))


def rim(name, lights, color, energy=5000):
    """A light from behind in the round's colour: it draws the prop's edge out of the dark."""
    for side in (-1, 1):
        light(f"LGT_{name}_Rim", lights, RISER + Vector((side * 7, 8, 7)), color, energy, .5, RISER + Vector((0, 0, 2.5)), "SPOT", 50)
