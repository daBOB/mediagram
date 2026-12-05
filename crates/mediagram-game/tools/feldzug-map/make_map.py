"""Feldzug's map: grows the territories of world-source.json, finds their links, checks them, writes the map files.

    python3 make_map.py [--source world-source.json] [--adjacency] [--armies N] [--out <folder>] [--draft]

The source names regions and lands (a seed point each, mm on the 1600 x 900 mm board, y down), the links the game
has, and which links are sea routes. With "method": "dual" every triangle of the links drawn between the seeds is
shared out among its corners and the water faces get a coast (map_dual.py; relax_map.py places the seeds); else a
land is every pixel nearer to its points than to any other land's, within reach (map_grow.py). A border that is no
link is cut into water, and a link without a border must be a sea route across open water (map_links.py), so the
map's graph is exactly the declared one. --adjacency prints every border
before any cut. Every run compares the structure, and for a source whose lands carry "ref", the whole network, with
the original's (plans/261124-1540-feldzug/research/); on any problem it writes nothing and exits 1, so a broken or
trial source never replaces the shipped map. --draft writes anyway, for previews into a scratch folder.

Writes, by default next to this file: ids.png (the board scripts' format: (land + 1) * 6, 0 = sea, 3072 x 1728),
layout.json (what the look-study scripts read) and ../../maps/feldzug-world.json (what the rules read; it carries
no "ref").
"""
import argparse
import json
import os
import sys

import numpy as np
from PIL import Image

import board
from map_dual import grow as grow_dual
from map_grow import grow
from map_links import TARGET, TARGET_LINKS, borders, realise, shape
from map_measure import centres, pieces

HERE = os.path.dirname(os.path.abspath(__file__))
NETWORK = os.path.join(HERE, "..", "..", "..", "..", "plans", "261124-1540-feldzug", "research", "reference-graph.json")


def same_network(lands, links, path):
    """Whether our links are the original's, land for land through each land's "ref"; None if it cannot be told."""
    if "ref" not in lands[0] or not os.path.exists(path):
        return None
    net = json.load(open(path, encoding="utf-8"))
    code = [l["ref"] for l in lands]
    theirs = {tuple(sorted((net["lands"][a]["name"], net["lands"][b]["name"]))) for a, b in net["links"]}
    ours = {tuple(sorted((code[a], code[b]))) for a, b in links}
    return len(set(code)) == len(code) and ours == theirs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default=os.path.join(HERE, "world-source.json"))
    ap.add_argument("--out", default=HERE)
    ap.add_argument("--world", default=os.path.join(HERE, "..", "..", "maps", "feldzug-world.json"))
    ap.add_argument("--network", default=NETWORK)
    ap.add_argument("--draft", action="store_true", help="write even with problems (scratch folders only)")
    ap.add_argument("--adjacency", action="store_true")
    ap.add_argument("--armies", type=int, default=0, help="armies on every land in layout.json; 0 = a mixed game")
    args = ap.parse_args()
    src = json.load(open(args.source, encoding="utf-8"))
    lands, regions = src["lands"], src["regions"]
    region_of = [land["region"] for land in lands]
    name = lambda i: f"{i}:{lands[i]['name']}"
    ids = (grow_dual if src.get("method") == "dual" else grow)(src)
    if args.adjacency:
        for (a, b), mm in sorted(borders(ids).items()):
            kind = "inside" if region_of[a] == region_of[b] else f"{region_of[a]}-{region_of[b]}"
            print(f"{name(a):>14} {name(b):>14} {mm:6.0f} mm  {kind}")
        return 0
    links = [tuple(sorted(link)) for link in src["links"]]
    ids, found, routes, missing = realise(ids, links)
    sea = set(routes)
    problems = [f"link {name(a)}-{name(b)}: {found.get((a, b), 0):.0f} mm of border and no sea route" for a, b in missing]
    if len(set(links)) != len(links):
        problems.append("a link is declared twice")
    split = [name(i) for i, n in enumerate(pieces(ids, len(lands))) if n != 1]
    if split:
        problems.append(f"lands not in one piece: {', '.join(split)}")
    areas = [np.count_nonzero(ids == i) / board.PX ** 2 / 100 for i in range(len(lands))]  # cm²
    rows, pairs = shape(regions, region_of, links)
    print("region         lands bonus inside gates out   original")
    for r, (row, want) in enumerate(zip(rows, TARGET)):
        print(f"{regions[r]['name']:<14} {row[0]:5} {row[1]:5} {row[2]:6} {row[3]:5} {row[4]:3}   {want}{'' if row == want else '  <-'}")
    print("between", dict(sorted(pairs.items())), "" if pairs == TARGET_LINKS else f"  original {TARGET_LINKS}")
    print(f"{len(lands)} lands, {len(links)} links ({len(sea)} by sea); smallest land {min(areas):.0f} cm², largest {max(areas):.0f} cm²")
    if rows != TARGET or pairs != TARGET_LINKS:
        problems.append("the structure differs from the original's")
    network = same_network(lands, links, args.network)
    if network is not None:
        print("network: the original's, territory to territory" if network else "network: differs from the original's")
        if not network:
            problems.append("the network differs from the original's")
    for p in problems:
        print("PROBLEM:", p)
    if problems and not args.draft:  # a broken or trial source never replaces the map the game and the board read
        print("nothing written")
        return 1
    write(args, src, ids, links, sea)
    return 1 if problems else 0


def write(args, src, ids, links, sea):
    """ids.png and layout.json for the board scripts, and the map file the rules read."""
    lands, regions = src["lands"], src["regions"]
    mids = [c or tuple(l["seed"]) for c, l in zip(centres(ids, len(lands)), lands)]
    Image.fromarray(((ids + 1) * 6).astype(np.uint8), "L").save(os.path.join(args.out, "ids.png"))
    rng = np.random.default_rng(5)
    neighbours = [sorted({b for a, b in links if a == i} | {a for a, b in links if b == i}) for i in range(len(lands))]
    territories = []
    for i, c in enumerate(mids):
        number = (c[0], c[1] + 36.0)  # the disc towards the viewer
        sx, sy = (int(v * board.PX) for v in number)
        if not (0 <= sx < board.W and 0 <= sy < board.H and ids[sy, sx] == i):
            number = c
        armies = args.armies or int(rng.choice([1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 15, 23]))
        territories.append({"id": i, "region": lands[i]["region"], "owner": int(rng.integers(0, 6)), "armies": armies,
                            "centre": board.to_study(c), "number": board.to_study(number), "neighbours": neighbours[i]})
    seats = ["#ef476f", "#06d6a0", "#118ab2", "#ffd166", "#9b5de5", "#fb8500"]
    json.dump({"map": [2.4, 1.35], "seats": seats, "territories": territories, "crossings": [list(s) for s in sorted(sea)]},
              open(os.path.join(args.out, "layout.json"), "w"), indent=1)
    world = {"regions": [{"name": r["name"], "bonus": r["bonus"], "terrain": r.get("terrain", "")} for r in regions],
             "lands": [{"name": l["name"], "region": l["region"], "spot": [round(c[0]), round(c[1])]} for l, c in zip(lands, mids)],
             "links": [list(link) for link in links], "sea": [list(link) for link in sorted(sea)]}
    os.makedirs(os.path.dirname(os.path.abspath(args.world)), exist_ok=True)
    json.dump(world, open(args.world, "w", encoding="utf-8"), indent=1, ensure_ascii=False)


if __name__ == "__main__":
    sys.exit(main())
