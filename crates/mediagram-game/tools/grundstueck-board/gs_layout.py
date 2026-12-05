"""Where everything of the Grundstück board lies, without Blender: the 40 fields round a square, the 22 plots,
the board camera, and where a point of the town lands in the board picture. Shared by the Blender builder and
the photo tools.

World metres: x east, y north. The street loop's middle lines run round the square (0, 0)-(SIDE, SIDE). As on
the original's board, field 0 (Rathaus, the start) is the bottom-right corner and play runs clockwise as seen
from above: west along the south side, north, east along the north side, south. A corner field is CORNER metres
of street, any other field STEP metres. Plots lie outside the loop, so the middle of the board stays open.
Fields are numbered as in design/grundstueck-design.md.
"""
import json
import math
import sys

import numpy as np

STEP, CORNER = 24.0, 36.0
SIDE = 9 * STEP + CORNER                               # street middle line, corner to corner
WIDE, FRONT, BACK, HEDGE = 24.0, 6.0, 36.0, 35.4      # a plot: its width, its front and back from the street's middle
GROUPS = {"A": (1, 3), "B": (6, 8, 9), "C": (11, 13, 14), "D": (16, 18, 19),
          "E": (21, 23, 24), "F": (26, 27, 29), "G": (31, 32, 34), "H": (37, 39)}
PLOT_FIELDS = tuple(sorted(f for fields in GROUPS.values() for f in fields))
SPECIAL_FIELDS = {0: "rathaus", 10: "baumarkt", 20: "stadtpark", 30: "notar",
                  2: "ereignis", 7: "ereignis", 17: "ereignis", 22: "ereignis", 33: "ereignis", 36: "ereignis",
                  4: "finanzamt", 38: "stadtkasse", 5: "bahnhof", 15: "busbahnhof", 25: "strassenbahn",
                  35: "fahrradstation", 12: "gaswerk", 28: "wasserturm"}
BOARD = (6144, 6144)                                   # the board picture, in pixels: square, like the board
CAMERA = dict(at=(SIDE / 2, SIDE / 2, 0.0), pitch=89.9, bearing=180.0, distance=520.0, lens=50.0)
SUN = dict(up=32.0, bearing=228.0)                     # late afternoon from the south-west

_SIDES = [  # field 10k is the corner where side k starts: its point, the walking direction, the outward normal
    ((SIDE, 0.0), (-1, 0), (0, -1)), ((0.0, 0.0), (0, 1), (-1, 0)),
    ((0.0, SIDE), (1, 0), (0, 1)), ((SIDE, SIDE), (0, -1), (1, 0)),
]


def spot(field):
    """The middle of a field on its street: where a pawn stands."""
    (cx, cy), (wx, wy), _ = _SIDES[field // 10]
    k = field % 10
    d = 0.0 if k == 0 else CORNER / 2 + STEP * (k - .5)
    return cx + wx * d, cy + wy * d


def outward(field):
    """The unit vector from a field's street out to its lot."""
    return _SIDES[field // 10][2]


def turn(field):
    """Degrees to turn a plot built north of a west-east street so it faces this field's street from outside."""
    return {(0, -1): 180.0, (-1, 0): 90.0, (0, 1): 0.0, (1, 0): -90.0}[outward(field)]


def to_world(field, x, y):
    """A point given as if the field's street ran west-east at y = 0 with its lot to the north and the field's
    middle at x = 0, in world metres."""
    sx, sy = spot(field)
    a = math.radians(turn(field))
    return sx + x * math.cos(a) - y * math.sin(a), sy + x * math.sin(a) + y * math.cos(a)


def plot_ground(field):
    """A plot's ground rectangle (from the fence at the pavement to its back hedge) as four (x, y) corners."""
    return [to_world(field, x, y) for x, y in ((-WIDE / 2, FRONT), (WIDE / 2, FRONT), (WIDE / 2, HEDGE), (-WIDE / 2, HEDGE))]


def _towards(bearing, pitch):
    a, p = math.radians(bearing), math.radians(pitch)
    return np.array((math.sin(a) * math.cos(p), math.cos(a) * math.cos(p), math.sin(p)))


def eye():
    """The board camera's position."""
    return np.array(CAMERA["at"]) + _towards(CAMERA["bearing"], CAMERA["pitch"]) * CAMERA["distance"]


def project(points, size=BOARD):
    """Pixel (x, y) in the board picture, top-left origin, of world points (n x 3, or n x 2 on the ground)."""
    p = np.atleast_2d(np.asarray(points, dtype=float))
    if p.shape[1] == 2:
        p = np.hstack([p, np.zeros((len(p), 1))])
    ahead = -_towards(CAMERA["bearing"], CAMERA["pitch"])
    right = np.cross(ahead, (0, 0, 1.0))
    right /= np.linalg.norm(right)
    up = np.cross(right, ahead)
    v = p - eye()
    scale = CAMERA["lens"] / 36.0 * size[0] / (v @ ahead)
    return np.stack([size[0] / 2 + (v @ right) * scale, size[1] / 2 - (v @ up) * scale], axis=1)


def board_map():
    """What the TV draws on the board picture, in its pixels: each field's pawn spot and the street's direction
    there (to stand several pawns side by side), each plot's ground outline (for its group's band and owner)."""
    group = {f: g for g, fields in GROUPS.items() for f in fields}
    fields = []
    for f in range(40):
        x, y = spot(f)
        wx, wy = _SIDES[f // 10][1]
        here, ahead = project([(x, y), (x + wx * 6, y + wy * 6)])
        way = (ahead - here) / max(float(np.linalg.norm(ahead - here)), 1e-6)
        entry = {"field": f, "kind": SPECIAL_FIELDS.get(f, "plot"), "spot": here.round(1).tolist(),
                 "along": way.round(4).tolist()}
        if f in PLOT_FIELDS:
            entry["group"], entry["outline"] = group[f], project(plot_ground(f)).round(1).tolist()
        fields.append(entry)
    return {"board": list(BOARD), "fields": fields}


if __name__ == "__main__" and sys.argv[1:2] == ["map"]:
    json.dump(board_map(), open(sys.argv[2], "w"), indent=1)
elif __name__ == "__main__":                            # self-check: the layout's own promises
    assert len(PLOT_FIELDS) == 22 and not set(PLOT_FIELDS) & set(SPECIAL_FIELDS)
    assert sorted(set(PLOT_FIELDS) | set(SPECIAL_FIELDS)) == list(range(40))
    assert spot(0) == (SIDE, 0) and spot(10) == (0, 0) and spot(20) == (0, SIDE) and spot(30) == (SIDE, SIDE)
    gaps = [math.dist(spot(f), spot((f + 1) % 40)) for f in range(40)]
    assert all(abs(g - (STEP if f % 10 not in (0, 9) else (STEP + CORNER) / 2)) < 1e-9 for f, g in enumerate(gaps)), gaps
    for f in PLOT_FIELDS:                               # every plot lies outside the loop, beside its own field
        cx, cy = np.mean(plot_ground(f), axis=0)
        assert not (0 < cx < SIDE and 0 < cy < SIDE) and math.dist((cx, cy), spot(f)) < BACK
    m = board_map()
    assert all(0 < e["spot"][0] < BOARD[0] and 0 < e["spot"][1] < BOARD[1] for e in m["fields"])
    print("self-check ok")
