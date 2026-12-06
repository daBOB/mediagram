"""Signed distance to the head's surface on a 1 cm grid in the head's own frame (negative = inside)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I drops the script's own folder
import numpy as np
from push_paws_out_of_head_gltf import head_frame, side_extent, CELL

BAND = 0.02  # metres around the surface where the distance is exact; farther out only the side is known


def underside(pts):
    g = np.full((200, 200), np.inf)
    ix, iz = (np.floor(pts[:, [0, 2]] / CELL).astype(int) + 100).T
    np.minimum.at(g, (ix, iz), pts[:, 1])
    pad = np.pad(g, 1, constant_values=np.inf)
    return np.min([pad[1 + a:201 + a, 1 + b:201 + b] for a in (-1, 0, 1) for b in (-1, 0, 1)], 0)


def head_vertices(rig, thr=0.5):
    """Vertices that mostly follow the head. Meshy weights the lower cheeks and jaw fur only 50-90 % to the
    head (the rest to the neck), and they reach as far out as the rest of the head, so 0.9 misses them."""
    names = [rig.nodes[n]["name"] for n in rig.jnts]
    ks = [names.index(j) for j in ("Head", "head_end", "headfront") if j in names]
    w = sum(((rig.J == k) * rig.Wt).sum(1) for k in ks)
    return np.nonzero(w >= thr)[0]


class HeadField:
    def __init__(self, rig):
        w = rig.world(0.0)
        o, r = head_frame(w, rig)
        idx = head_vertices(rig)
        k = [rig.nodes[n]["name"] for n in rig.jnts].index("Head")
        skin = (w(rig.jnts[k]) @ rig.ibm[k])[:3, :3]
        nrm = rig.acc(rig.j["meshes"][0]["primitives"][0]["attributes"]["NORMAL"]).astype(float)[idx] @ skin.T @ r
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
        v = (rig.skinned(w, idx) - o) @ r
        self.lo = v.min(0) - 0.06
        self.shape = np.ceil((v.max(0) + 0.06 - self.lo) / CELL).astype(int) + 1
        cell = np.round((v - self.lo) / CELL).astype(int)
        span = int(np.ceil(BAND / CELL))
        offs = np.stack(np.meshgrid(*[np.arange(-span, span + 1)] * 3, indexing="ij"), -1).reshape(-1, 3)
        best = np.full(self.shape, np.inf)
        for chunk in range(0, len(v), 2000):
            c = cell[chunk:chunk + 2000, None, :] + offs[None]
            centre = c * CELL + self.lo
            dv = centre - v[chunk:chunk + 2000, None, :]
            d = np.linalg.norm(dv, axis=2)
            sgn = np.where(np.einsum("nkj,nj->nk", dv, nrm[chunk:chunk + 2000]) < 0, -1.0, 1.0)
            ok = (d <= BAND) & np.all((c >= 0) & (c < self.shape), axis=2)
            flat = np.ravel_multi_index(tuple(c[ok].T), self.shape)
            sd = (sgn * d)[ok]
            # keep, per cell, the entry with the smallest distance
            order = np.lexsort((np.abs(sd), flat))
            flat, sd = flat[order], sd[order]
            first = np.r_[True, flat[1:] != flat[:-1]]
            cur = best.ravel()
            take = np.abs(sd[first]) < np.abs(cur[flat[first]])
            cur[flat[first][take]] = sd[first][take]
        self.sdf = best
        # outside the band only the side is known: the old two-axis test says inside or out
        miss = ~np.isfinite(best)
        centre = np.argwhere(miss) * CELL + self.lo
        low = underside(v)
        inside = np.zeros(len(centre), bool)
        for side in (1, -1):
            ext = side_extent(v, side)
            sel = (np.sign(centre[:, 0]) == side) | ((centre[:, 0] == 0) & (side == 1))
            p = centre[sel]
            iy, iz = (np.floor(p[:, 1:] / CELL).astype(int) + 100).T
            ix = np.floor(p[:, 0] / CELL).astype(int) + 100
            ok = (iy >= 0) & (iy < 200) & (iz >= 0) & (iz < 200) & (ix >= 0) & (ix < 200)
            res = np.zeros(len(p), bool)
            res[ok] = (ext[iy[ok], iz[ok]] - side * p[ok, 0] > 0) & (p[ok, 1] - low[ix[ok], iz[ok]] > 0)
            inside[sel] = res
        self.sdf[miss] = np.where(inside, -BAND, BAND)

    def values(self, p):
        """Signed distance to the head's surface (metres, negative inside) at those of the points `p`
        (head frame) that lie within the grid; the rest are well outside the head."""
        g = (p - self.lo) / CELL
        i0 = np.floor(g).astype(int)
        f = g - i0
        ok = np.all((i0 >= 0) & (i0 < self.shape - 1), axis=1)
        i0, f = i0[ok], f[ok]
        val = np.zeros(len(f))
        for dx in (0, 1):
            for dy in (0, 1):
                for dz in (0, 1):
                    wgt = (f[:, 0] if dx else 1 - f[:, 0]) * (f[:, 1] if dy else 1 - f[:, 1]) * (f[:, 2] if dz else 1 - f[:, 2])
                    val = val + wgt * self.sdf[i0[:, 0] + dx, i0[:, 1] + dy, i0[:, 2] + dz]
        return val

    def depth(self, p):
        """Deepest point of `p` (head frame, metres) inside the head; negative is the clearance."""
        val = self.values(p)
        return float(-val.min()) if len(val) else -np.inf
