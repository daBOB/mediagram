"""Join the photo-passed tiles of the Grundstück board into one board picture without visible joins.

usage: python3 -I photo_mosaic.py <photos dir> <tiles.json> <stem> <out.png> [<board render>]
       (the render defaults to <photos dir>/../renders/0-board.png; its street mask 0-board-streets.png sits beside it)
       python3 -I photo_mosaic.py --self-check
Tiles are <photos dir>/<stem>-<x>-<y>.png at the [x, y, w, h] of tiles.json, in a grid that overlaps. Each tile's
colours are first scaled so overlapping tiles agree; then every overlap is cut along the path where the two tiles
differ least, and the two are blended there in two bands: the broad colours across the whole overlap, the fine
detail within a few pixels of the cut, so a tree or a roof is never shown twice.
"""
import json
import sys

import numpy as np
from PIL import Image


def blur(a, r):
    """Three box blurs of radius r along both axes, about a Gaussian of sigma r: cumulative sums, any size."""
    a = a.astype(np.float32)
    for axis in (0, 1):
        for _ in range(3):
            pad = [(0, 0)] * a.ndim
            pad[axis] = (r + 1, r)
            c = np.cumsum(np.pad(a, pad, mode="edge"), axis=axis)
            n = a.shape[axis]
            a = (np.take(c, range(2 * r + 1, 2 * r + 1 + n), axis=axis) - np.take(c, range(n), axis=axis)) / (2 * r + 1)
    return a


def seam(cost, reach=6, step=3.0):
    """The top-to-bottom path through `cost` (rows x columns) of least total cost, one column per row, moving at
    most `reach` columns from one row to the next at `step` per column moved."""
    h, w = cost.shape
    acc, back = cost[0].astype(np.float64), np.zeros((h, w), np.int16)
    for r in range(1, h):
        best, arg = np.full(w, np.inf), np.zeros(w, np.int16)
        for d in range(-reach, reach + 1):
            moved = np.full(w, np.inf)
            if d >= 0:
                moved[:w - d] = acc[d:]
            else:
                moved[-d:] = acc[:w + d]
            moved += step * abs(d)
            better = moved < best
            best[better], arg[better] = moved[better], d
        back[r], acc = arg, best + cost[r]
    path = np.empty(h, int)
    path[-1] = int(acc.argmin())
    for r in range(h - 1, 0, -1):
        path[r - 1] = path[r] + back[r, path[r]]
    return path


def errors(photo, render, margin=400, edge=.25):
    """How little to trust each pixel of a photo: how far it strays from the render it was made from (each
    channel after a straight-line fit to the render's, so a changed colour grade costs nothing and an invented,
    lost or tinted thing costs much), plus a charge near the photo's edges, where the model invents most."""
    err = np.zeros(photo.shape[:2], np.float32)
    for c in range(3):
        a, b = np.polyfit(photo[::9, ::9, c].ravel(), render[::9, ::9, c].ravel(), 1)
        err += np.abs(photo[..., c] * a + b - render[..., c]) / 3
    h, w = err.shape
    ys, xs = np.arange(h)[:, None], np.arange(w)[None, :]
    near = np.minimum(np.minimum(ys, h - 1 - ys), np.minimum(xs, w - 1 - xs))
    return blur(err, 4) + np.maximum(0, margin - near) * edge


def join(a, b, bad_a, bad_b, keep=None, feather=3, band=24):
    """Two same-sized images of one overlap, `a` to the left of `b`, and how far each strays from the render:
    their blend, cut top to bottom so each pixel comes from the truer side, where the two agree, and not through
    the pixels `keep` marks unless it must. Returns the blend and how much of each pixel is `b`'s."""
    h, w, _ = a.shape
    cost = blur(np.abs(a - b).sum(axis=2), 2)
    if keep is not None:
        cost += keep * 300.0
    ramp = np.minimum(np.arange(w), np.arange(w)[::-1]).astype(np.float32)
    cost += np.maximum(0, 40 - ramp)[None, :] * 4.0                  # keep the cut off the overlap's edges
    zero = np.zeros((h, 1), np.float32)
    left = np.concatenate([zero, np.cumsum(bad_a, axis=1)[:, :-1]], axis=1)          # a's error left of a cut
    right = bad_b.sum(axis=1, keepdims=True) - np.concatenate([zero, np.cumsum(bad_b, axis=1)[:, :-1]], axis=1)
    path = seam(cost + .5 * (left + right))
    cols = np.arange(w)[None, :]
    fine = np.clip((cols - path[:, None] + feather) / (2 * feather), 0, 1)
    broad = np.clip(blur(fine, 40), 0, 1)
    worse_a = np.clip((blur(bad_a - bad_b, 6) - 10) / 20, 0, 1)        # no colour from a wrong side, eased in
    worse_b = np.clip((blur(bad_b - bad_a, 6) - 10) / 20, 0, 1)
    broad = broad + worse_b * (np.minimum(broad, fine) - broad) + worse_a * (np.maximum(broad, fine) - broad)
    broad = broad[..., None]
    low_a, low_b = blur(a, band), blur(b, band)
    out = low_a * (1 - broad) + low_b * broad + (a - low_a) * (1 - fine[..., None]) + (b - low_b) * fine[..., None]
    return out, fine


def gains(tiles, images):
    """Per tile and channel, the factor that makes overlapping tiles agree, their average left at 1."""
    n, rows = len(tiles), []
    for i in range(n):
        for j in range(i + 1, n):
            (xi, yi, wi, hi), (xj, yj, wj, hj) = tiles[i], tiles[j]
            x0, y0, x1, y1 = max(xi, xj), max(yi, yj), min(xi + wi, xj + wj), min(yi + hi, yj + hj)
            if x1 - x0 > 16 and y1 - y0 > 16:
                mi = np.median(images[i][y0 - yi:y1 - yi:3, x0 - xi:x1 - xi:3].reshape(-1, 3), axis=0)
                mj = np.median(images[j][y0 - yj:y1 - yj:3, x0 - xj:x1 - xj:3].reshape(-1, 3), axis=0)
                rows.append((i, j, mi, mj))
    out = np.ones((n, 3))
    for c in range(3):
        m = np.zeros((len(rows) + 1, n))
        for k, (i, j, mi, mj) in enumerate(rows):
            m[k, i], m[k, j] = mi[c], -mj[c]
        m[-1, :] = 1000.0 / n                                    # anchor: on average the colours stay
        rhs = np.zeros(len(rows) + 1)
        rhs[-1] = 1000.0
        out[:, c] = np.linalg.lstsq(m, rhs, rcond=None)[0]
    return out


def mosaic(tiles, images, renders, keep=None):
    """The board from a grid of overlapping tiles and the render of each: rows joined left to right, then the
    rows top to bottom. `keep` (board-sized, optional) marks pixels no cut should run through."""
    size = (max(t[1] + t[3] for t in tiles), max(t[0] + t[2] for t in tiles))
    keep = np.zeros(size, bool) if keep is None else keep
    g = gains(tiles, images)
    images = [im * g[k].astype(np.float32) for k, im in enumerate(images)]
    bads = [errors(im, r) for im, r in zip(images, renders)]
    xs, ys = sorted({t[0] for t in tiles}), sorted({t[1] for t in tiles})
    h = tiles[0][3]
    at = {(t[0], t[1]): (im, bad) for t, im, bad in zip(tiles, images, bads)}
    strips = []
    for y in ys:
        strip, bad = at[(xs[0], y)]
        for x in xs[1:]:
            im, im_bad = at[(x, y)]
            over = xs[0] + strip.shape[1] - x
            mixed, side = join(strip[:, -over:], im[:, :over], bad[:, -over:], im_bad[:, :over], keep[y:y + h, x:x + over])
            strip = np.concatenate([strip[:, :-over], mixed, im[:, over:]], axis=1)
            bad = np.concatenate([bad[:, :-over], bad[:, -over:] * (1 - side) + im_bad[:, :over] * side, im_bad[:, over:]], axis=1)
        strips.append((strip, bad))
    board, bad = strips[0]
    for y, (strip, s_bad) in zip(ys[1:], strips[1:]):
        over = ys[0] + board.shape[0] - y
        t = lambda m: m.swapaxes(0, 1)
        mixed, side = join(t(board[-over:]), t(strip[:over]), t(bad[-over:]), t(s_bad[:over]), t(keep[y:y + over, :board.shape[1]]))
        board = np.concatenate([board[:-over], t(mixed), strip[over:]], axis=0)
        bad = np.concatenate([bad[:-over], t(t(bad[-over:]) * (1 - side) + t(s_bad[:over]) * side), s_bad[over:]], axis=0)
    return np.clip(board, 0, 255).round().astype(np.uint8), bad


def self_check():
    rng = np.random.default_rng(0)
    full = (blur(rng.uniform(0, 255, (300, 500, 3)), 3) - 127.5) * 6 + 110
    tiles = [[0, 0, 300, 180], [200, 0, 300, 180], [0, 120, 300, 180], [200, 120, 300, 180]]
    images = [full[y:y + h, x:x + w] * (1.1 if k == 3 else 1.0) for k, (x, y, w, h) in enumerate(tiles)]
    images[1][40:100, 30:90] = 255.0                      # an invented thing in tile 1, inside its overlap with tile 0
    renders = [np.clip(full[y:y + h, x:x + w], 0, 255) for x, y, w, h in tiles]
    out, _ = mosaic(tiles, images, renders)
    out = out.astype(float)
    assert out.shape == (300, 500, 3)
    want = np.clip(full, 0, 255)
    err = np.abs(out - want * (out.mean() / want.mean())).mean()        # the gains keep the average, not one tile
    assert err < 2.0, err
    assert np.allclose(seam(np.array([[5, 0, 5], [5, 0, 5], [0, 5, 5]], float), reach=1, step=0), [1, 1, 0])
    assert out[40:100, 230:290].mean() < want[40:100, 230:290].mean() * 1.1 + 5, "the invented thing came through"
    print("self-check ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-check"]:
        self_check()
    else:
        folder, tiles_file, stem, out = sys.argv[1:5]
        tiles = json.load(open(tiles_file))
        images = [np.asarray(Image.open(f"{folder}/{stem}-{x}-{y}.png").convert("RGB"), np.float32) for x, y, _, _ in tiles]
        import gs_layout as L
        from PIL import ImageDraw, ImageFilter

        from photo_finish import streets, unpurple
        grounds = Image.new("L", L.BOARD, 0)
        for f in L.PLOT_FIELDS:
            ImageDraw.Draw(grounds).polygon([tuple(p) for p in L.project(L.plot_ground(f))], fill=255)
        keep = np.asarray(grounds.filter(ImageFilter.MaxFilter(9))) > 127
        render = np.asarray(Image.open(sys.argv[5] if len(sys.argv) > 5 else f"{folder}/../renders/0-board.png").convert("RGB"), np.float32)
        renders = [render[y:y + h, x:x + w] for x, y, w, h in tiles]
        board, bad = mosaic(tiles, images, renders, keep)
        board = board.astype(np.float32)
        Image.fromarray(np.clip(bad * 2, 0, 255).astype(np.uint8)).save(out.rsplit(".", 1)[0] + "-errors.png")
        street = np.asarray(Image.open(f"{folder}/../renders/0-board-streets.png").convert("RGB"))[..., 0]
        board = streets(unpurple(board), render, street)
        Image.fromarray(np.clip(board, 0, 255).round().astype(np.uint8)).save(out)
        print("wrote", out)
