"""The show staircase the intro film ends on, live: black gloss steps edged with white light rising to a portal in
an LED frame, light towers in cyan and magenta either side, and at the foot a row of glowing rings where the
players stop after walking in. The audience sits behind the cameras, so nothing of it is built here."""
from mathutils import Vector

from kn_common import box, cylinder, empty, ring
from kn_dressing import beam, bulbs, fx_quad, fx_ring, row, spots
from kn_lighting import light
from kn_materials import neon

WORLD = {"ambient": "#140a2e", "strength": .05, "reflections": .12}
STEPS, RISE, RUN, WIDTH = 10, .34, .72, 7.2
FOOT_Y = 2.6                         # the bottom step's front edge
TOP = STEPS * RISE                   # the landing's height
LANDING_Y = FOOT_Y + STEPS * RUN     # where the landing begins
PORTAL = Vector((0, LANDING_Y + 1.6, TOP))  # the middle of the portal's threshold
OPENING = (3.2, 4.4)                 # the portal's light, wide and high
RINGS = row(-1.5, 0, 8, 1.7, .22)    # the players' places before the stairs, bowed towards the camera, with room
                                     # between them and the bottom step for the one coming down
GLOWS = (("pink", "#ff4e9a"), ("mint", "#56e3cf"), ("gold", "#ffd34e"), ("blue", "#52a8ff"))


def _stairs(root, geo, M):
    for i in range(STEPS):
        top = (i + 1) * RISE
        box("Step", (0, FOOT_Y + (i + .5) * RUN, top / 2), (WIDTH, RUN, top), M["stageFloor"], geo, root, .02, tex=.6)
        # the white line on every nose, as in the film: what draws the staircase out of the dark
        box("StepLight", (0, FOOT_Y + i * RUN + .04, top - .02), (WIDTH - .08, .07, .05), M["stepGlow"], geo, root, 0, tex=.3)
    box("Landing", (0, LANDING_Y + 1.8, TOP / 2), (WIDTH + 3.2, 3.6, TOP), M["stageFloor"], geo, root, .02, tex=.5)
    box("LandingLight", (0, LANDING_Y + .04, TOP - .02), (WIDTH + 3.1, .07, .05), M["stepGlow"], geo, root, 0, tex=.3)
    for side in (-1, 1):  # the stair's cheeks, edged in gold
        for i in range(STEPS):
            top = (i + 1) * RISE
            box("StairCheek", (side * (WIDTH / 2 + .15), FOOT_Y + (i + .5) * RUN, top / 2 + .06), (.3, RUN, top + .12), M["ink"], geo, root, 0, tex=.3)
        rail = [(side * (WIDTH / 2 + .15), FOOT_Y + i * RUN, (i + 1) * RISE + .13) for i in range(STEPS + 1)]
        bulbs("CheekLights", rail, .06, M["warmGlow"], geo, root, tex=.3)


def _portal(root, geo, fxc, lights, M):
    w, h = OPENING
    at = PORTAL + Vector((0, .4, 0))
    box("PortalLight", at + Vector((0, .2, h / 2)), (w, .1, h), M["portalWhite"], geo, root, 0, tex=.4)
    for (fw, fh, bar, mat, name) in ((w, h, .32, "gold", "PortalFrame"), (w + 2.2, h + 1.3, .5, "ink", "PortalSurround")):
        sides = (((0, fh + bar / 2), (fw + 2 * bar, bar)),          # lintel
                 ((-(fw + bar) / 2, fh / 2), (bar, fh)),
                 (((fw + bar) / 2, fh / 2), (bar, fh)))
        for (x, z), (sx, sz) in sides:
            box(name, at + Vector((x, 0, z)), (sx, .5, sz), M[mat], geo, root, .03)
    # the LED border of the outer frame: dots up one side, over the top and down the other
    fw, fh = w + 2.2, h + 1.3
    edge = [(-fw / 2 - .25, 0, z) for z in [k * .3 for k in range(1, int(fh / .3) + 1)]]
    edge += [(x, 0, fh + .25) for x in [-fw / 2 + k * .3 for k in range(int(fw / .3) + 1)]]
    edge += [(fw / 2 + .25, 0, z) for z in [k * .3 for k in range(int(fh / .3), 0, -1)]]
    bulbs("PortalDots", [at + Vector(p) + Vector((0, -.27, 0)) for p in edge], .07, M["warmGlow"], geo, root)
    fx_quad("PortalSparkle", at + Vector((0, -.32, fh / 2 + .1)), fw + .9, fh + .8, "sparkle", "#fff1d4", fxc, root, upright=True)
    # the light that pours out of the portal down the stairs
    light("LGT_Entrance_Portal", lights, at + Vector((0, -.3, h / 2)), "#fff4e6", 2600, 3.0, (0, FOOT_Y, 0))
    empty("EntrancePortal", geo, root, at=PORTAL)
    # the way a player walks in: out of the portal, over the landing to the top step, down to the foot, onto the ring
    empty("EntranceTop", geo, root, at=(0, LANDING_Y, TOP))
    empty("EntranceFoot", geo, root, at=(0, FOOT_Y - .6, 0))


def _towers(root, geo, fxc, M):
    """Tall panels either side of the stairs, striped with light, cyan nearer the stairs and magenta outside."""
    for side in (-1, 1):
        for k, (x, y, h) in enumerate(((WIDTH / 2 + 1.4, LANDING_Y - 1.0, 8.6), (WIDTH / 2 + 3.4, LANDING_Y - 3.2, 7.4), (WIDTH / 2 + 5.6, LANDING_Y - 5.6, 6.2))):
            box("LightTower", (side * x, y, h / 2), (1.1, .9, h), M["ink"], geo, root, .03, tex=.4)
            glow, color = ("blue", "#52a8ff") if k % 2 == 0 else ("pink", "#ff4e9a")
            for dx in (-.3, 0, .3):
                box("TowerStrip", (side * x + dx, y - .47, h / 2), (.07, .05, h - .4), M[glow + "Glow"], geo, root, 0, tex=.3)
            fx_quad("TowerHaze", (side * x, y - .6, h / 2), 1.6, h + .4, "column", color, fxc, root, upright=True)
    box("BackWall", (0, LANDING_Y + 4.2, 6), (34, .4, 12), M["ink"], geo, root, 0, tex=.3)
    cylinder("StudioFloor", (0, 0, -.1), 30, .2, M["stageFloor"], geo, root, 96, tex=.7)


def _rings(root, geo, fxc, M):
    for i, at in enumerate(RINGS):
        glow, color = GLOWS[i % len(GLOWS)]
        pad = empty(f"EntrancePad_{i + 1}", geo, root, at=at)
        cylinder("RingDisc", (0, 0, .04), .78, .08, M["ink"], geo, pad, 40, tex=.4)
        ring("RingLight", (0, 0, .09), .8, .05, M[glow + "Glow"], geo, pad, count=48)
        fx_ring("RingGlow", .12, .8, .35, "ring", color, fxc, pad, segments=48)
    spots("Entrance", [(x, y, .09) for x, y, _ in RINGS], geo, root)
    # Walter Nuss waits at the foot of the stairs, left of where the players come down
    empty("EntranceHost", geo, root, at=(-WIDTH / 2 - 1.2, FOOT_Y - .4, 0))


def build(root, geo, fxc, lights, M):
    M["stepGlow"] = neon("StepGlow", "#fff6ea", 18)
    M["portalWhite"] = neon("PortalWhite", "#fff8ef", 9)
    _stairs(root, geo, M)
    _portal(root, geo, fxc, lights, M)
    _towers(root, geo, fxc, M)
    _rings(root, geo, fxc, M)
    for (sx, tx), color in zip(((-10, 3), (-5, 5), (5, -5), (10, -3)), ("#ff3fd2", "#3ff0ff", "#ff3fd2", "#3ff0ff")):
        beam("StairBeam", (sx, LANDING_Y + 2, 14), (tx, FOOT_Y + 2, 0), 2.2, color, fxc, root)
    light("LGT_Entrance_Key", lights, (0, -10, 12), "#ffe9c8", 2600, 1.5, (0, FOOT_Y, 1), "SPOT", 60)
    light("LGT_Entrance_Pink", lights, (-11, 4, 8), "#ff3fd2", 1400, 6, (0, FOOT_Y, 1))
    light("LGT_Entrance_Cyan", lights, (11, 4, 8), "#3ff0ff", 1400, 6, (0, FOOT_Y, 1))
    light("LGT_Entrance_Players", lights, (0, -14, 5), "#fff0e0", 1800, 10, (0, 0, 1.2))
