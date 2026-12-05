#!/usr/bin/env python3
"""Builds visual review sheets of Nachtwache's card backs and Fate/Time cards
(with rendered titles, adaptive timestamps, and artwork), and wires card art
into nachtwache-preview.html."""

import json
import pathlib
import re
import textwrap
from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = pathlib.Path(__file__).resolve().parents[4]
PIC_DIR = ROOT / "plans/261122-2350-nachtwache/concept/card-pictures"
REPORT_DIR = ROOT / "plans/261122-2350-nachtwache/reports"
DECK_PATH = ROOT / "crates/mediagram-game/tools/nachtwache-cards/nachtwache-cards.json"
PREVIEW_PATH = ROOT / "plans/261122-2350-nachtwache/concept/nachtwache-preview.html"
MANIFEST_PATH = PIC_DIR / "manifest.json"

REPORT_DIR.mkdir(parents=True, exist_ok=True)
deck = json.loads(DECK_PATH.read_text(encoding="utf-8"))
manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8")) if MANIFEST_PATH.exists() else {}


def font(size: int, bold: bool = False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for d in ("/usr/share/fonts/TTF", "/usr/share/fonts/truetype/dejavu"):
        p = pathlib.Path(d) / name
        if p.exists():
            return ImageFont.truetype(str(p), size)
    return ImageFont.load_default()


def pic_for(jid: str):
    e = manifest.get(jid, {})
    if e.get("file"):
        p = PIC_DIR / e["file"]
        if p.exists():
            return p
    for ext in (".png", ".jpg", ".webp"):
        p = PIC_DIR / f"{jid}{ext}"
        if p.exists():
            return p
    return None


def fmt_trigger(tr: dict, total_secs: int = 3600) -> str:
    if tr["type"] == "anytime":
        return "JEDERZEIT"
    if tr["type"] == "at_pct":
        s = round(total_secs * tr["pct"] / 100)
        return f"Bei {s // 60:02d}:{s % 60:02d}"
    hi = round(total_secs * tr["high"] / 100)
    lo = round(total_secs * tr["low"] / 100)
    return f"{hi // 60:02d}:{hi % 60:02d} – {lo // 60:02d}:{lo % 60:02d}"


def draw_card(canvas, draw, x0, y0, cw, ch, jid, title, body, badge, is_adult, is_time):
    card_bg = (28, 12, 15) if is_adult else (22, 24, 36)
    border = (239, 68, 68) if (is_adult and not is_time) else (249, 115, 22) if is_adult else (167, 139, 250) if not is_time else (245, 158, 11)
    draw.rounded_rectangle((x0, y0, x0 + cw, y0 + ch), radius=14, fill=card_bg, outline=border, width=3)
    img_h = int((cw - 16) * 2 / 3)
    p = pic_for(jid)
    if p:
        im = ImageOps.fit(Image.open(p).convert("RGB"), (cw - 16, img_h), method=Image.Resampling.LANCZOS)
        canvas.paste(im, (x0 + 8, y0 + 8))
    else:
        draw.rectangle((x0 + 8, y0 + 8, x0 + cw - 8, y0 + 8 + img_h), fill=(42, 18, 22))
        draw.text((x0 + 20, y0 + 90), f"MISSING: {jid}", fill=(255, 130, 130), font=font(14))

    ty = y0 + img_h + 16
    draw.text((x0 + 14, ty), badge, fill=border, font=font(13, bold=True))
    draw.text((x0 + 14, ty + 20), title[:34], fill=(246, 242, 246), font=font(18, bold=True))
    lines = textwrap.wrap(body, width=38)[:4]
    for i, ln in enumerate(lines):
        draw.text((x0 + 14, ty + 48 + i * 19), ln, fill=(205, 198, 212), font=font(13, bold=False))


def make_pilot_sheet():
    """Renders the 4 card backs + 4 Teen vs 4 Adult sample cards side by side."""
    W = 1860
    pad = 22
    # Row 1: 4 card backs (2:3 vertical)
    bw, bh = 320, 480
    # Row 2 & 3: 4 cards across (3:2 image + text footer)
    cw, ch = 432, 430
    H = 90 + bh + 60 + 2 * (ch + pad) + pad
    canvas = Image.new("RGB", (W, H), (12, 10, 15))
    draw = ImageDraw.Draw(canvas)
    draw.text((pad, 24), "NACHTWACHE — KARTEN-PILOT (4 RÜCKSEITEN + SPUKNACHT 12+ vs. BLUTNACHT H.R. GIGER 18+)", fill=(242, 236, 246), font=font(26, bold=True))

    backs = [
        ("back-teen-fate", "Spuknacht · Schicksal", (167, 139, 250)),
        ("back-teen-time", "Spuknacht · Zeitkarte", (245, 158, 11)),
        ("back-adult-fate", "Blutnacht Giger · Schicksal", (239, 68, 68)),
        ("back-adult-time", "Blutnacht Giger · Zeitkarte", (249, 115, 22)),
    ]
    start_x = (W - (4 * bw + 3 * 48)) // 2
    for idx, (jid, lbl, col) in enumerate(backs):
        x0 = start_x + idx * (bw + 48)
        y0 = 78
        p = pic_for(jid)
        if p:
            im = ImageOps.fit(Image.open(p).convert("RGB"), (bw, bh), method=Image.Resampling.LANCZOS)
            canvas.paste(im, (x0, y0))
        draw.rectangle((x0, y0, x0 + bw, y0 + bh), outline=col, width=3)
        draw.text((x0 + 8, y0 + bh + 8), lbl, fill=col, font=font(16, bold=True))

    fate_by_id = {c["id"]: c for c in deck["fate_cards"]}
    time_by_id = {c["id"]: c for c in deck["time_cards"]}
    sample_specs = [
        ("fate", "fate_01"),
        ("fate", "fate_40"),
        ("time", "time_03"),
        ("time", "time_15"),
    ]
    base_y = 78 + bh + 54
    for row_idx, ed in enumerate(["teen", "adult"]):
        is_adult = ed == "adult"
        for col_idx, (kind, cid) in enumerate(sample_specs):
            x0 = pad + col_idx * (cw + pad)
            y0 = base_y + row_idx * (ch + pad)
            c = fate_by_id[cid] if kind == "fate" else time_by_id[cid]
            skin = c[ed]
            badge = ("BLUTNACHT" if is_adult else "SPUKNACHT") + " · " + (
                "SCHICKSAL" if kind == "fate" else fmt_trigger(c["trigger"])
            )
            draw_card(canvas, draw, x0, y0, cw, ch, f"{ed}-{cid}", skin["title"], skin["text"], badge, is_adult, kind == "time")

    out = REPORT_DIR / "nachtwache-cards-pilot.jpg"
    canvas.save(out, quality=92)
    print(f"Saved {out} ({W}x{H})")


def make_deck_sheets(edition: str, kind: str, per_sheet: int = 16):
    """Builds 4x4 contact sheets for all completed cards of one edition + deck."""
    cards = deck["fate_cards"] if kind == "fate" else deck["time_cards"]
    ready = [c for c in cards if pic_for(f"{edition}-{c['id']}")]
    if not ready:
        return
    is_adult = edition == "adult"
    cw, ch, pad, head_h = 430, 425, 20, 74
    cols = 4
    for page, start in enumerate(range(0, len(ready), per_sheet), start=1):
        chunk = ready[start : start + per_sheet]
        rows = (len(chunk) + cols - 1) // cols
        W = pad + cols * (cw + pad)
        H = head_h + pad + rows * (ch + pad)
        bg = (14, 6, 8) if is_adult else (12, 14, 22)
        accent = (239, 68, 68) if is_adult else (167, 139, 250)
        canvas = Image.new("RGB", (W, H), bg)
        draw = ImageDraw.Draw(canvas)
        ed_label = "BLUTNACHT (18+ GIGER)" if is_adult else "SPUKNACHT (12+)"
        kind_label = "SCHICKSALSKARTEN" if kind == "fate" else "ZEITKARTEN (60:00)"
        draw.text((pad, 20), f"NACHTWACHE — {ed_label} · {kind_label} ({start + 1}–{start + len(chunk)})", fill=accent, font=font(26, bold=True))
        for idx, c in enumerate(chunk):
            col, row = idx % cols, idx // cols
            x0 = pad + col * (cw + pad)
            y0 = head_h + pad + row * (ch + pad)
            skin = c[edition]
            badge = f"{c['id']} · " + ("SCHICKSAL" if kind == "fate" else fmt_trigger(c["trigger"]))
            draw_card(canvas, draw, x0, y0, cw, ch, f"{edition}-{c['id']}", skin["title"], skin["text"], badge, is_adult, kind == "time")
        out = REPORT_DIR / f"nachtwache-cards-{edition}-{kind}-p{page}.jpg"
        canvas.save(out, quality=90)
        print(f"Saved {out}")


def wire_preview():
    mapping = {}
    for jid, entry in manifest.items():
        if entry.get("status") == "succeeded" and entry.get("file"):
            mapping[jid] = f"card-pictures/{entry['file']}"
    html = PREVIEW_PATH.read_text(encoding="utf-8")
    inject = f"const CARD_IMAGES = {json.dumps(mapping)};"
    if "const CARD_IMAGES =" in html:
        html = re.sub(r"const CARD_IMAGES = \{.*?\};", inject, html, count=1)
    else:
        html = html.replace("let DECK = null;", inject + "\nlet DECK = null;")
        html = html.replace(
            '<div class="card-meta"><span>${c.id} · ${c.kind}</span></div>',
            '${CARD_IMAGES[`${edition}-${c.id}`] ? `<img src="${CARD_IMAGES[`${edition}-${c.id}`]}" alt="${s.title}" style="width:100%;aspect-ratio:3/2;object-fit:cover;border-radius:8px;border:1px solid rgba(255,255,255,0.12)" />` : ""}\n      <div class="card-meta"><span>${c.id} · ${c.kind}</span></div>',
            1,
        )
        html = html.replace(
            '<div class="card-meta">\n        <span>${c.id}</span>',
            '${CARD_IMAGES[`${edition}-${c.id}`] ? `<img src="${CARD_IMAGES[`${edition}-${c.id}`]}" alt="${s.title}" style="width:100%;aspect-ratio:3/2;object-fit:cover;border-radius:8px;border:1px solid rgba(255,255,255,0.12)" />` : ""}\n      <div class="card-meta">\n        <span>${c.id}</span>',
            1,
        )
    PREVIEW_PATH.write_text(html, encoding="utf-8")
    print(f"Wired {len(mapping)} card artworks into {PREVIEW_PATH}")


if __name__ == "__main__":
    make_pilot_sheet()
    for ed in ("teen", "adult"):
        for k in ("fate", "time"):
            make_deck_sheets(ed, k)
    wire_preview()
