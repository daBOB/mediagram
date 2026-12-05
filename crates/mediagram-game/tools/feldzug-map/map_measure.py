"""Measures of a grown map: how deep a point lies inside its land (the widest circle that fits), where each land's
deepest point is, and whether a land is in one piece."""
import numpy as np

import board


def _depth(ids):
    """Per pixel, how many erosion steps it survives inside its own land (the distance to the land's edge)."""
    depth = np.zeros(ids.shape, np.int32)
    alive = ids >= 0
    layer = 0
    while alive.any():
        layer += 1
        depth[alive] = layer
        kept = alive.copy()
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            kept &= np.roll(alive, (dy, dx), (0, 1)) & (np.roll(ids, (dy, dx), (0, 1)) == ids)
        alive = kept
    return depth


def radii(ids, n):
    """Per land, the radius in mm of the widest circle inside it."""
    depth = _depth(ids)
    most = np.zeros(n, np.int32)
    land = ids >= 0
    np.maximum.at(most, ids[land], depth[land])
    return most / board.PX


def centres(ids, n, step=4):
    """Per land the point deepest inside it in mm, or None for a land that is not on the map."""
    small = ids[::step, ::step]
    depth = _depth(small)
    out = []
    for i in range(n):
        ys, xs = np.nonzero(small == i)
        if len(ys) == 0:
            out.append(None)
            continue
        j = np.argmax(depth[ys, xs])
        out.append((xs[j] * step / board.PX, ys[j] * step / board.PX))
    return out


def pieces(ids, n):
    """Per land, how many separate pieces it has (on a quarter-size grid)."""
    small = ids[::4, ::4]
    label = np.where(small >= 0, np.arange(small.size).reshape(small.shape), -1)
    while True:
        grown = label.copy()
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            other = np.roll(label, (dy, dx), (0, 1))
            same = (np.roll(small, (dy, dx), (0, 1)) == small) & (small >= 0)
            grown = np.where(same, np.maximum(grown, other), grown)
        if (grown == label).all():
            break
        label = grown
    return [len(np.unique(label[small == i])) for i in range(n)]
