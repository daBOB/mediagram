"""The dual map ("method": "dual" in the source): the network drawn with straight lines between the seeds is shared
out among its lands. A pixel inside a triangle of the drawing goes to the corner with the largest barycentric weight,
so each land gets the part of every triangle round it nearest its corner; a pixel in a water face (a lake or the sea)
is land within the coast width of the face's edges, going to the nearer end of the nearest edge. Linked lands meet
along their edge by construction and lands that are not linked never touch, so the map's links are the drawing's.
Every lookup happens at a gently warped position, so borders and coasts wind like real ones.

The seeds must give a drawing without crossing links (relax_map.py keeps it so); sea routes are left out of it.
"""
import numpy as np
from PIL import Image, ImageDraw

import board
from map_grow import noise


def signed_area(pts):
    x, y = np.asarray(pts, float).T
    return 0.5 * (x * np.roll(y, -1) - np.roll(x, -1) * y).sum()


def faces(pos, links, owner=None):
    """The faces of the straight-line drawing as rings of lands (the outer face included). `owner`, if given, gets
    the face of every directed edge (x, y) walked: the wedge at y from the neighbour before x up to x."""
    nb = neighbours(pos, links)
    seen, out = set(), []
    for a, b in links:
        for u, v in ((a, b), (b, a)):
            if (u, v) in seen:
                continue
            face, (x, y) = [], (u, v)
            while (x, y) not in seen:
                seen.add((x, y))
                if owner is not None:
                    owner[(x, y)] = len(out)
                face.append(x)
                ring = nb[y]
                x, y = y, ring[(ring.index(x) - 1) % len(ring)]
            out.append(face)
    return out


def neighbours(pos, links):
    """Per land its neighbours in increasing angle round it."""
    nb = {i: [] for i in range(len(pos))}
    for a, b in links:
        nb[a].append(b)
        nb[b].append(a)
    for v in nb:
        nb[v].sort(key=lambda u: np.arctan2(pos[u][1] - pos[v][1], pos[u][0] - pos[v][0]))
    return nb


def structure(pos, links, sea):
    """The land links (sea routes left out), their faces, per wedge (v, b) whether it is a "tri", a "lake" or the
    "sea" (the wedge at v from the neighbour before b up to b), and the neighbours round every land."""
    land = [tuple(l) for l in links if tuple(sorted(l)) not in sea]
    owner = {}
    fs = faces(pos, land, owner)
    turn = np.sign(signed_area([pos[v] for v in next(f for f in fs if len(f) == 3)]))
    kind = ["tri" if len(f) == 3 else "lake" if np.sign(signed_area([pos[v] for v in f])) == turn else "sea"
            for f in fs]
    return land, fs, {(y, x): kind[f] for (x, y), f in owner.items()}, neighbours(pos, land)


def grow(src):
    """Per pixel, the land it belongs to (-1 = water)."""
    h, w, px = board.H, board.W, board.PX
    pos = np.array([l["seed"] for l in src["lands"]], float)
    sea = {tuple(sorted(s)) for s in src.get("sea", [])}
    _, fs, _, _ = structure(pos, src["links"], sea)
    p = pos * px
    tris = [f for f in fs if len(f) == 3]
    turn = np.sign(signed_area(p[tris[0]]))
    lakes = [f for f in fs if len(f) > 3 and np.sign(signed_area(p[f])) == turn]
    outer = [f for f in fs if len(f) > 3 and np.sign(signed_area(p[f])) != turn]
    canvas = Image.new("I", (w, h), 0)
    draw = ImageDraw.Draw(canvas)
    for i, f in enumerate(tris + lakes):
        draw.polygon([tuple(p[v]) for v in f], fill=i + 1)
    face = np.asarray(canvas, np.int32) - 1
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    big, fine = src.get("warp_mm", 10.0) * px, src.get("wiggle_mm", 6.0) * px  # the fine warp makes borders wind
    cells = src.get("warp_cells", 9)
    wx = xx + big * noise(21, cells) + fine * noise(25, 40, 2)
    wy = yy + big * noise(22, cells) + fine * noise(26, 40, 2)
    f = face[np.clip(np.round(wy).astype(int), 0, h - 1), np.clip(np.round(wx).astype(int), 0, w - 1)]
    ids = np.full((h, w), -1, np.int32)
    in_tri = (f >= 0) & (f < len(tris))
    t = np.array(tris)[f[in_tri]]
    a, b, c = p[t[:, 0]], p[t[:, 1]], p[t[:, 2]]
    qx, qy = wx[in_tri], wy[in_tri]
    den = (b[:, 1] - c[:, 1]) * (a[:, 0] - c[:, 0]) + (c[:, 0] - b[:, 0]) * (a[:, 1] - c[:, 1])
    la = ((b[:, 1] - c[:, 1]) * (qx - c[:, 0]) + (c[:, 0] - b[:, 0]) * (qy - c[:, 1])) / den
    lb = ((c[:, 1] - a[:, 1]) * (qx - c[:, 0]) + (a[:, 0] - c[:, 0]) * (qy - c[:, 1])) / den
    ids[in_tri] = t[np.arange(len(t)), np.stack([la, lb, 1 - la - lb], 1).argmax(1)]
    coast_sea = src.get("coast_mm", 50.0) * px * (1 + 0.5 * noise(23, 10, 4))
    coast_lake = src.get("lake_coast_mm", 25.0) * px * (1 + 0.4 * noise(24, 10, 4))
    for i, ring in enumerate(lakes):
        _shore(ids, f == len(tris) + i, wx, wy, p, [ring], coast_lake)
    _shore(ids, f < 0, wx, wy, p, outer, coast_sea)
    return ids


def _shore(ids, mask, wx, wy, p, rings, width):
    """Land along the edges of `rings` within `width` px into the water `mask`, to the nearer end of the nearest edge."""
    edges = {tuple(sorted((r[i], r[(i + 1) % len(r)]))) for r in rings for i in range(len(r))}
    ys, xs = np.nonzero(mask)
    qx, qy = wx[ys, xs], wy[ys, xs]
    best = np.full(len(ys), np.inf, np.float32)
    lab = np.full(len(ys), -1, np.int32)
    for a, b in edges:
        (ax, ay), (bx, by) = p[a], p[b]
        dx, dy = bx - ax, by - ay
        t = np.clip(((qx - ax) * dx + (qy - ay) * dy) / (dx * dx + dy * dy), 0, 1)
        d = np.hypot(qx - ax - t * dx, qy - ay - t * dy)
        better = d < best
        best[better] = d[better]
        lab[better] = np.where(t[better] < 0.5, a, b)
    keep = best < width[ys, xs]
    ids[ys[keep], xs[keep]] = lab[keep]
