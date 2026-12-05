"""Exact 1:1 mirror of crates/mediagram-game/src/nachtwache/board.rs (86 playable stones)."""

import math

OUTER_LEN = 49
SPOKE_COUNT = 6
SPOKE_STEPS = 3
INNER_LEN = 18
SPOKE_START = OUTER_LEN
INNER_START = SPOKE_START + SPOKE_COUNT * SPOKE_STEPS
GATE_THRESHOLD_ID = INNER_START + INNER_LEN
TOTAL_TILES = GATE_THRESHOLD_ID + 1

SPOKE_ENTRIES = [48, 7, 15, 23, 31, 40]

REALM_COLORS_HEX = [
    "#8b5cf6",  # 0 Purple
    "#f97316",  # 1 Orange
    "#3b82f6",  # 2 Blue
    "#eab308",  # 3 Yellow
    "#ef4444",  # 4 Red
    "#22c55e",  # 5 Green
]

REALM_SEQUENCES = [
    ["fly", "key", "blank", "time", "gravestone", "duel", "blank", "blank"],      # 0 Purple (12:00)
    ["fly", "blank", "fate", "gravestone", "duel", "key", "time", "blank"],       # 1 Orange (02:00)
    ["black_hole", "fly", "blank", "key", "gravestone", "time", "duel", "blank"], # 2 Blue   (04:00)
    ["fly", "fate", "key", "blank", "gravestone", "duel", "time", "blank"],       # 3 Yellow (06:00)
    ["fly", "duel", "blank", "gravestone", "key", "time", "blank", "black_hole"], # 4 Red    (08:00)
    ["fate", "key", "fly", "gravestone", "time", "blank", "duel", "blank"],       # 5 Green  (10:00)
]


def hex_to_linear_rgba(hex_str: str, alpha: float = 1.0):
    h = hex_str.lstrip("#")
    r, g, b = (int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4))
    def srgb_to_lin(c):
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return (srgb_to_lin(r), srgb_to_lin(g), srgb_to_lin(b), alpha)


def build_tiles(board_radius: float = 10.0):
    """Returns list of 86 tile dicts in Blender XY plane (Z up; +Y = 12 o'clock / top of TV)."""
    tiles = []

    # Note on Blender XY: board.rs uses +X = 3 o'clock, -Y = 12 o'clock (canvas/SVG).
    # In Blender top-down (looking from -Y towards +Y), +Y is 12 o'clock (far/top of screen),
    # +X is 3 o'clock (right of screen). So blender_y = -canvas_y = -sin(angle)!
    outer_specs = []
    for s, seq in enumerate(REALM_SEQUENCES):
        if s == 5:
            outer_specs.append((None, "black_key", math.radians(180.0)))
        start_deg = -120.0 + s * 60.0
        if s == 4:
            a0, a1 = start_deg + 3.5, start_deg + 53.5
        elif s == 5:
            a0, a1 = start_deg + 6.5, start_deg + 56.5
        else:
            a0, a1 = start_deg + 3.75, start_deg + 56.25
        for k, kind in enumerate(seq):
            deg = a0 + (k / 7.0) * (a1 - a0)
            outer_specs.append((s, kind, math.radians(deg)))

    outer_r = 0.875 * board_radius
    for i, (realm, kind, ang) in enumerate(outer_specs):
        tiles.append({
            "id": i,
            "zone": "outer",
            "realm": realm,
            "kind": kind,
            "angle": ang,
            "radius": outer_r,
            "x": outer_r * math.cos(ang),
            "y": -outer_r * math.sin(ang),
        })

    spoke_radii = [0.72 * board_radius, 0.60 * board_radius, 0.48 * board_radius]
    for sp in range(SPOKE_COUNT):
        ang = math.radians(-120.0 + sp * 60.0)
        for st in range(SPOKE_STEPS):
            tid = SPOKE_START + sp * SPOKE_STEPS + st
            r = spoke_radii[st]
            tiles.append({
                "id": tid,
                "zone": f"spoke_{sp}",
                "realm": None,
                "kind": "blank",
                "angle": ang,
                "radius": r,
                "x": r * math.cos(ang),
                "y": -r * math.sin(ang),
            })

    inner_r = 0.355 * board_radius
    for i in range(INNER_LEN):
        tid = INNER_START + i
        ang = math.radians(-120.0 + i * (360.0 / INNER_LEN))
        tiles.append({
            "id": tid,
            "zone": "inner",
            "realm": None,
            "kind": "blank",
            "angle": ang,
            "radius": inner_r,
            "x": inner_r * math.cos(ang),
            "y": -inner_r * math.sin(ang),
        })

    gate_r = 0.235 * board_radius
    gate_ang = math.radians(-90.0)
    tiles.append({
        "id": GATE_THRESHOLD_ID,
        "zone": "gate",
        "realm": None,
        "kind": "gate_threshold",
        "angle": gate_ang,
        "radius": gate_r,
        "x": gate_r * math.cos(gate_ang),
        "y": -gate_r * math.sin(gate_ang),
    })

    assert len(tiles) == TOTAL_TILES
    return tiles
