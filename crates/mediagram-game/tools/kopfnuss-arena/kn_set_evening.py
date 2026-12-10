"""The category hall in the evening (Stammpublikum's votes): the same four doors with the house lights down, each in
its own warm pool, a lit marquee board over each and a red runner from each door towards the players. Built from
the look mockup of 2026-12-09."""
import kn_set_doors
from kn_common import box
from kn_dressing import bulbs, row, spots
from kn_lighting import light

WORLD = {"ambient": "#1c1238", "strength": .035, "reflections": .15}
DOORS = [(i - 1.5) * 3.6 for i in range(4)]
SPOTS = row(-1.2, .06, 8, 1.75, .12)


def build(root, geo, fxc, lights, M):
    kn_set_doors.hall(root, geo, fxc, M, tag="Evening")
    for x in DOORS:
        # the show's name gets a lit board on the wall instead of being written on it
        box("MarqueeFrame", (x, 7.1, 6.45), (2.9, .14, .78), M["gold"], geo, root, .03)
        box("MarqueeBoard", (x, 7.01, 6.45), (2.66, .06, .56), M["marqueeBoard"], geo, root, .0)
        points = [(x - 1.34 + j * 2.68 / 13, 7.0, 6.45 + side * .335) for side in (-1, 1) for j in range(14)]
        bulbs("MarqueeBulbs", points, .042, M["marqueeBulb"], geo, root)
        # a red runner from the door towards the players: tonight the regulars are expected
        box("Runner", (x, -2.05, .075), (1.9, 5.5, .05), M["velvetRed"], geo, root, .0, tex=.5)
    spots("Evening", SPOTS, geo, root)
    # house lights down: every door stands in its own warm pool, the wall glows only behind the doors
    for x in DOORS:
        light("LGT_Eve_DoorSpot", lights, (x, -6.5, 12.0), "#ffcf8f", 2600, .35, (x, 1.0, 2.3), "SPOT", 27)
        light("LGT_Eve_Halo", lights, (x, 6.4, .25), "#8a5cff", 650, .4, (x, 7.2, 5.5), "SPOT", 62)
        # a small pool on each runner, so the red reads all the way to the players
        light("LGT_Eve_Runner", lights, (x, -3.2, 8.5), "#ffb98a", 520, .5, (x, -2.6, 0), "SPOT", 44)
    light("LGT_Eve_Front", lights, (-4, -14, 7.5), "#ffe1c2", 900, 10, (0, -1, 1.4))
