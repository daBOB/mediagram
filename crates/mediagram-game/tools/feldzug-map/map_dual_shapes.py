"""The outlines map_dual.py gives each land, as polygons in mm (no warp), and measures of them: what relax_map.py
evens out. A land's polygon runs round it through the middle of each of its edges and the centroid of each triangle
it is a corner of, and out by the coast width into each water face it borders."""
import numpy as np


def polygon(v, p, nb, kind, coast):
    """The polygon of land `v` for positions `p` (n x 2); `coast` = {"sea": mm, "lake": mm}."""
    out, ring = [], nb[v]
    for i, a in enumerate(ring):
        b = ring[(i + 1) % len(ring)]
        out.append((p[v] + p[a]) / 2)
        if kind[(v, b)] == "tri":
            out.append((p[v] + p[a] + p[b]) / 3)
        else:
            out.extend(_coast(p[v], p[a], p[b], coast[kind[(v, b)]], len(ring) == 1))
    return np.array(out)


def _coast(v, a, b, coast, alone):
    """Coast points from the edge v-a round v to the edge v-b, `coast` mm into the water between them: the offset
    curve of the wedge, a corner where it is narrow and an arc round v where it is wide (always 7 points, so the
    outline changes smoothly as the lands move)."""
    ta, tb = np.arctan2(*(a - v)[::-1]), np.arctan2(*(b - v)[::-1])
    span = 2 * np.pi if alone else (tb - ta) % (2 * np.pi)
    pts = [(v + a) / 2 + coast * np.array([-np.sin(ta), np.cos(ta)])]
    for th in ta + span * np.linspace(0, 1, 7)[1:-1]:
        phi = min(th - ta, ta + span - th)
        pts.append(v + min(coast / np.sin(min(phi, np.pi / 2)), 3 * coast) * np.array([np.cos(th), np.sin(th)]))
    pts.append((v + b) / 2 + coast * np.array([np.sin(tb), -np.cos(tb)]))
    return pts


def measures(poly):
    """Area (mm²), roundness (4π·area / perimeter², 1 = a circle) and elongation (ratio of the principal axes)."""
    q = poly - poly.mean(0)
    x, y = q[:, 0], q[:, 1]
    xs, ys = np.roll(x, -1), np.roll(y, -1)
    c = x * ys - xs * y
    area = 0.5 * c.sum()
    if abs(area) < 1e-6:
        return 0.0, 0.0, 99.0
    cx, cy = ((x + xs) * c).sum() / (6 * area), ((y + ys) * c).sum() / (6 * area)
    sxx = ((x * x + x * xs + xs * xs) * c).sum() / 12 / area - cx * cx
    syy = ((y * y + y * ys + ys * ys) * c).sum() / 12 / area - cy * cy
    sxy = ((x * ys + 2 * x * y + 2 * xs * ys + xs * y) * c).sum() / 24 / area - cx * cy
    ev = np.linalg.eigvalsh(np.array([[sxx, sxy], [sxy, syy]]))
    per = np.hypot(xs - x, ys - y).sum()
    return abs(area), 4 * np.pi * abs(area) / per ** 2, np.sqrt(max(ev[1], 1e-9) / max(ev[0], 1e-9))


def crosses(p, q, r, s):
    """Whether the segments p-q and r-s cross (touching at an end does not count)."""
    def turn(a, b, c):
        return np.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
    return turn(p, q, r) * turn(p, q, s) < 0 and turn(r, s, p) * turn(r, s, q) < 0
