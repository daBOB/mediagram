"""Cut the Grundstück board's plot photos out of the photo-passed crops, and put boards together from them.

usage: python3 -I photo_cells.py cells <work dir> [levels]        every plot at levels 1-5 (or e.g. 1,5) into <work>/cells
       python3 -I photo_cells.py compose <work dir> <levels> <out.jpg>   a board, levels as field=level pairs
<work dir> holds base-board.png (the joined base photo), renders/ (0-board.png, <L>p<P>-<x>-<y>.png and their
-ids.png), photos/ (the crops' photos) and crops-<L>p<P>.json.

A plot's cell is its ground (fence to back hedge) and its buildings' exact outline, taken from a photo in which
its neighbours are unbuilt, its colours matched to the base photo round it. Its shadow outside the cell is a
multiplier, Blender's render of the level over its render of the empty town. A board is the base photo, the cells
pasted far to near, then every shadow multiplied in, except on buildings, which stand above a neighbour's shadow.
"""
import json
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import gs_layout as L
from photo_jobs import built, reach, shadow_run
from photo_finish import unpurple
from photo_mosaic import blur, errors


def _grow(mask, px):
    """A mask grown by `px` pixels in a square: a box sum by cumulative sums, fast at any size."""
    m = mask.astype(np.int32)
    for axis in (0, 1):
        pad = [(0, 0), (0, 0)]
        pad[axis] = (px + 1, px)
        c = np.cumsum(np.pad(m, pad), axis=axis)
        n = m.shape[axis]
        m = np.take(c, range(2 * px + 1, 2 * px + 1 + n), axis=axis) - np.take(c, range(n), axis=axis)
    return m > 0


def _rows(render, empty, *more):
    """Crops rendered a row short (an old rounding fault) put back in line with the empty town's render: the
    missing row, top or bottom, is the one whose absence fits better, and it is filled by repeating its neighbour."""
    if render.shape[0] == empty.shape[0]:
        return (render, *more)
    top = np.abs(render - empty[1:]).mean() < np.abs(render - empty[:-1]).mean()
    fix = (lambda a: np.concatenate([a[:1], a])) if top else (lambda a: np.concatenate([a, a[-1:]]))
    return tuple(fix(a) for a in (render, *more))


def _soft(mask, r=1.5):
    return np.asarray(Image.fromarray(mask.astype(np.uint8) * 255).filter(ImageFilter.GaussianBlur(r)), np.float32) / 255


_kept = {}


def _load(path, keep=False):
    """An RGB picture as floats; the two whole-board pictures are read once."""
    if path not in _kept:
        im = np.asarray(Image.open(path).convert("RGB"), np.float32)
        if not keep:
            return im
        _kept[path] = im
    return _kept[path]


def ground(field, origin, shape):
    """A plot's ground as a mask in a crop whose top-left corner is `origin` on the board."""
    pts = L.project(L.plot_ground(field)) - np.asarray(origin)
    im = Image.new("L", (shape[1], shape[0]), 0)
    ImageDraw.Draw(im).polygon([tuple(p) for p in pts], fill=255)
    return np.asarray(im) > 127


def _swept(field, level, origin, shape):
    """Where a plot's shadow can fall: its ground swept along the sunlight as far as its highest point's shadow,
    on the ground, as a mask in a crop at `origin`. Nothing far off can pass for its shadow."""
    dx, dy = shadow_run(level)
    rect = np.array(L.plot_ground(field))
    moved = rect + (dx, dy)
    im = Image.new("L", (shape[1], shape[0]), 0)
    d = ImageDraw.Draw(im)
    for poly in [rect, moved] + [np.array([rect[i], rect[(i + 1) % 4], moved[(i + 1) % 4], moved[i]]) for i in range(4)]:
        d.polygon([tuple(p) for p in L.project(poly) - np.asarray(origin)], fill=255)
    return np.asarray(im) > 127


def depth(field):
    """How far a plot lies from the board camera: cells are pasted from the largest depth down."""
    x, y = np.mean(L.plot_ground(field), axis=0)
    return float(np.linalg.norm(L.eye() - np.array((x, y, 0.0))))


def cut(work, field, level):
    """One plot at one level: (cell RGBA, silhouette, shadow RGB, top-left on the board, how far the cell
    strays from its render on average)."""
    spec = f"{level}p{field % 2}"
    box = reach(field, level)
    x, y, w, h = next(c for c in json.load(open(f"{work}/crops-{spec}.json"))
                      if c[0] <= box[0] and box[2] <= c[0] + c[2] and c[1] <= box[1] and box[3] <= c[1] + c[3])
    photo, render = _load(f"{work}/photos/{spec}-{x}-{y}.png"), _load(f"{work}/renders/{spec}-{x}-{y}.png")
    ids = np.asarray(Image.open(f"{work}/renders/{spec}-{x}-{y}-ids.png").convert("RGB"))[..., 0]
    empty = _load(f"{work}/renders/0-board.png", keep=True)[y:y + h, x:x + w]
    board = _load(f"{work}/base-board.png", keep=True)[y:y + h, x:x + w]
    street = _load(f"{work}/renders/0-board-streets.png", keep=True)[y:y + h, x:x + w, 0] > 0
    render, ids = _rows(render, empty, ids)
    sil = _grow(ids == 40 + 6 * field, 3)
    cell = ground(field, (x, y), ids.shape) | sil
    others = np.zeros_like(cell)
    for f in built(f"{level}:{field % 2}"):
        if f != field:
            others |= ground(f, (x, y), ids.shape) | (ids == 40 + 6 * f)
    same = np.abs(render - empty).sum(axis=2) < 12
    ring = _grow(cell, 30) & ~_grow(cell, 6) & ~_grow(others, 6) & same & ~street    # the base's streets are rendered
    fit, soft_photo, soft_board = photo.copy(), blur(photo, 8), blur(board, 8)   # smoothed: texture is not colour
    for c in range(3):                                                   # board ~ a * photo + b round the cell
        a, _ = np.polyfit(soft_photo[..., c][ring], soft_board[..., c][ring], 1)
        a = float(np.clip(a, .7, 1.4))
        b = soft_board[..., c][ring].mean() - a * soft_photo[..., c][ring].mean()   # the line through the means
        fit[..., c] = np.clip(photo[..., c] * a + b, 0, 255)
    ratio = (blur(render, 1) + 2) / (blur(empty, 1) + 2)              # smoothed: the render's noise is no shadow
    lum = ratio.mean(axis=2)
    weight = np.clip((.975 - lum) / .03, 0, 1)[..., None]
    zone = _swept(field, level, (x, y), ids.shape) & ~_grow(cell, 2) & ~_grow(others, 4)
    shade = np.where(zone[..., None], 1 - weight * (1 - np.clip(ratio, .1, 1)), 1.0)
    alpha = _soft(cell)
    fit = unpurple(fit)
    stray = float(errors(fit, render, margin=0)[cell].mean())
    return np.dstack([fit, alpha * 255]), sil, shade, (x, y), stray


def _bounds(mask):
    ys, xs = np.nonzero(mask)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def cells(work, levels=range(1, 6)):
    out, index = os.path.join(work, "cells"), []
    os.makedirs(out, exist_ok=True)
    old = os.path.join(out, "cells.json")
    index = [c for c in json.load(open(old))["cells"] if c["level"] not in levels] if os.path.exists(old) else []
    for field in L.PLOT_FIELDS:
        for level in levels:
            try:
                rgba, sil, shade, (x, y), stray = cut(work, field, level)
            except FileNotFoundError as gone:                  # its crop has no photo yet
                print(f"f{field:02d}-l{level} skipped: {os.path.basename(gone.filename)} missing", flush=True)
                continue
            except Exception as fault:                         # report it, keep the others and the index
                print(f"f{field:02d}-l{level} FAILED: {fault!r}", flush=True)
                continue
            x0, y0, x1, y1 = _bounds(rgba[..., 3] > 0)
            s0, t0, s1, t1 = _bounds(shade.min(axis=2) < .995) if (shade < .995).any() else (x0, y0, x0 + 1, y0 + 1)
            name = f"f{field:02d}-l{level}"
            Image.fromarray(rgba[y0:y1, x0:x1].round().astype(np.uint8), "RGBA").save(f"{out}/{name}.png")
            Image.fromarray(sil[y0:y1, x0:x1].astype(np.uint8) * 255).save(f"{out}/{name}-sil.png")
            Image.fromarray((shade[t0:t1, s0:s1] * 255).round().astype(np.uint8)).save(f"{out}/{name}-shadow.png")
            index.append({"field": field, "level": level, "cell": [int(x + x0), int(y + y0), int(x1 - x0), int(y1 - y0)],
                          "shadow": [int(x + s0), int(y + t0), int(s1 - s0), int(t1 - t0)], "stray": round(stray, 1)})
            print(name, index[-1]["cell"], "stray", round(stray, 1), flush=True)
            index = [c for c in index[:-1] if (c["field"], c["level"]) != (field, level)] + index[-1:]
            json.dump({"board": list(L.BOARD), "cells": index}, open(old + ".tmp", "w"), indent=1)
            os.replace(old + ".tmp", old)                       # saved after every cell: pictures and index agree


def compose(work, levels):
    """The board picture with each plot at its level (missing plots unbuilt)."""
    out = np.asarray(Image.open(f"{work}/base-board.png").convert("RGB"), np.float32).copy()
    index = {(c["field"], c["level"]): c for c in json.load(open(f"{work}/cells/cells.json"))["cells"]}
    shade = np.ones_like(out)
    standing = np.zeros(out.shape[:2], bool)
    for field in sorted((f for f, v in levels.items() if v), key=depth, reverse=True):
        c, name = index[(field, levels[field])], f"{work}/cells/f{field:02d}-l{levels[field]}"
        x, y, w, h = c["cell"]
        rgba = np.asarray(Image.open(name + ".png"), np.float32)
        a = rgba[..., 3:] / 255
        out[y:y + h, x:x + w] = out[y:y + h, x:x + w] * (1 - a) + rgba[..., :3] * a
        standing[y:y + h, x:x + w] |= np.asarray(Image.open(name + "-sil.png")) > 127
        x, y, w, h = c["shadow"]
        shade[y:y + h, x:x + w] = np.minimum(shade[y:y + h, x:x + w],          # shadow on shadow is no darker
                                             np.asarray(Image.open(name + "-shadow.png"), np.float32) / 255)
    shade[standing] = 1.0
    return np.clip(out * shade, 0, 255).round().astype(np.uint8)


if __name__ == "__main__":
    cmd, work, *rest = sys.argv[1:]
    if cmd == "cells":
        cells(work, [int(v) for v in rest[0].split(",")] if rest else range(1, 6))
    else:
        levels = {int(f): int(v) for f, v in (p.split("=") for p in rest[0].split(","))} if rest[0] != "0" else {}
        Image.fromarray(compose(work, levels)).save(rest[1], quality=92)
        print("wrote", rest[1])
