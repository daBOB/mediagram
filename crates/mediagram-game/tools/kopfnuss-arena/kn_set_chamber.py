"""The chamber (Gleich und Gleich, Der Reihe nach): every player inside a round glass chamber, little cards
flying round them, three huge copper pipes bolted to it. Built from the look mockup of 2026-11-24 (version 2)."""
import math
import random

from mathutils import Euler, Vector

from kn_common import ball, box, cylinder, fx, place, pydata, ring, tube
from kn_beat import beat
from kn_dressing import bulbs, cyclorama, row, spots
from kn_lighting import light
from kn_pipes import flange, hoop_x, lathe, pipe

WORLD = {"ambient": "#0e2e36", "strength": .4, "reflections": .6}
R, BASE, WALL_TOP, DOME, NECK = 5.4, .5, 5.0, 1.8, 1.6  # chamber radius, floor, wall top, dome rise, top opening
PORT_Z, RISER_X = 3.4, 9.2  # height of the side ports, and where the side pipes rise
SPOTS = row(-2.2, BASE + .18, 8, 1.15, .12)


def dome_radius(z):
    """How wide the chamber is at height z."""
    if z <= WALL_TOP:
        return R
    return NECK + (R - NECK) * math.cos(math.asin(min(1.0, (z - WALL_TOP) / DOME)))


def _chamber(root, geo, M):
    cylinder("ChamberPlinth", (0, 0, BASE / 2), R + .75, BASE, M["petrol"], geo, root, 96)
    ring("PlinthTrim", (0, 0, BASE), R + .75, .07, M["brass"], geo, root, count=96)
    cylinder("BlowerDeck", (0, 0, BASE + .03), R - .1, .06, M["iron"], geo, root, 96)
    for radius in (2.4, 3.4, 4.4, 5.05):
        ring("DeckRing", (0, 0, BASE + .07), radius, .035, M["brass"], geo, root, count=96)
    cylinder("BlowerLight", (0, 0, BASE + .07), 1.55, .04, M["mintGlow"], geo, root, 48)
    for i in range(6):  # the fan over the blower's light
        a = math.tau * i / 6
        blade = box("FanBlade", (math.cos(a) * .82, math.sin(a) * .82, BASE + .16), (1.25, .5, .03), M["iron"], geo, root, .01)
        blade.rotation_euler = Euler((.3, 0, a))
    cylinder("FanHub", (0, 0, BASE + .17), .3, .16, M["brass"], geo, root, 24)
    ring("BlowerRim", (0, 0, BASE + .1), 1.62, .08, M["brass"], geo, root, count=64)
    # the glass is drawn by the TV, see-through, so the players inside show: it is tagged, not baked
    fx(lathe("ChamberGlass", [(R, BASE + .1), (R, WALL_TOP)], M["glass"], geo, root), "glass", "#bfeee6")
    rise = [WALL_TOP + DOME * math.sin(math.pi / 2 * k / 16) for k in range(17)]
    fx(lathe("ChamberDome", [(dome_radius(z), z) for z in rise], M["glass"], geo, root), "glass", "#bfeee6")
    for z, thick in ((BASE + .14, .17), (WALL_TOP, .15)):
        ring("ChamberHoop", (0, 0, z), R, thick, M["brass"], geo, root, count=128)
    ring("ChamberNeck", (0, 0, WALL_TOP + DOME), NECK, .2, M["brass"], geo, root, count=64)
    for i in range(12):  # six posts, twelve dome ribs: few enough that it reads as glass, not as a cage
        a = math.radians(i * 30)
        x, y = math.cos(a), math.sin(a)
        if i % 2:  # posts at 30°, 90°, …: the front one stands in the middle gap of the row, the others outside it
            tube("ChamberPost", [(x * R, y * R, BASE + .14), (x * R, y * R, WALL_TOP)], .09, M["brass"], geo, root, sides=12)
        arc = [(x * dome_radius(z), y * dome_radius(z), z)
               for z in (WALL_TOP + DOME * math.sin(math.pi / 2 * k / 14) for k in range(15))]
        tube("DomeRib", arc, .06, M["brass"], geo, root, sides=12)
    for i, (x, y, z) in enumerate(SPOTS):
        cylinder("PlayerDisc", (x, y, BASE + .12), .5, .12, M["ink"], geo, root, 40)
        ring("PlayerRing", (x, y, BASE + .18), .52, .04, M["goldGlow" if i % 2 else "mintGlow"], geo, root, count=48)


def _pipework(root, geo, M):
    """Three huge pipes, each bolted to a port of its own: straight up from the dome's neck, and out of each
    side wall and up. Nothing bends towards or away from the camera, and no pipe ends in another."""
    top = WALL_TOP + DOME
    tube("DomeNeck", [(0, 0, top - .05), (0, 0, top + .6)], NECK + .1, M["brass"], geo, root, sides=32)
    tube("PipeTop", [(0, 0, top + .1), (0, 0, 22)], 1.5, M["copper"], geo, root, sides=28)
    for z in (top + .8, top + 3.7, top + 6.7):
        flange((0, 0, z), (0, 0, 1), 1.5, M, geo, root)
    for side in (-1, 1):
        wall = side * R
        # a flat brass plate set into the round wall, so the port has a flat face to bolt to
        box("PortPlate", (wall, 0, PORT_Z), (.34, 3.3, 3.2), M["brass"], geo, root, .07)
        for dy in (-1.4, 1.4):
            for dz in (-1.35, 1.35):
                ball("PortBolt", (wall + side * .2, dy, PORT_Z + dz), (.09,) * 3, M["copper"], geo, root, segments=6)
        tube("PortNozzle", [(wall - side * .3, 0, PORT_Z), (wall + side * .85, 0, PORT_Z)], 1.33, M["brass"], geo, root, sides=28)
        hoop_x("PortRim", (wall - side * .3, 0, PORT_Z), 1.33, .09, M["brass"], geo, root)
        pipe("PipeSide", [(wall - side * .2, 0, PORT_Z), (side * RISER_X, 0, PORT_Z), (side * RISER_X, 0, 22)], 1.15,
             M["copper"], geo, root, 2.0)
        for at, heading in (((wall + side * .85, 0, PORT_Z), (side, 0, 0)), ((side * (RISER_X - 2.0), 0, PORT_Z), (side, 0, 0)),
                            ((side * RISER_X, 0, PORT_Z + 2.0), (0, 0, 1)), ((side * RISER_X, 0, PORT_Z + 5.2), (0, 0, 1))):
            flange(at, heading, 1.15, M, geo, root)
    # a pressure gauge on the left riser and a gate valve on the right run: small things that give the pipes their size
    gx = -RISER_X + .3
    tube("GaugeStem", [(gx, -1.1, 7.0), (gx, -1.5, 7.0)], .1, M["brass"], geo, root)
    for part, radius, depth, y, mat in (("GaugeCase", .6, .22, -1.55, "brass"), ("GaugeFace", .5, .03, -1.67, "ivory")):
        cylinder(part, (gx, y, 7.0), radius, depth, M[mat], geo, root, 40).rotation_euler = Euler((math.pi / 2, 0, 0))
    box("GaugeNeedle", (gx, -1.69, 7.1), (.05, .02, .44), M["signalRed"], geo, root, 0).rotation_euler = Euler((0, -.7, 0))
    vx, vy = R + 1.32, -1.62
    tube("ValveStem", [(vx, -1.05, PORT_Z), (vx, vy, PORT_Z)], .1, M["brass"], geo, root)
    ring("ValveWheel", (vx, vy, PORT_Z), .6, .075, M["signalRed"], geo, root, count=40, vertical=True)
    for a in (0, math.pi / 2):
        dx, dz = math.cos(a) * .6, math.sin(a) * .6
        tube("ValveSpoke", [(vx - dx, vy, PORT_Z - dz), (vx + dx, vy, PORT_Z + dz)], .045, M["signalRed"], geo, root)
    ball("ValveHub", (vx, vy, PORT_Z), (.14,) * 3, M["brass"], geo, root, segments=12)
    # far behind, a main along the hall's wall: the three pipes pass in front of it, they do not join it
    arc = [(math.cos(a) * 18.7, math.sin(a) * 18.7, 10.4) for a in (math.pi * k / 96 for k in range(97))]
    tube("WallMain", arc, .8, M["copper"], geo, root, sides=16, tex=.4)


def _hall(root, geo, M):
    cylinder("HallFloor", (0, 0, -.25), 21, .5, M["chamberFloor"], geo, root, 96, tex=.5)
    for radius in (7.4, 7.85):
        ring("FloorInlay", (0, 0, .01), radius, .05, M["brass"], geo, root, count=128)
    cyclorama("HallWall", 19.5, 0, math.pi, 17, M["chamberWall"], geo, root, z=-.1)
    for z, thick in ((1.5, .26), (2.35, .16)):
        ring("WallPipe", (0, 0, z), 19.5 - thick * .6, thick, M["copper"], geo, root, start=0, end=math.pi, count=96, tex=.4)
    lamps = [(math.cos(a) * 19.35, math.sin(a) * 19.35, 5.4) for a in (math.radians(22 + i * 17) for i in range(9))]
    bulbs("WallLamp", lamps, .24, M["goldGlow"], geo, root)


def _cards(rng, count, where):
    """Little cards, each turned its own way, as one mesh per colour."""
    batches = {key: ([], []) for key in ("answer0", "answer1", "answer2", "answer3", "paper")}
    for _ in range(count):
        at = where()
        verts, faces = batches[rng.choice(list(batches))]
        w = rng.uniform(.22, .4)
        size = Vector((w, w * rng.uniform(.55, .85), .014))
        turn = Euler([rng.uniform(0, math.tau) for _ in range(3)]).to_matrix()
        first = len(verts)
        verts += [tuple(at + turn @ Vector((sx * size.x / 2, sy * size.y / 2, sz * size.z / 2)))
                  for sz in (-1, 1) for sy in (-1, 1) for sx in (-1, 1)]
        faces += [tuple(first + i for i in quad) for quad in
                  ((0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5))]
    return batches


def _pieces(root, geo, M, rng):
    def free(p):  # nothing in a player or between a player and the glass in front: a card over a face reads as a beak
        return not (p.z < 3.3 and any(abs(p.x - x) < .8 and p.y < y + 1.0 for x, y, _ in SPOTS))

    def anywhere():
        while True:
            z = rng.triangular(BASE + .5, WALL_TOP + DOME - .35, 3.6)
            reach, a = (dome_radius(z) - .4) * math.sqrt(rng.random()), rng.uniform(0, math.tau)
            p = Vector((reach * math.cos(a), reach * math.sin(a), z))
            if free(p):
                return p
    for key, (verts, faces) in _cards(rng, 380, anywhere).items():
        place("Pieces_" + key, pydata("Pieces_" + key, verts, faces), M[key + "Card"], geo, root)
    # the beat: a puff of cards blown in through the left port, out of it and back
    mouth = Vector((-R + .4, 0, PORT_Z))
    puff = _cards(rng, 40, lambda: Vector((rng.uniform(0, 3.4), rng.uniform(-1.2, 1.2) - .4, rng.uniform(-1.0, 1.0))))
    verts, faces = [], []
    for part_verts, part_faces in puff.values():
        faces += [tuple(len(verts) + i for i in f) for f in part_faces]
        verts += part_verts
    burst = place("ChamberBeatPuff", pydata("ChamberBeatPuff", verts, faces), M["paperCard"], geo, root, mouth)
    beat("Chamber", burst, "scale", [(0, (.001,) * 3), (.35, (1.1,) * 3), (.9, (1,) * 3), (1.3, (.001,) * 3)], bake=1.0)


def build(root, geo, fxc, lights, M):
    _hall(root, geo, M)
    _chamber(root, geo, M)
    _pipework(root, geo, M)
    _pieces(root, geo, M, random.Random(11))
    spots("Chamber", SPOTS, geo, root)
    light("LGT_Chamber_Key", lights, (-7, -17, 15), "#ffe9cf", 6500, 12, (0, 0, 3.2))
    light("LGT_Chamber_Fill", lights, (13, -13, 7), "#a9ecff", 1500, 10, (0, 0, 3.2))
    light("LGT_Chamber_Top", lights, (0, -.6, WALL_TOP + DOME - .45), "#fff1d6", 2200, 3.0, (0, -1.6, BASE))
    light("LGT_Chamber_Blower", lights, (0, 0, BASE + .3), "#56e3cf", 380, 2.6, (0, 0, 6))
    for side in (-1, 1):
        light("LGT_Chamber_Rim", lights, (side * 10, 11, 9.5), "#ff9d5c", 5200, .6, (0, 0, 3.6), "SPOT", 55)
        # metal needs a lamp it can mirror, small, or the glass mirrors it as a plate
        light("LGT_Chamber_PipeWash", lights, (side * 5, -10, 15), "#ffd9a8", 2600, 2.4, (side * RISER_X, 0, 7.5)).visible_glossy = True
    light("LGT_Chamber_TopPipeWash", lights, (0, -10, 15), "#ffd9a8", 2200, 2.4, (0, 0, 9.5)).visible_glossy = True
    for x in (-11, 0, 11):
        light("LGT_Chamber_Wall", lights, (x, 9.5, .6), "#3fd6cb", 1700, 5, (x * 1.25, 19, 7.5))
