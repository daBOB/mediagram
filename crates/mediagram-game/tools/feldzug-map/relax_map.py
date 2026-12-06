"""Moves the seeds of a dual-method source so its lands come out compact, of similar size and with open water
between lands that are not linked, keeping the drawing free of crossing links (so the network stays the same).

    python3 relax_map.py [--source world-source.json] [--out world-source.json] [--sweeps 250]

Each sweep moves every seed in turn down the slope of the local cost: lands far from the target area, not round,
long, outside the board; triangles with an angle under 35°; non-linked lands closer than --gap across water; the
island's crossing outside 60–110 mm; lakes shrunk below --lake of their size; land bridges over 150 mm.
"""
import argparse
import json
import os

import numpy as np

import board
from map_dual import signed_area, structure
from map_dual_shapes import crosses, measures, polygon

HERE = os.path.dirname(os.path.abspath(__file__))
MARGIN = 25.0  # mm of open water at least between the land and the board's edge


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default=os.path.join(HERE, "world-source.json"))
    ap.add_argument("--out", default=os.path.join(HERE, "world-source.json"))
    ap.add_argument("--sweeps", type=int, default=250)
    ap.add_argument("--area", type=float, default=230.0, help="target land area, cm²")
    ap.add_argument("--coast", type=float, default=50.0, help="coast width into the sea, mm (half into lakes)")
    ap.add_argument("--gap", type=float, default=45.0, help="open water between lands that are not linked, mm")
    ap.add_argument("--lake", type=float, default=0.7, help="share of its starting size a lake keeps at least")
    ap.add_argument("--wa", type=float, default=3.0, help="weight of the area")
    ap.add_argument("--wq", type=float, default=3.0, help="weight of roundness")
    ap.add_argument("--we", type=float, default=1.5, help="weight of elongation")
    ap.add_argument("--bridge", type=float, default=20.0, help="weight against long land bridges")
    args = ap.parse_args()
    src = json.load(open(args.source, encoding="utf-8"))
    p = relax(src, args)
    for land, q in zip(src["lands"], p):
        land["seed"] = [round(float(q[0]), 1), round(float(q[1]), 1)]
    src.update({"method": "dual", "coast_mm": args.coast, "lake_coast_mm": args.coast / 2})
    json.dump(src, open(args.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print("written", args.out)


def relax(src, args):
    p = np.array([l["seed"] for l in src["lands"]], float)
    n, target, size = len(p), args.area * 100, np.array(board.BOARD)
    links = [tuple(l) for l in src["links"]]
    sea = {tuple(sorted(s)) for s in src.get("sea", [])}
    land, fs, kind, nb = structure(p, links, sea)
    coast = {"sea": args.coast, "lake": args.coast / 2}
    tris = [f for f in fs if len(f) == 3]
    sign = [np.sign(signed_area(p[f])) for f in tris]
    thinnest = [min(1500.0, abs(signed_area(p[f])) / 2) for f in tris]
    lakes = [f for f in fs if len(f) > 3 and np.sign(signed_area(p[f])) == sign[0]]
    lake_min = [args.lake * abs(signed_area(p[f])) for f in lakes]
    linked = {tuple(sorted(l)) for l in links}
    shores = [f for f in fs if len(f) > 3]
    # lands facing each other across water: two or more apart on a water face's ring, or island and mainland
    near = {tuple(sorted((f[i], f[j]))) for f in shores for i in range(len(f)) for j in range(len(f))
            if min(abs(i - j), len(f) - abs(i - j)) >= 2 and np.hypot(*(p[f[i]] - p[f[j]])) < 500}
    two_apart = {tuple(sorted((f[i], f[(i + 2) % len(f)]))) for f in shores for i in range(len(f))}
    part = list(range(n))
    for _ in range(n):
        for a, b in land:
            part[a] = part[b] = min(part[a], part[b])
    main_part = max(set(part), key=part.count)
    near |= {tuple(sorted((u, w))) for u in range(n) for w in range(n)
             if part[u] != main_part and part[w] == main_part and np.hypot(*(p[u] - p[w])) < 500}
    pairs = sorted(k for k in near if k not in linked) + sorted(sea)
    bridges = [(a, b) for a, b in land if kind[(a, b)] != "tri" and kind[(b, a)] != "tri"]

    def shape_cost(pv):
        a, round_, long_ = measures(pv)
        out = args.wa * np.log(max(a, 1.0) / target) ** 2 + args.wq * (1 - round_) ** 2 + args.we * np.log(long_) ** 2
        over = np.maximum(MARGIN - pv, 0) + np.maximum(pv - (size - MARGIN), 0)
        return out + (over ** 2).sum() / 100

    def pair_cost(k, polys):
        d = np.sqrt(((polys[k[0]][:, None] - polys[k[1]][None]) ** 2).sum(-1))
        if k in sea:
            return (max(0.0, 60 - d.min()) ** 2 + max(0.0, d.min() - 110) ** 2) / 5
        return (np.maximum(0.0, (40.0 if k in two_apart else args.gap) - d) ** 2).sum() / 200

    def thin_cost(i, q):
        out = 0.0
        for u, v, w in (q[tris[i]], q[tris[i]][[1, 2, 0]], q[tris[i]][[2, 0, 1]]):
            x, y = v - u, w - u
            angle = np.arccos(np.clip(np.dot(x, y) / (np.hypot(*x) * np.hypot(*y) + 1e-9), -1, 1))
            out += max(0.0, 0.61 - angle) ** 2 * 30
        return out

    def lake_cost(i, q):
        return max(0.0, 1 - abs(signed_area(q[lakes[i]])) / lake_min[i]) ** 2 * 200

    def bridge_cost(k, q):
        return args.bridge * max(0.0, np.hypot(*(q[k[0]] - q[k[1]])) / 150 - 1) ** 2

    touch = {v: {v, *nb[v]} for v in range(n)}
    mine = {v: ([k for k in pairs if touch[v] & set(k)], [i for i, f in enumerate(lakes) if v in f],
                [i for i, f in enumerate(tris) if v in f], [k for k in bridges if v in k]) for v in range(n)}

    def local(v, q):
        """The part of the cost that moving seed v changes."""
        ps, ls, ts, bs = mine[v]
        polys = {u: polygon(u, q, nb, kind, coast) for u in touch[v] | {x for k in ps for x in k}}
        return (sum(shape_cost(polys[u]) for u in touch[v]) + sum(pair_cost(k, polys) for k in ps)
                + sum(lake_cost(i, q) for i in ls) + sum(thin_cost(i, q) for i in ts) + sum(bridge_cost(k, q) for k in bs))

    def allowed(v, q):
        """No link at v crosses another, and no triangle at v turns over or gets too thin."""
        for a, b in links:
            if v in (a, b) and any(len({a, b, c, d}) == 4 and crosses(q[a], q[b], q[c], q[d]) for c, d in links):
                return False
        return all(np.sign(signed_area(q[tris[i]])) == sign[i] and abs(signed_area(q[tris[i]])) > thinnest[i]
                   for i in mine[v][2])

    step = np.full(n, 8.0)
    rng = np.random.default_rng(1)
    for sweep in range(args.sweeps):
        for v in rng.permutation(n):
            here, g = local(v, p), np.zeros(2)
            for k in range(2):
                hi, lo = p.copy(), p.copy()
                hi[v, k] += 0.5
                lo[v, k] -= 0.5
                g[k] = local(v, hi) - local(v, lo)
            if not g.any():
                continue
            while step[v] > 0.05:
                moved = p.copy()
                moved[v] -= g / np.hypot(*g) * step[v]
                if allowed(v, moved) and local(v, moved) < here:
                    p, step[v] = moved, min(step[v] * 1.5, 20.0)
                    break
                step[v] *= 0.5
            else:
                step[v] = 0.5
        if sweep % 25 == 0:
            areas = [measures(polygon(v, p, nb, kind, coast))[0] / 100 for v in range(n)]
            print(f"sweep {sweep}: lands {min(areas):.0f}–{max(areas):.0f} cm²", flush=True)
    return p


if __name__ == "__main__":
    main()
