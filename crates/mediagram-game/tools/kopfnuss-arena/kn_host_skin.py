"""The walnut host's skin: one height field on the sphere, the lumps and creases the walnut has always had.

It is the same hard turbulence as before, but read per texel instead of per vertex: the mesh is pushed out by a
soft copy of it and the textures (colour, roughness, fine normal) are painted from the sharp one, so the creases
come out crisp where vertex colours left them blurred. Texels run round the nut by azimuth (the seam is at the
back) and from the south pole up.
"""
import hashlib
import math
import os

import bpy
import numpy as np
from mathutils import noise

W, H = 2048, 1024
SOFT = 8  # the mesh follows the height averaged over this many texels: about half a mesh quad
GROOVE, BODY, CREST = (np.array(c, np.float32) for c in ((.23, .115, .045), (.62, .39, .19), (.80, .57, .31)))
FILES = {"colour": "host-colour.png", "rough": "host-rough.png", "normal": "host-normal.png"}


def directions(w, h):
    a = (np.arange(w, dtype=np.float32) + .5) / w * math.tau - math.pi  # 0 looks forward (-Y)
    theta = math.pi - (np.arange(h, dtype=np.float32) + .5) / h * math.pi
    st, ct = np.sin(theta)[:, None], np.cos(theta)[:, None]
    return np.stack((st * np.sin(a)[None, :], -st * np.cos(a)[None, :], np.broadcast_to(ct, (h, w))), -1).astype(np.float32)


def smooth(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def waves(dirs, rng, count, low, high):
    """Smooth noise without a seam: a sum of plane waves through the sphere."""
    out = np.zeros(dirs.shape[:2], np.float32)
    for _ in range(count):
        k = rng.normal(size=3)
        k = (k / np.linalg.norm(k) * rng.uniform(low, high)).astype(np.float32)
        out += np.sin(dirs @ k + rng.uniform(0, math.tau))
    return out / count


def height(dirs):
    """Hard turbulence folds at its zero crossings: sharp creases between rounded lobes, like a walnut. Five
    octaves, where the mesh alone could only show three."""
    points = (dirs.reshape(-1, 3) * 2.3 + np.array((3.1, 0, 7.7), np.float32)).tolist()
    return np.fromiter((noise.turbulence(p, 5, True) for p in points), np.float32, len(points)).reshape(dirs.shape[:2])


def spread(soft, w, h):
    """The soft copy back at full size (bilinear, wrapping round the back)."""
    sh, sw = soft.shape
    x, y = (np.arange(w) + .5) / w * sw - .5, (np.arange(h) + .5) / h * sh - .5
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = (x - x0).astype(np.float32)[None, :], (y - y0).astype(np.float32)[:, None]
    xa, xb = x0 % sw, (x0 + 1) % sw
    ya, yb = np.clip(y0, 0, sh - 1), np.clip(y0 + 1, 0, sh - 1)
    low = soft[ya][:, xa] * (1 - fx) + soft[ya][:, xb] * fx
    top = soft[yb][:, xa] * (1 - fx) + soft[yb][:, xb] * fx
    return low * (1 - fy) + top * fy


def sample(soft, a, theta):
    """The soft height at one direction, for the mesh."""
    sh, sw = soft.shape
    x, y = (a / math.tau + .5) * sw - .5, (1 - theta / math.pi) * sh - .5
    x0, y0 = math.floor(x), math.floor(y)
    fx, fy = x - x0, y - y0
    ya, yb = min(max(y0, 0), sh - 1), min(max(y0 + 1, 0), sh - 1)
    xa, xb = x0 % sw, (x0 + 1) % sw
    low = soft[ya, xa] * (1 - fx) + soft[ya, xb] * fx
    top = soft[yb, xa] * (1 - fx) + soft[yb, xb] * fx
    return float(low * (1 - fy) + top * fy)


def normal(fine, amp):
    """Tangent-space normals of what the mesh is too coarse to carry (x east, y north, as glTF reads them)."""
    h, w = fine.shape
    theta = math.pi - (np.arange(h) + .5) / h * math.pi
    east = (np.roll(fine, -1, 1) - np.roll(fine, 1, 1)) / (2 * math.tau / w * np.maximum(np.sin(theta), .08)[:, None])
    north = np.gradient(fine, axis=0) / (math.pi / h)
    n = np.stack((-amp * east, -amp * north, np.ones_like(fine)), -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True) * .5 + .5


def _write(path, rgb):
    h, w = rgb.shape[:2]
    px = np.ones((h, w, 4), np.float32)
    px[..., :3] = np.clip(rgb, 0, 1)
    img = bpy.data.images.new(os.path.basename(path), w, h, alpha=False)
    img.pixels.foreach_set(px.ravel())
    img.filepath_raw, img.file_format = path, "PNG"
    img.save()
    bpy.data.images.remove(img)


def make(folder, amp):
    """The soft height for the mesh and the three textures as images. Painted once and kept in `folder`; painted
    again when this file or the height changes."""
    os.makedirs(folder, exist_ok=True)
    stamp = hashlib.sha1(open(__file__, "rb").read() + repr(amp).encode()).hexdigest()
    mark, kept = os.path.join(folder, "host-skin.stamp"), os.path.join(folder, "host-soft.npy")
    paths = {key: os.path.join(folder, name) for key, name in FILES.items()}
    fresh = os.path.exists(mark) and open(mark).read() == stamp and all(map(os.path.exists, [kept, *paths.values()]))
    if not fresh:
        rng = np.random.default_rng(7)  # the same walnut on every build
        dirs = directions(W, H)
        h = height(dirs)
        soft = h.reshape(H // SOFT, SOFT, W // SOFT, SOFT).mean((1, 3))
        tone, mottle = waves(dirs, rng, 10, 2, 5), waves(dirs, rng, 28, 14, 40)
        t = np.clip((h - .1) / .62, 0, 1)[..., None]  # 0 down in a crease, 1 on top of a lobe
        colour = np.where(t < .45, GROOVE + (BODY - GROOVE) * t / .45, BODY + (CREST - BODY) * (t - .45) / .55)
        colour = colour * (1 + .22 * tone + .16 * mottle)[..., None]
        rough = np.clip(.82 - .4 * t[..., 0] + .2 * mottle, .34, .96)
        fine = (h - spread(soft, W, H)) * (1 - smooth(np.abs(dirs[..., 2]), .95, .995))  # none at the poles' pinch
        _write(paths["colour"], colour)
        _write(paths["rough"], np.repeat(rough[..., None], 3, -1))
        _write(paths["normal"], normal(fine, amp))
        np.save(kept, soft)
        open(mark, "w").write(stamp)
    images = {key: bpy.data.images.load(path, check_existing=True) for key, path in paths.items()}
    for key in ("rough", "normal"):
        images[key].colorspace_settings.name = "Non-Color"
    return np.load(kept), images
