#!/usr/bin/env python3
"""Stitches Blender renders of Nachtwache's 3D boards into crisp review sheets."""

import pathlib
from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = pathlib.Path(__file__).resolve().parents[4]
BOARDS_DIR = ROOT / "plans/261122-2350-nachtwache/concept/boards"
REPORT_DIR = ROOT / "plans/261122-2350-nachtwache/reports"
REPORT_DIR.mkdir(parents=True, exist_ok=True)


def font(size: int, bold: bool = True):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for d in ("/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu"):
        p = pathlib.Path(d) / name
        if p.exists():
            return ImageFont.truetype(str(p), size)
    return ImageFont.load_default()


def make_edition_sheet(edition: str):
    is_adult = edition == "adult"
    bg = (14, 6, 8) if is_adult else (12, 14, 22)
    accent = (239, 68, 68) if is_adult else (167, 139, 250)
    title = "NACHTWACHE 3D-BRETT — BLUTNACHT (18+ · H.R. GIGER BIOMECHANIK)" if is_adult else "NACHTWACHE 3D-BRETT — SPUKNACHT (12+ · GOTHIC-GRUFT)"
    labels = [
        ("overview", "TV-Kamera (Spielansicht)"),
        ("topdown", "Draufsicht (86 Steine · 6 Bereiche)"),
        ("gate", "Zentrale Pforte (Nahaufnahme)"),
        ("shrine", "Grabstein-Schrein & Steine"),
    ]
    cw, ch = 820, 461
    pad, head_h, cap_h = 20, 74, 34
    W = pad + 2 * (cw + pad)
    H = head_h + pad + 2 * (ch + cap_h + pad)
    canvas = Image.new("RGB", (W, H), bg)
    draw = ImageDraw.Draw(canvas)
    draw.text((pad, 20), title, fill=accent, font=font(28))

    for idx, (k, label) in enumerate(labels):
        p = BOARDS_DIR / f"{edition}_{k}.png"
        if not p.exists():
            continue
        col, row = idx % 2, idx // 2
        x0 = pad + col * (cw + pad)
        y0 = head_h + pad + row * (ch + cap_h + pad)
        im = ImageOps.fit(Image.open(p).convert("RGB"), (cw, ch), method=Image.Resampling.LANCZOS)
        canvas.paste(im, (x0, y0))
        draw.rectangle((x0, y0, x0 + cw, y0 + ch), outline=accent, width=2)
        draw.text((x0 + 8, y0 + ch + 7), label, fill=(235, 232, 238), font=font(17))

    out_name = "nachtwache-board-blutnacht-giger.jpg" if is_adult else "nachtwache-board-spuknacht.jpg"
    out_path = REPORT_DIR / out_name
    canvas.save(out_path, quality=92)
    print(f"Saved {out_path}")


def make_comparison():
    cw, ch = 840, 472
    pad, head_h, cap_h = 20, 74, 34
    W = pad + 2 * (cw + pad)
    H = head_h + pad + 2 * (ch + cap_h + pad)
    canvas = Image.new("RGB", (W, H), (12, 10, 14))
    draw = ImageDraw.Draw(canvas)
    draw.text((pad, 20), "NACHTWACHE 3D-BRETT — SPUKNACHT (12+) vs. BLUTNACHT H.R. GIGER (18+)", fill=(240, 235, 245), font=font(28))
    cells = [
        ("teen_overview.png", "Spuknacht (12+) — TV-Spielansicht", (167, 139, 250)),
        ("adult_overview.png", "Blutnacht (18+ · H.R. Giger) — TV-Spielansicht", (239, 68, 68)),
        ("teen_gate.png", "Spuknacht — Zentrale Bronze-Pforte", (167, 139, 250)),
        ("adult_gate.png", "Blutnacht — H.R. Giger Rippen-Pforte", (239, 68, 68)),
    ]
    for idx, (fname, label, col) in enumerate(cells):
        p = BOARDS_DIR / fname
        if not p.exists():
            continue
        c, r = idx % 2, idx // 2
        x0 = pad + c * (cw + pad)
        y0 = head_h + pad + r * (ch + cap_h + pad)
        im = ImageOps.fit(Image.open(p).convert("RGB"), (cw, ch), method=Image.Resampling.LANCZOS)
        canvas.paste(im, (x0, y0))
        draw.rectangle((x0, y0, x0 + cw, y0 + ch), outline=col, width=2)
        draw.text((x0 + 8, y0 + ch + 7), label, fill=col, font=font(17))
    out_path = REPORT_DIR / "nachtwache-board-teen-vs-adult.jpg"
    canvas.save(out_path, quality=92)
    print(f"Saved {out_path}")


def make_baked_verify():
    pairs = [
        ("teen_overview.png", "Spuknacht — Cycles Render (Referenz)", (167, 139, 250)),
        ("teen_baked_verify.png", "Spuknacht — Gebackenes Runtime-GLB (Unlit WebP)", (167, 139, 250)),
        ("adult_overview.png", "Blutnacht — Cycles Render (Referenz)", (239, 68, 68)),
        ("adult_baked_verify.png", "Blutnacht — Gebackenes Runtime-GLB (Unlit WebP)", (239, 68, 68)),
    ]
    if not all((BOARDS_DIR / p[0]).exists() for p in pairs):
        return
    cw, ch = 840, 472
    pad, head_h, cap_h = 20, 74, 34
    W = pad + 2 * (cw + pad)
    H = head_h + pad + 2 * (ch + cap_h + pad)
    canvas = Image.new("RGB", (W, H), (12, 10, 14))
    draw = ImageDraw.Draw(canvas)
    draw.text((pad, 20), "NACHTWACHE 3D-BRETT — CYCLES vs. GEBACKENES THREE.JS RUNTIME-GLB", fill=(240, 235, 245), font=font(28))
    for idx, (fname, label, col) in enumerate(pairs):
        c, r = idx % 2, idx // 2
        x0 = pad + c * (cw + pad)
        y0 = head_h + pad + r * (ch + cap_h + pad)
        im = ImageOps.fit(Image.open(BOARDS_DIR / fname).convert("RGB"), (cw, ch), method=Image.Resampling.LANCZOS)
        canvas.paste(im, (x0, y0))
        draw.rectangle((x0, y0, x0 + cw, y0 + ch), outline=col, width=2)
        draw.text((x0 + 8, y0 + ch + 7), label, fill=col, font=font(17))
    out_path = REPORT_DIR / "nachtwache-board-baked-verify.jpg"
    canvas.save(out_path, quality=92)
    print(f"Saved {out_path}")


if __name__ == "__main__":
    make_edition_sheet("teen")
    make_edition_sheet("adult")
    make_comparison()
    make_baked_verify()
