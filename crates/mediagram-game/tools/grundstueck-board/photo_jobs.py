"""Plan the photo pass of the Grundstück board: which crops of the board picture to render and send, and the job
list for the image model (run by the flux1 card tool's generate-card-images.mjs).

usage: python3 photo_jobs.py crops <levels> <out.json>        crops that hold every built plot of a levels spec
       python3 photo_jobs.py jobs <renders dir> <crops.json> <levels> <jobs.json>
       python3 photo_jobs.py base <tiles.json> <whole-board render> <jobs.json>
       python3 photo_jobs.py --self-check
<levels> as in build_town.py: 0, or L:P (level L on the plots whose field number has parity P).
A crop is [x, y, w, h] in board pixels, always the model's 2K size, so its photo maps pixel for pixel onto the board.
"""
import json
import math
import os
import sys

import numpy as np

import gs_layout as L

TILE = (2752, 1536)                    # nano-banana-2 at 2K and 16:9
HEIGHT = {1: 13.0, 2: 13.0, 3: 13.0, 4: 13.0, 5: 24.0}     # a level's highest point with chimneys and flag, metres
MARGIN = 70                            # pixels round a cell kept for matching its colours to the board
STYLE = ("Turn the attached 3D render into a photorealistic aerial photograph of a real small Central European town, "
         "taken straight down from a drone. Keep the camera and the layout exactly: every building, roof, window, awning, hedge, tree, path, fence, "
         "the pavements, the lamp posts, the railway and the streets with their pale paving bands stay where they are, "
         "with the same shapes, sizes and colours. Replace only the computer-generated surfaces with real ones: asphalt "
         "in good repair without road markings, real paving stones, mown lawn and meadow grass with natural variation, "
         "trees with real branches and foliage, real plaster, roof tiles and window glass with reflections. Keep the "
         "low late-afternoon sunlight from the lower left and the direction and length of every shadow. The streets are dark "
         "asphalt along their whole length, crossed only by narrow pale paving bands. Natural colours. Add "
         "nothing the render does not show: no fences, walls or paths it does not have. No people, no vehicles. No "
         "text, no letters, no numbers, no logos, no signs with writing, no border, no frame.")
SCENES = {
    0: "unbuilt building plots: mown lawns inside clipped hedges, each with a low wooden fence along the pavement "
       "and survey stakes in its corners",
    1: "building plots with one narrow town house each, at the west end of the plot, with a front garden and a "
       "lawn behind; the plots between them are unbuilt lawns with a low wooden fence and survey stakes",
    2: "building plots with a row of two narrow town houses each, with front gardens and a lawn behind; the plots "
       "between them are unbuilt lawns with a low wooden fence and survey stakes",
    3: "building plots with a row of three narrow town houses each, with front gardens and a lawn with a shed and a "
       "kitchen garden behind; the plots between them are unbuilt lawns with a low wooden fence and survey stakes",
    4: "building plots with a row of four narrow town houses each, with front gardens and a lawn with a shed and a "
       "kitchen garden behind; the plots between them are unbuilt lawns with a low wooden fence and survey stakes",
    5: "building plots with a five-storey town hotel each, with a slate mansard roof, striped awnings and balconies, "
       "behind a paved forecourt with a round fountain and two lamp posts; the plots between them are unbuilt lawns "
       "with a low wooden fence and survey stakes",
}


def built(spec):
    """{field: level} of a levels spec's built plots (the same rule as build_town.parse_levels)."""
    if spec == "0":
        return {}
    level, parity = map(int, spec.split(":"))
    return {f: level for f in L.PLOT_FIELDS if f % 2 == parity}


def shadow_run(level):
    """How far, east and north in metres, the shadow of a level's highest point reaches over the ground."""
    sun, run = math.radians(L.SUN["bearing"] + 180), HEIGHT[level] / math.tan(math.radians(L.SUN["up"]))
    return math.sin(sun) * run, math.cos(sun) * run


def reach(field, level):
    """The board-picture box (x0, y0, x1, y1) of what a plot at a level can change: its ground, its buildings
    and their shadows."""
    h, (dx, dy) = HEIGHT[level], shadow_run(level)
    ground = L.plot_ground(field)
    box = [(x, y, z) for x, y in ground for z in (0.0, h)] + [(x + dx, y + dy, 0.0) for x, y in ground]
    p = L.project(box)
    lo, hi = np.maximum(p.min(axis=0) - MARGIN, 0), np.minimum(p.max(axis=0) + MARGIN, L.BOARD)   # nothing off the picture
    return (*lo, *hi)


def pack(boxes):
    """Crops of TILE size, inside the board, that each hold whole boxes, and together all of them: left to right,
    each crop starts at the leftmost box left over and takes every further box that fits beside it."""
    left, crops = sorted(boxes, key=lambda b: b[0]), []
    while left:
        x = int(min(max(left[0][0], 0), L.BOARD[0] - TILE[0]))
        take, y_lo, y_hi = [left[0]], left[0][1], left[0][3]
        for b in left[1:]:
            if b[2] <= x + TILE[0] and max(y_hi, b[3]) - min(y_lo, b[1]) <= TILE[1]:
                take.append(b)
                y_lo, y_hi = min(y_lo, b[1]), max(y_hi, b[3])
        y = int(min(max((y_lo + y_hi) / 2 - TILE[1] / 2, 0), L.BOARD[1] - TILE[1]))
        assert all(b[0] >= x and b[2] <= x + TILE[0] and b[1] >= y and b[3] <= y + TILE[1] for b in take), take
        crops.append([x, y, *TILE])
        left = [b for b in left if b not in take]
    return crops


WORDS = {  # what a special lot shows, for the words of a base tile
    "ereignis_kiosk": "a small kiosk with a striped awning on a paved corner",
    "ereignis_litfass": "a small square with an advertising column",
    "finanzamt": "a plain office block with a flat roof", "stadtkasse": "a small stone office building with a slate roof",
    "bahnhof": "a railway station with its platform and canopy by the tracks",
    "busbahnhof": "a bus station with three flat canopies", "strassenbahn": "a brick tram depot with two tall doors",
    "fahrradstation": "a bicycle shelter over rows of bike stands", "gaswerk": "a round gasometer in a frame of girders",
    "wasserturm": "a brick water tower with a wide tank under a pointed roof",
}
CORNER_WORDS = {0: "a town hall with a clock tower and a green copper spire on a paved square",
                10: "a builders' merchant hall with a car park", 20: "a small park with a round pond and a bandstand",
                30: "a villa in a large garden"}


def _features():
    """(world point, words) of everything a base tile may show besides the plots."""
    out = [((L.SIDE / 2, L.SIDE / 2), "a large mown green in the middle with a paved square, a fountain, paths and trees")]
    for f, kind in L.SPECIAL_FIELDS.items():
        if f % 10:
            name = ("ereignis_kiosk" if f in (2, 17, 33) else "ereignis_litfass") if kind == "ereignis" else kind
            out.append((L.to_world(f, 0.0, 21.0), WORDS[name]))
        else:
            x, y = L.spot(f)
            out.append(((x + (27 if x > 0 else -27), y + (27 if y > 0 else -27)), CORNER_WORDS[f]))
    out += [((L.SIDE / 2, -46.0), "a railway line with two tracks")]
    out += [((x, y), "detached houses with gardens along a lane, and rows of trees")
            for x, y in ((L.SIDE / 2, L.SIDE + 62), (-62, L.SIDE / 2), (L.SIDE + 62, L.SIDE / 2))]
    return out


def base_scene(tile):
    """The words for a base tile: the board's streets and plots if it shows them, and every feature inside it."""
    x, y, w, h = tile
    inside = lambda pts: [(x + 80 <= px <= x + w - 80 and y + 80 <= py <= y + h - 80) for px, py in L.project(pts)]
    parts = []
    if any(inside([L.spot(f) for f in L.PLOT_FIELDS])):
        parts.append("streets with pale paving bands and rows of " + SCENES[0])
    for point, words in _features():
        if inside([point])[0] and words not in parts:
            parts.append(words)
    return "The picture shows part of a small town from straight above: " + "; ".join(parts or ["meadows and trees"]) + "."


def crops_for(spec):
    return pack([reach(f, v) for f, v in built(spec).items()])


def jobs(renders, crops, spec, out):
    """A JPEG of each render crop next to the job list (the model refuses references of several MB), and the jobs."""
    from PIL import Image
    refs = os.path.join(os.path.dirname(out), "refs")
    os.makedirs(refs, exist_ok=True)
    stem, level = spec.replace(":", "p"), (built(spec) or {0: 0}).popitem()[1]
    listed = []
    for x, y, _, _ in crops:
        name = f"{stem}-{x}-{y}"
        Image.open(os.path.join(renders, name + ".png")).convert("RGB").save(os.path.join(refs, name + ".jpg"), quality=84)
        listed.append({"id": name, "refs": [f"refs/{name}.jpg"],
                       "scene": f"The picture shows part of a small town from the air: streets with pale paving bands, "
                                f"{SCENES[level]}; trees, hedges and gardens around."})
    _write(listed, out)


def _write(listed, out):
    spec_json = {"defaults": {"model": "nano-banana-2", "aspect_ratio": "16:9", "resolution": "2K", "style": "photo-pass"},
                 "styles": {"photo-pass": STYLE}, "jobs": listed}
    json.dump(spec_json, open(out, "w"), indent=1, ensure_ascii=False)


def base_jobs(tiles, render, out):
    """Reference JPEGs cut from the whole-board render of the empty town, and the base tiles' job list."""
    from PIL import Image
    refs = os.path.join(os.path.dirname(out), "refs")
    os.makedirs(refs, exist_ok=True)
    board, listed = Image.open(render).convert("RGB"), []
    for x, y, w, h in tiles:
        name = f"0-{x}-{y}"
        board.crop((x, y, x + w, y + h)).save(os.path.join(refs, name + ".jpg"), quality=84)
        listed.append({"id": name, "refs": [f"refs/{name}.jpg"], "scene": base_scene([x, y, w, h])})
    _write(listed, out)


def self_check():
    for spec in ("1:0", "1:1", "5:0", "5:1"):
        cs = crops_for(spec)
        for f, v in built(spec).items():
            b = reach(f, v)
            assert any(c[0] <= b[0] and b[2] <= c[0] + c[2] and c[1] <= b[1] and b[3] <= c[1] + c[3] for c in cs), (spec, f)
        print(spec, len(cs), "crops", cs)
    assert built("0") == {} and set(built("3:0")) | set(built("3:1")) == set(L.PLOT_FIELDS)
    print("self-check ok")


if __name__ == "__main__":
    cmd, *rest = sys.argv[1:] or ["--self-check"]
    if cmd == "--self-check":
        self_check()
    elif cmd == "crops":                  # "x": never replace a crops file, it ties paid photos to their plots
        json.dump(crops_for(rest[0]), open(rest[1], "x"))
    elif cmd == "jobs":
        jobs(rest[0], json.load(open(rest[1])), rest[2], rest[3])
    elif cmd == "base":
        base_jobs(json.load(open(rest[0])), rest[1], rest[2])
