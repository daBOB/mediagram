"""The Gipfelsturm (Climb): a hill of candy cubes stacked into a corner, twenty steps, on a cloud island under a
pastel sky. Step n has 21 - n cubes to stand on; the summit is a single cube with the star over it."""
import math
import random

import bpy
from mathutils import Vector

from kn_common import add_sphere, ball, box, cylinder, empty, place, prism, pydata, ring
from kn_beat import beat, merge
from kn_dressing import fx_quad
from kn_lighting import light
from kn_materials import lacquer

WORLD = {"ambient": "#ffe6f0", "strength": .4, "reflections": .5}
STEPS, EDGE = 20, .85  # a cube is as deep as the old tread, so a player still has room to stand
U, V = Vector((.7071, -.7071, 0)), Vector((-.7071, -.7071, 0))  # the two ways down from the summit
CORNER = Vector((0, 7.0, 0))
ISLAND = 16.5


def _label(name, body, at, size, mat, coll, parent=None):
    """A number or a word as a mesh, facing the front. Set dressing only: all game text stays HTML."""
    font = bpy.data.curves.new(name + "Font", "FONT")
    font.body = body
    font.align_x = "CENTER"
    font.size = size
    font.extrude = .012
    temp = bpy.data.objects.new(name + "Font", font)
    mesh = bpy.data.meshes.new_from_object(temp)
    bpy.data.objects.remove(temp)
    bpy.data.curves.remove(font)
    obj = place(name, mesh, mat, coll, parent, at)
    obj.rotation_euler.x = math.pi / 2
    return obj


def hill(geo, M, parent=None):
    """Stack the hill and return the top of the summit cube. Every cell is a hidden column with its step's cube
    on top, so each cube stands on something and the hollow behind the front never shows through a gap."""
    rng = random.Random(4)
    for k in range(STEPS):  # k = a + b: how far a cell lies from the summit's corner
        step = STEPS - k
        for a in range(k + 1):
            cell = CORNER + (a * U + (k - a) * V) * EDGE
            tier = M[f"tier{(step - 1) % 10}"]
            if step > 1:
                column = box("HillColumn", cell + Vector((0, 0, (step - 1) * EDGE / 2)), (EDGE - .03, EDGE - .03, (step - 1) * EDGE),
                             tier, geo, parent, 0, tex=.05)
                column.rotation_euler.z = math.pi / 4
            # a hair smaller than its cell and a hair out of true, so the hill reads as stacked, not carved
            cube = box("HillCube", cell + Vector((0, 0, (step - .5) * EDGE)), (EDGE - .03, EDGE - .03, EDGE), tier, geo, parent, .05, segments=2)
            cube.rotation_euler.z = math.pi / 4 + math.radians(rng.uniform(-1.2, 1.2))
        side = CORNER + k * U * EDGE + Vector((0, 0, (step - .5) * EDGE - .17)) + U * (EDGE / 2 + .012)
        _label(f"ClimbNumber_{step}", str(step), side, .46, M["cream"], geo, parent).rotation_euler.z = math.pi / 4
        middle = CORNER + ((k // 2) * U + (k - k // 2) * V) * EDGE
        empty(f"ClimbSpot_{step}", geo, parent, at=middle + Vector((0, 0, step * EDGE)))["step"] = step
    return CORNER + Vector((0, 0, STEPS * EDGE))


def _cloud(at, size, seed, geo, root, M, tex=.3, segments=16):
    rng = random.Random(seed)
    verts, faces = [], []
    for _ in range(7):
        offset = [rng.uniform(-1.6, 1.6) * size, rng.uniform(-.5, .5) * size, rng.uniform(-.2, .4) * size]
        radius = size * rng.uniform(.5, 1.0)
        add_sphere(verts, faces, offset, (radius, radius, radius * .72), segments)  # puffs sit a little flat
    return place("SugarCloud", pydata("SugarCloud", verts, faces), M["cloud"], geo, root, at, smooth=True, tex=tex)


def _summit(summit, root, geo, fxc, M):
    star = [(summit.x + math.cos(a) * r, summit.z + 2.5 + math.sin(a) * r) for a, r in
            ((math.pi / 2 + j * math.pi / 5, 1.2 if j % 2 == 0 else .55) for j in range(10))]
    # lacquer, not the kit's gold: seen by a camera, gold leaf mirrors the dark and comes out black
    shape = prism("SummitStar", star, summit.y - .12, summit.y + .12, lacquer("HillStar", "#ffc928", .25, .8), geo, root)
    pole = cylinder("StarPole", summit + Vector((0, 0, 1.1)), .06, 2.2, M["brass"], geo, root, 12)  # up into the star
    topper = merge("PyramidBeatStar", [shape, pole], geo, root, summit)
    # the beat: the star turns once on its pole
    beat("Pyramid", topper, "rotation_euler", [(0, (0, 0, 0)), (1.0, (0, 0, math.tau))])
    fx_quad("StarHalo", summit + Vector((0, .2, 2.5)), 5.0, 5.0, "halo", "#ffd34e", fxc, root, upright=True)


def build(root, geo, fxc, lights, M):
    # The camera looks down on the climb, so the backdrop is sky below as well as above: an island over the clouds.
    # The dome only lights the bake and shows in its reflections; the TV paints the sky itself, as a gradient.
    ball("SkyDome", (0, 0, 0), (90, 90, 90), M["candySky"], lights, None, segments=48)
    cylinder("CandyIsland", (0, 0, -.5), ISLAND, 1.0, M["candyFloor"], geo, root, 96, tex=.6)
    cylinder("CandyIslandBoard", (0, 0, -1.25), ISLAND + .8, .6, M["cream"], geo, root, 96, tex=.4)
    ring("CandyIslandRim", (0, 0, 0), ISLAND, .09, M["gold"], geo, root, count=96, tex=.6)
    _summit(hill(geo, M, root), root, geo, fxc, M)
    for k in range(5):
        ring("Rainbow", (0, 10.5, 0), 14.5 + k * .46, .23, M[f"bow{k}"], geo, root, tex=.6,
             start=0, end=math.pi, count=72, vertical=True)
    rng = random.Random(11)
    for k in range(13):  # a wreath of cloud the island rises out of
        a = math.radians(k * 360 / 13 + 12)
        reach = rng.uniform(19.0, 21.5)
        _cloud((math.cos(a) * reach, math.sin(a) * reach, rng.uniform(-2.2, -1.2)), rng.uniform(2.6, 3.6), 20 + k, geo, root, M, segments=12)
    for k in range(12):  # and the cloud sea behind it, falling away below
        at = (rng.uniform(-60, 60), rng.uniform(26, 80), rng.uniform(-16, -3))
        _cloud(at, rng.uniform(4.0, 7.0), 40 + k, geo, root, M, tex=.1, segments=10)  # far and soft: few texels, few faces
    for (x, y, r), tier in zip(((-14.0, -5, 1.2), (-13.6, 1, .9), (14.2, -4.5, 1.1), (13.8, 1.5, 1.3),
                                (-11.4, 7.6, 1.0), (11.2, 8, .9)), (2, 5, 7, 0, 4, 8)):
        ball("Gumdrop", (x, y, 0), (r, r, r * .95), M[f"tier{tier}"], geo, root, tex=.7)
    for (x, y, h), tier in zip(((-12.4, 4.6, 4.6), (12.6, 4.8, 4.0)), (9, 1)):
        cylinder("LollipopStick", (x, y, h / 2), .09, h, M["cream"], geo, root, 12)
        head = cylinder("LollipopHead", (x, y, h + .7), 1.15, .32, M[f"tier{tier}"], geo, root, 40)
        head.rotation_euler.x = math.pi / 2
        for radius in (.75, .38):
            ring("LollipopSwirl", (x, y - .17, h + .7), radius, .07, M["cream"], geo, root, vertical=True, count=32)
    light("LGT_Candy_Sun", lights, (16, -30, 34), "#fff2d8", 14000, 18, (0, 1, 7))
    light("LGT_Candy_Fill", lights, (-24, -12, 16), "#ffb6dc", 3600, 16, (0, 1, 7))
