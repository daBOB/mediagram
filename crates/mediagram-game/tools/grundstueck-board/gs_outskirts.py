"""The town round the Grundstück board: behind the lots of the north, west and east sides a row of trees and a
lane of houses with gardens, along the south the railway past the station; so every edge of the board picture
closes like a photo of a real small town.

Each side is built as if the board's street ran west-east along y = 0 from x = 0 to SIDE with the outside to the
north, then turned into place, like the lots.
"""
import numpy as np

import gs_amenity as a
import gs_materials as m
import gs_scene
from gs_house import house
from gs_layout import SIDE
from gs_mesh import Builder, turned

KINDS = ("tree_round", "tree_tall", "tree_wide")
LOOKS = [("#efe6d2", "clay_roof_tiles_02"), ("#e6dccb", "clay_roof_tiles"), ("#f3e3bd", "roof_tiles"),
         ("#e9e2d6", "clay_roof_tiles"), ("#f1dcc0", "clay_roof_tiles_02"), ("#dfe0d8", "roof_slates_03"),
         ("#eadfc9", "roof_tiles"), ("#f4ede0", "clay_roof_tiles")]
PLACES = {"north": (0.0, SIDE, 0.0), "west": (0.0, 0.0, 90.0), "east": (SIDE, SIDE, -90.0), "south": (SIDE, 0.0, 180.0)}
LANE = 58.0                                            # the lane behind the lots, from the board's street


def _lane_houses(coll, b, rng, y, plants, tag, homes, top=.03):
    """A lane along x at `y`, with houses facing it from the outer side every 15 to 22 metres. `top` differs
    between sides, so two lanes crossing in a far corner do not share a plane."""
    b.box((-90.0, y - 2.5, -.1), (SIDE + 90.0, y + 2.5, top), m.scan("asphalt_04", 4.0, tint="#7c7c7e", relief=.4))
    x, k = -86.0 + rng.uniform(0, 8), 0
    while x < SIDE + 76.0:
        w, d = rng.uniform(7.5, 11.0), rng.uniform(7.0, 9.5)
        plaster, tiles = LOOKS[rng.integers(len(LOOKS))]
        front = y + rng.uniform(6.0, 8.0)
        house(coll, turned((x, front)), f"far_house_{tag}_{k}", w=w, d=d, storeys=int(rng.integers(1, 3)),
              plaster=plaster, tiles=tiles, flowers=False)
        homes.append((x, front, x + w, front + d))
        b.box((x - 1.5, y + 2.6, -.1), (x + w + 1.5, front + d + 6.0, .01), m.grass(.02))
        if rng.random() < .7:
            plants.append((KINDS[rng.integers(3)], x + rng.uniform(0, w), front + d + 4.0, rng.uniform(7.0, 10.0)))
        x += w + rng.uniform(15.0, 22.0)
        k += 1


def _row(rng, x0, x1, step, y0, y1, h0, h1):
    """Trees in a loose row along x."""
    xs = np.arange(x0, x1, step) + rng.uniform(0, step * .4, len(np.arange(x0, x1, step)))
    return [(KINDS[i % 3], float(x), rng.uniform(y0, y1), rng.uniform(h0, h1)) for i, x in enumerate(xs)]


def _side(coll, name, seed):
    sub = gs_scene.part(coll, f"outskirts_{name}")
    b, homes, rng = Builder(f"outskirts_ground_{name}"), [], np.random.default_rng(seed)
    if name == "south":
        a.tracks(b, 46.0, -90.0, SIDE + 90.0)
        plants = _row(rng, -80.0, SIDE + 80.0, 14.0, 55.0, 60.0, 8.0, 11.0)
    else:
        plants = _row(rng, 8.0, SIDE - 8.0, 12.5, 42.0, 47.0, 8.5, 11.5)      # not into the corner lots
        _lane_houses(sub, b, rng, LANE, plants, name, homes, .03 if name == "north" else .035)
    clear = lambda x, y: all(not (x0 - 3 < x < x1 + 3 and y0 - 3 < y < y1 + 3) for x0, y0, x1, y1 in homes)
    plants = [p for p in plants if clear(p[1], p[2])]                               # no tree in a house
    b.object(sub)
    gs_scene.stand_all(sub, plants)
    gs_scene.frame(sub, coll, *PLACES[name])


def outskirts(coll):
    """All four sides round the board."""
    for seed, name in enumerate(PLACES):
        _side(coll, name, 1935 + seed)
