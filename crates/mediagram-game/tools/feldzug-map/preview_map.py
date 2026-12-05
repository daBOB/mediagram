"""A flat picture of Feldzug's map: regions in flat colours, every territory numbered, land links as short
ticks across the border, sea routes as dotted lines, and the structure beside the original's.

    python3 preview_map.py [--source world-source.json] [--out map-structure.png]

make_map.py runs into a temporary folder, so a preview of a trial source never touches the shipped map files.
"""
import argparse
import os
import subprocess
import sys
import tempfile

import json
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
COLOURS = [(150, 140, 130), (70, 110, 70), (150, 175, 95), (215, 185, 95), (175, 120, 140), (110, 150, 185)]
FONT = "/usr/share/fonts/TTF/FiraSans-Medium.ttf"
BOLD = "/usr/share/fonts/TTF/FiraSans-ExtraBold.ttf"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--source", default=os.path.join(HERE, "world-source.json"))
    ap.add_argument("--out", default=os.path.join(HERE, "map-structure.png"))
    args = ap.parse_args()
    tmp = tempfile.mkdtemp(prefix="feldzug-preview-")
    check = subprocess.run([sys.executable, os.path.join(HERE, "make_map.py"), "--source", args.source, "--draft",
                            "--out", tmp, "--world", os.path.join(tmp, "world.json")],
                           capture_output=True, text=True).stdout.strip().splitlines()
    world = json.load(open(os.path.join(tmp, "world.json"), encoding="utf-8"))
    ids = np.asarray(Image.open(os.path.join(tmp, "ids.png"))).astype(np.int32) // 6 - 1
    h, w = ids.shape
    px = w / 1600.0
    region = np.array([l["region"] for l in world["lands"]])
    rgb = np.full((h, w, 3), (28, 52, 70), np.uint8)
    land = ids >= 0
    rgb[land] = np.array(COLOURS, np.uint8)[region[ids[land]]]
    edge = np.zeros((h, w), bool)
    edge[:, 1:] |= ids[:, 1:] != ids[:, :-1]
    edge[1:, :] |= ids[1:, :] != ids[:-1, :]
    rgb[edge & land] = (35, 30, 28)
    img = Image.fromarray(rgb)
    d = ImageDraw.Draw(img)
    small, big = ImageFont.truetype(FONT, 30), ImageFont.truetype(BOLD, 38)
    spot = [tuple(c * px for c in l["spot"]) for l in world["lands"]]
    sea = {tuple(s) for s in world["sea"]}
    water = ids < 0
    shore = land & (np.roll(water, 1, 0) | np.roll(water, -1, 0) | np.roll(water, 1, 1) | np.roll(water, -1, 1))
    for a, b in world["links"]:
        (ax, ay), (bx, by) = spot[a], spot[b]
        if (a, b) in sea:  # studs from shore to shore, as the board draws them
            pa, pb = np.argwhere(shore & (ids == a))[::3], np.argwhere(shore & (ids == b))[::3]
            dist = np.hypot(pa[:, None, 0] - pb[None, :, 0], pa[:, None, 1] - pb[None, :, 1])
            i, j = np.unravel_index(np.argmin(dist), dist.shape)
            (y0, x0), (y1, x1) = pa[i], pb[j]
            for t in np.linspace(0, 1, max(3, int(np.hypot(x1 - x0, y1 - y0) / 22))):
                x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
                d.ellipse((x - 7, y - 7, x + 7, y + 7), fill=(245, 245, 240))
        else:
            cross = region[a] != region[b]
            d.line((ax + (bx - ax) * .3, ay + (by - ay) * .3, bx - (bx - ax) * .3, by - (by - ay) * .3),
                   fill=(255, 255, 255) if cross else (40, 35, 30), width=9 if cross else 4)
    for i, (x, y) in enumerate(spot):
        d.ellipse((x - 30, y - 30, x + 30, y + 30), fill=(250, 248, 240), outline=(35, 30, 28), width=3)
        d.text((x, y), str(i), font=small, fill=(20, 20, 20), anchor="mm")
    for r, reg in enumerate(world["regions"]):
        ys, xs = np.nonzero(ids[::8, ::8] >= 0)
        mine = region[ids[::8, ::8][ys, xs]] == r
        cx, cy = xs[mine] * 8, ys[mine] * 8
        # the label goes on the region's own land, as far as possible from every territory's number
        clear = [min(np.hypot(x - sx, y - sy) for sx, sy in spot) - 0.002 * np.hypot(x - cx.mean(), y - cy.mean()) ** 1.5
                 for x, y in zip(cx[::7], cy[::7])]
        k = int(np.argmax(clear)) * 7
        label = f"{reg['name']} · {reg['bonus']}"
        half = d.textlength(label, font=big) / 2 + 12
        x, y = min(max(cx[k], half), w - half), min(max(cy[k], 34), h - 34)  # whole label on the sheet
        d.text((x, y), label, font=big, fill=(255, 255, 255), anchor="mm", stroke_width=4, stroke_fill=(20, 20, 20))
    sheet = Image.new("RGB", (w, h + 60 + 44 * len(check)), (22, 20, 19))
    sheet.paste(img, (0, 0))
    sd = ImageDraw.Draw(sheet)
    mono = ImageFont.truetype("/usr/share/fonts/TTF/FiraMono-Regular.ttf", 32) if os.path.exists(
        "/usr/share/fonts/TTF/FiraMono-Regular.ttf") else small
    for i, line in enumerate(check):
        sd.text((40, h + 30 + 44 * i), line, font=mono, fill=(235, 230, 220))
    sheet.save(args.out)
    print(args.out, sheet.size)


if __name__ == "__main__":
    main()
