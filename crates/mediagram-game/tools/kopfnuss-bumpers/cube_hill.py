"""The Gipfelsturm hill: a corner stack of candy cubes, twenty steps, seen over its edge.

Step n has 21 - n cubes to stand on; the summit is a single cube with the star over it. The bumper builds its own
because the game's Climb set still has ten slabs; once the set has this hill, the bumper should stand in the set's.
"""
import math
import random

from mathutils import Vector

import kn_common
import kn_materials
import kn_set_pyramid

STEPS, EDGE = 20, .85  # a cube is as deep as the set's tread, so a player still has room to stand
U, V = Vector((.7071, -.7071, 0)), Vector((-.7071, -.7071, 0))  # the two ways down from the summit
CORNER = Vector((0, 7.0, 0))


def build(geo, M, parent=None):
    """Stack the hill at its true size under `parent` and return the top of the summit cube, in the parent's space."""
    rng = random.Random(4)
    for layer in range(STEPS):
        reach = STEPS - 1 - layer
        height = Vector((0, 0, (layer + .5) * EDGE))
        for a in range(reach + 1):
            for b in range(reach + 1 - a):
                # a hair smaller than its cell and a hair out of true, so the hill reads as stacked, not carved
                cube = kn_common.box("CandyCube", CORNER + (a * U + b * V) * EDGE + height, (EDGE - .03,) * 3,
                                     M[f"tier{layer % 10}"], geo, parent, .05)
                cube.rotation_euler.z = math.pi / 4 + math.radians(rng.uniform(-1.2, 1.2))
        side = CORNER + reach * U * EDGE + height + U * (EDGE / 2 + .012) + Vector((0, 0, -.17))
        label = kn_set_pyramid._label(f"ClimbNumber_{layer + 1}", str(layer + 1), side, .46, M["cream"], geo, parent)
        label.rotation_euler.z = math.pi / 4
    summit = CORNER + Vector((0, 0, STEPS * EDGE))
    star = [(summit.x + math.cos(a) * r, summit.z + 2.5 + math.sin(a) * r) for a, r in
            ((math.pi / 2 + j * math.pi / 5, 1.2 if j % 2 == 0 else .55) for j in range(10))]
    # lacquer, not the kit's gold: seen by a camera, gold leaf mirrors the dark and comes out black
    kn_common.prism("SummitStar", star, summit.y - .12, summit.y + .12,
                    kn_materials.lacquer("CubeHillStar", "#ffc928", .25, .8), geo, parent)
    kn_common.cylinder("StarPole", (summit.x, summit.y, summit.z + .75), .06, 1.5, M["brass"], geo, parent, 12)
    return summit
