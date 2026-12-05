"""Moves the seeds of a source until every one of its links is a land border or a sea route, every land has room
for its pieces, and few borders have to be cut into water.

    python3 tune_map.py [--source world-source.json] [--steps 12000] [--seed 1] [--write tuned.json]

Works on a quarter-size board for speed. A move that makes things worse is still taken now and then early on
(annealing), so the layout can get out of a dead end; the best layout seen is the one written. Seeds that leave
their region's frame ("frames" in the source, mm) cost points, so each region stays in its part of the board.
Check the result at full size with make_map.py: it refuses to write a map with problems.
"""
import argparse
import copy
import json
import math

import numpy as np

import board
from map_grow import grow
from map_links import borders, realise
from map_measure import pieces, radii

def small_board():
    board.set_scale(0.25)


WEIGHT = {}  # extra cost of missing a link, by the lands' codes: --weight A9-U3=10


def error(src):
    """Missing links, borders to cut, sea routes instead of borders, cramped or split lands, seeds off their frame."""
    region_of = [l["region"] for l in src["lands"]]
    code = [l.get("ref", "") for l in src["lands"]]
    links = [tuple(sorted(l)) for l in src["links"]]
    raw = grow(src)
    wanted = set(links)
    # a cut border becomes a channel of water: a long one through the middle of the land costs more
    cuts = sum(1 + length / 150 for p, length in borders(raw).items() if p not in wanted)
    ids, _, sea, missing = realise(raw, links)
    n = len(region_of)
    present = set(np.unique(ids).tolist())
    # room for a disc, two cannons and a rider (the room check of the look-study scripts): every territory of
    # 155 cm² or more held them, most under 152 did not; a narrow one fails earlier, so its widest circle counts too
    areas = np.bincount(ids[ids >= 0].ravel(), minlength=n) / board.PX ** 2 / 100
    widest = radii(ids, n)
    cramped = sum(max(0.0, (165 - a) / 25) for a in areas) + sum(max(0.0, (50 - r) / 8) for r in widest)
    split = 3 * sum(1 for parts in pieces(ids, n) if parts > 1)
    off = 0.0
    for land in src["lands"]:
        x0, y0, x1, y1 = src.get("frames", {}).get(str(land["region"]), (0, 0, 1600, 900))
        x, y = land["seed"]
        off += (max(0, x0 - x, x - x1) + max(0, y0 - y, y - y1)) / 25
    gone = 5 * sum(1 for i in range(n) if i not in present)
    heavy = sum(WEIGHT.get(frozenset((code[a], code[b])), 0) for a, b in missing)
    return 2 * len(missing) + heavy + 0.3 * cuts + 0.25 * len(sea) + cramped + split + off + gone


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default="world-source.json")
    ap.add_argument("--steps", type=int, default=12000)
    ap.add_argument("--step-mm", type=float, default=18.0)
    ap.add_argument("--heat", type=float, default=1.5, help="starting temperature; 0 = only improvements")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--weight", default="", help="links that must not be missed, e.g. A9-U3=10,N3-S3=10")
    ap.add_argument("--write")
    args = ap.parse_args()
    for item in filter(None, args.weight.split(",")):
        pair, w = item.split("=")
        WEIGHT[frozenset(pair.split("-"))] = float(w)
    src = json.load(open(args.source, encoding="utf-8"))
    small_board()
    rng = np.random.default_rng(args.seed)
    now = error(src)
    best, best_src = now, copy.deepcopy(src)
    print("start", round(now, 2), flush=True)
    for step in range(args.steps):
        temp = args.heat * (0.02 / max(args.heat, 0.02)) ** (step / args.steps) if args.heat else 0.0
        lands = src["lands"]
        i = int(rng.integers(len(lands)))
        twin = [k for k in range(len(lands)) if lands[k]["region"] == lands[i]["region"] and k != i]
        j = int(rng.choice(twin)) if twin and rng.random() < 0.12 else None
        old = [list(lands[i]["seed"])] + ([list(lands[j]["seed"])] if j is not None else [])
        if j is not None:  # two lands of one region trade places: untangles one stuck on the wrong side
            lands[i]["seed"], lands[j]["seed"] = old[1], old[0]
        else:
            scale = args.step_mm * (2.0 if rng.random() < 0.1 else 1.0)
            new = np.clip(np.array(old[0]) + rng.normal(0, scale, 2), 20, [1580, 880])
            lands[i]["seed"] = [round(float(new[0]), 1), round(float(new[1]), 1)]
        e = error(src)
        if e <= now or (temp and rng.random() < math.exp((now - e) / temp)):
            now = e
            if e < best:
                best, best_src = e, copy.deepcopy(src)
                print(f"step {step}: {round(e, 2)}", flush=True)
        else:
            lands[i]["seed"] = old[0]
            if j is not None:
                lands[j]["seed"] = old[1]
    print("end", round(best, 2))
    if args.write:
        board.set_scale(1)
        print("at full size:", round(error(best_src), 2))
        json.dump(best_src, open(args.write, "w", encoding="utf-8"), indent=1, ensure_ascii=False)
        print("wrote", args.write)


if __name__ == "__main__":
    main()
