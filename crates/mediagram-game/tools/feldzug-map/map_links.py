"""The links a grown map has: land borders, sea routes across open water, and the water cut along every border
that is no link; and the structure those links give, against the original's."""
from collections import Counter

import numpy as np

import board

MIN_BORDER_MM = 14.0  # a land border shorter than this is no link: too short to read on the board
CUT_MM = 5.0  # half the width of the water cut along a border that is no link
SEA_MAX_MM = 170.0  # a sea route crosses at most this much open water, shore to shore
# The original's structure, per region in the order the source lists them: lands, bonus, links inside, gates, out.
TARGET = [(12, 7, 22, 5, 8), (9, 5, 16, 3, 3), (7, 5, 12, 4, 8), (6, 3, 9, 3, 6), (4, 2, 5, 2, 2), (4, 2, 5, 1, 1)]
TARGET_LINKS = {(0, 1): 1, (0, 2): 4, (0, 3): 2, (0, 5): 1, (1, 2): 1, (1, 4): 1, (2, 3): 3, (3, 4): 1}


def borders(ids):
    """{(a, b): border length in mm} for every pair of lands that touch, a < b."""
    count = Counter()
    for a, b in ((ids[:, :-1], ids[:, 1:]), (ids[:-1, :], ids[1:, :])):
        touch = (a != b) & (a >= 0) & (b >= 0)
        for p, q in zip(a[touch].tolist(), b[touch].tolist()):
            count[(min(p, q), max(p, q))] += 1
    return {k: v / board.PX for k, v in count.items()}


def cut(ids, keep):
    """Water along every border between two lands that is not in `keep`."""
    keys = [x * 1000 + y for x, y in keep]

    def bad(a, b):
        lo, hi = np.minimum(a, b), np.maximum(a, b)
        return (a != b) & (lo >= 0) & ~np.isin(lo * 1000 + hi, keys)

    mark = np.zeros(ids.shape, bool)
    across = bad(ids[:, :-1], ids[:, 1:])
    mark[:, :-1] |= across
    mark[:, 1:] |= across
    down = bad(ids[:-1, :], ids[1:, :])
    mark[:-1, :] |= down
    mark[1:, :] |= down
    r = max(1, round(CUT_MM * board.PX))
    k = 2 * r + 1
    c = np.pad(mark.astype(np.int32), ((r + 1, r), (r + 1, r))).cumsum(0).cumsum(1)
    near = (c[k:, k:] - c[:-k, k:] - c[k:, :-k] + c[:-k, :-k]) > 0
    out = ids.copy()
    out[near] = -1
    return out


def coast(ids):
    """Land pixels next to water."""
    water = ids < 0
    near = np.zeros_like(water)
    near[:, 1:] |= water[:, :-1]
    near[:, :-1] |= water[:, 1:]
    near[1:, :] |= water[:-1, :]
    near[:-1, :] |= water[1:, :]
    return (ids >= 0) & near


def sea_route(ids, a, b, shore=None):
    """The shortest crossing from a's coast to b's over open water only, if it is at most SEA_MAX_MM:
    ((x, y), (x, y)) in mm, or None. A link without a land border is drawn as such a route."""
    shore = coast(ids) if shore is None else shore
    pa, pb = np.argwhere(shore & (ids == a)), np.argwhere(shore & (ids == b))
    if not len(pa) or not len(pb):
        return None
    pa, pb = pa[:: max(1, len(pa) // 250)], pb[:: max(1, len(pb) // 250)]
    d = ((pa[:, None, :] - pb[None, :, :]) ** 2).sum(-1)
    for k in np.argsort(d, axis=None)[:25]:
        i, j = np.unravel_index(k, d.shape)
        if np.sqrt(d[i, j]) / board.PX > SEA_MAX_MM:
            break
        (y0, x0), (y1, x1) = pa[i], pb[j]
        n = int(max(abs(y1 - y0), abs(x1 - x0))) + 1
        ys, xs = (np.linspace(u, v, n).round().astype(int) for u, v in ((y0, y1), (x0, x1)))
        crossed = ids[ys, xs]
        if np.all((crossed == -1) | (crossed == a) | (crossed == b)):
            return ((x0 / board.PX, y0 / board.PX), (x1 / board.PX, y1 / board.PX))
    return None


def realise(ids, links):
    """The map once every border that is no link is cut: (ids, borders, sea routes {link: route}, missing links).
    A link is a land border of MIN_BORDER_MM or more, else a sea route if the two lands do not touch."""
    touching = borders(ids)
    ids = cut(ids, [l for l in links if touching.get(l, 0) > 0])
    found = borders(ids)
    shore = coast(ids)
    sea, missing = {}, []
    for l in links:
        if found.get(l, 0) >= MIN_BORDER_MM:
            continue
        route = None if found.get(l, 0) > 0 else sea_route(ids, *l, shore)
        if route:
            sea[l] = route
        else:
            missing.append(l)
    return ids, found, sea, missing


def shape(regions, land_region, links):
    """Per region (lands, bonus, inside, gates, out) and the links between each pair of regions."""
    rows, pairs = [], Counter()
    for r, reg in enumerate(regions):
        mine = {i for i, g in enumerate(land_region) if g == r}
        inside = sum(1 for a, b in links if a in mine and b in mine)
        out = [(a, b) for a, b in links if (a in mine) != (b in mine)]
        gates = {x for link in out for x in link if x in mine}
        rows.append((len(mine), reg["bonus"], inside, len(gates), len(out)))
    for a, b in links:
        ra, rb = sorted((land_region[a], land_region[b]))
        if ra != rb:
            pairs[(ra, rb)] += 1
    return rows, dict(pairs)
