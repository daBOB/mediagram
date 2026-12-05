"""Growing the territories: every pixel goes to the nearest point of a land, measured in a gently warped plane so
borders and coasts are not straight; whatever is out of reach, near the board's edge or in a lake is water."""
import functools

import numpy as np
from PIL import Image

import board


def noise(seed, cells, octaves=3):
    """Smooth value noise in [-1, 1] over the whole board, `cells` coarse cells across at the first octave."""
    return _noise(seed, cells, octaves, board.W, board.H)


@functools.lru_cache(maxsize=32)
def _noise(seed, cells, octaves, w, h):
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w), np.float32)
    amp, total = 1.0, 0.0
    for o in range(octaves):
        n = cells * 2 ** o
        grid = rng.random((max(2, round(n * h / w)) + 1, n + 1)).astype(np.float32)
        out += amp * np.asarray(Image.fromarray(grid, "F").resize((w, h), Image.BICUBIC))
        total += amp
        amp *= 0.5
    return (out / total - 0.5) * 2


def points(src):
    """Per land the points its cell grows from, in mm: its seed and, for a source with "skeleton", points along each
    land link up to its middle, so that two linked lands meet there (sea routes, "sea", excepted)."""
    pts = [[tuple(l["seed"])] for l in src["lands"]]
    if src.get("skeleton"):
        sea = {tuple(sorted(s)) for s in src.get("sea", [])}
        for a, b in src["links"]:
            if tuple(sorted((a, b))) in sea:
                continue
            pa, pb = np.array(src["lands"][a]["seed"], float), np.array(src["lands"][b]["seed"], float)
            n = max(1, int(np.hypot(*(pb - pa)) * 0.45 / 7))
            for k in range(1, n + 1):
                t = 0.45 * k / n
                pts[a].append(tuple(pa + (pb - pa) * t))
                pts[b].append(tuple(pb + (pa - pb) * t))
    return pts


def _shifted(a, dy, dx, fill):
    """`a` moved by (dy, dx) pixels, the uncovered edge filled with `fill`."""
    out = np.full_like(a, fill)
    if abs(dy) >= a.shape[0] or abs(dx) >= a.shape[1]:
        return out
    ys, yd = (slice(0, a.shape[0] - dy), slice(dy, None)) if dy >= 0 else (slice(-dy, None), slice(0, a.shape[0] + dy))
    xs, xd = (slice(0, a.shape[1] - dx), slice(dx, None)) if dx >= 0 else (slice(-dx, None), slice(0, a.shape[1] + dx))
    out[yd, xd] = a[ys, xs]
    return out


def nearest(pts, labels, wx, wy):
    """Per pixel the label of the nearest point and the distance to it, measured from the pixel's warped position
    (jump flooding: about as fast for a thousand points as for one)."""
    h, w = wx.shape
    sx, sy = np.full((h, w), np.nan, np.float32), np.full((h, w), np.nan, np.float32)
    lab = np.full((h, w), -1, np.int32)
    px = np.clip(np.round(pts[:, 0]).astype(int), 0, w - 1)
    py = np.clip(np.round(pts[:, 1]).astype(int), 0, h - 1)
    sx[py, px], sy[py, px], lab[py, px] = pts[:, 0], pts[:, 1], labels
    best = np.where(np.isnan(sx), np.inf, (wx - sx) ** 2 + (wy - sy) ** 2)
    step = 1 << int(np.ceil(np.log2(max(h, w))))
    steps = []
    while step > 1:
        step //= 2
        steps.append(step)
    for step in steps + [2, 1]:
        for dy in (-step, 0, step):
            for dx in (-step, 0, step):
                if dy == dx == 0:
                    continue
                cx, cy = _shifted(sx, dy, dx, np.nan), _shifted(sy, dy, dx, np.nan)
                d = (wx - cx) ** 2 + (wy - cy) ** 2
                better = d < best  # NaN compares False
                best[better], sx[better], sy[better] = d[better], cx[better], cy[better]
                lab[better] = _shifted(lab, dy, dx, -1)[better]
    return lab, np.sqrt(best)


def grow(src):
    """Per pixel, the land it belongs to (-1 = water): nearest of its points in a warped plane, within reach."""
    h, w, px = board.H, board.W, board.PX
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    warp = src.get("warp_mm", 22.0) * px
    wx, wy = xx + warp * noise(11, 6), yy + warp * noise(12, 6)
    pts = np.array([(x * px, y * px, i) for i, ps in enumerate(points(src)) for x, y in ps], np.float32)
    ids, best = nearest(pts[:, :2], pts[:, 2].astype(np.int32), wx, wy)
    water = best > src.get("reach_mm", 150.0) * px * (1 + 0.18 * noise(13, 9))
    margin = src.get("margin_mm", 45.0) * px * (1 + 0.35 * noise(14, 7))
    water |= np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy)) < margin
    for x, y, r in src.get("lakes", []):
        water |= (wx - x * px) ** 2 + (wy - y * px) ** 2 < (r * px) ** 2
    ids[water] = -1
    return ids
