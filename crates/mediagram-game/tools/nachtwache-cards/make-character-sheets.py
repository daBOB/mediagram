#!/usr/bin/env python3
"""Builds high-res contact sheets of Nachtwache's Spuknacht (12+) and Blutnacht (18+)
character portraits and wires the generated image paths into nachtwache-preview.html."""

import json
import pathlib
from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = pathlib.Path(__file__).resolve().parents[4]
PIC_DIR = ROOT / "plans/261122-2350-nachtwache/concept/character-pictures"
REPORT_DIR = ROOT / "plans/261122-2350-nachtwache/reports"
DECK_PATH = ROOT / "crates/mediagram-game/tools/nachtwache-cards/nachtwache-cards.json"
PREVIEW_PATH = ROOT / "plans/261122-2350-nachtwache/concept/nachtwache-preview.html"
MANIFEST_PATH = PIC_DIR / "manifest.json"

REPORT_DIR.mkdir(parents=True, exist_ok=True)
deck = json.loads(DECK_PATH.read_text(encoding="utf-8"))
manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8")) if MANIFEST_PATH.exists() else {}


def load_font(size: int, bold: bool = False):
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ]
    for p in candidates:
        if pathlib.Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def find_image(job_id: str):
    entry = manifest.get(job_id, {})
    if entry.get("file"):
        p = PIC_DIR / entry["file"]
        if p.exists():
            return p
    for ext in (".png", ".jpg", ".jpeg", ".webp"):
        p = PIC_DIR / f"{job_id}{ext}"
        if p.exists():
            return p
    return None


def make_edition_sheet(edition: str, out_name: str):
    is_adult = edition == "adult"
    bg = (16, 7, 9) if is_adult else (14, 15, 24)
    accent = (239, 68, 68) if is_adult else (167, 139, 250)
    card_bg = (30, 14, 17) if is_adult else (25, 28, 42)
    title_text = "NACHTWACHE — BLUTNACHT (18+ GORE & HORROR)" if is_adult else "NACHTWACHE — SPUKNACHT (12+ TEENAGER EDITION)"

    ids_meta = []
    for r in deck["realms"]:
        slug_map = {
            ("teen", 0): "teen-00-spukkind-lotta",
            ("teen", 1): "teen-01-aschenhexe-maren",
            ("teen", 2): "teen-02-nebelwolf",
            ("teen", 3): "teen-03-gruftkoenig-ramseth",
            ("teen", 4): "teen-04-graefin-vespera",
            ("teen", 5): "teen-05-moorwaechter-jakob",
            ("adult", 0): "adult-00-puppenmutter",
            ("adult", 1): "adult-01-verbrannte",
            ("adult", 2): "adult-02-knochenhaeuter",
            ("adult", 3): "adult-03-eingemauerte",
            ("adult", 4): "adult-04-blutbraut",
            ("adult", 5): "adult-05-leichengeflecht",
        }
        skin = r[edition]
        ids_meta.append((slug_map[(edition, r["id"])], skin["character_name"], f'{skin["realm_name"]} · {skin["archetype"]}', r["hex"]))

    host_id = "adult-host-waechter-der-gruft" if is_adult else "teen-host-nachtwaechter"
    host_name = "Der Gehörnte Wächter" if is_adult else "Der Nachtwächter"
    ids_meta.append((host_id, host_name, "Die Pforte · Host (Im Mantel)", "#ef4444" if is_adult else "#a78bfa"))

    cols, rows = 4, 2
    cw, ch = 420, 620
    img_h = 520
    pad = 24
    header_h = 90
    W = pad + cols * (cw + pad)
    H = header_h + pad + rows * (ch + pad)

    canvas = Image.new("RGB", (W, H), bg)
    draw = ImageDraw.Draw(canvas)
    f_head = load_font(34, bold=True)
    f_name = load_font(22, bold=True)
    f_sub = load_font(15, bold=False)

    draw.text((pad, 26), title_text, fill=accent, font=f_head)

    for idx, (jid, name, sub, hex_col) in enumerate(ids_meta):
        col, row = idx % cols, idx // cols
        x0 = pad + col * (cw + pad)
        y0 = header_h + pad + row * (ch + pad)
        rgb = tuple(int(hex_col[i : i + 2], 16) for i in (1, 3, 5))
        draw.rounded_rectangle((x0, y0, x0 + cw, y0 + ch), radius=16, fill=card_bg, outline=rgb, width=3)

        p = find_image(jid)
        if p:
            im = ImageOps.fit(Image.open(p).convert("RGB"), (cw - 16, img_h - 12), method=Image.Resampling.LANCZOS)
            canvas.paste(im, (x0 + 8, y0 + 8))
        else:
            draw.rectangle((x0 + 8, y0 + 8, x0 + cw - 8, y0 + img_h - 4), fill=(40, 20, 25))
            draw.text((x0 + 30, y0 + 220), f"MISSING: {jid}", fill=(255, 120, 120), font=f_sub)

        draw.text((x0 + 16, y0 + img_h + 12), name, fill=(245, 242, 245), font=f_name)
        draw.text((x0 + 16, y0 + img_h + 44), sub, fill=(185, 180, 195), font=f_sub)

    out_path = REPORT_DIR / out_name
    canvas.save(out_path, quality=92)
    print(f"Saved {out_path} ({W}x{H})")


def wire_preview():
    import re
    mapping = {}
    for jid, entry in manifest.items():
        if entry.get("status") == "succeeded" and entry.get("file"):
            mapping[jid] = f"character-pictures/{entry['file']}"
    html = PREVIEW_PATH.read_text(encoding="utf-8")
    inject = f"const CHAR_IMAGES = {json.dumps(mapping)};"
    if "const CHAR_IMAGES =" in html:
        html = re.sub(r"const CHAR_IMAGES = \{.*?\};", inject, html, count=1)
        PREVIEW_PATH.write_text(html, encoding="utf-8")
        print(f"Updated {len(mapping)} portraits in {PREVIEW_PATH}")
        return
    # Inject portrait image rendering into renderChars()
    html = html.replace("let DECK = null;", inject + "\nlet DECK = null;")
    old_char = """    return `<div class="char-card" style="--realm-color:${r.hex}">
      <div class="char-head">"""
    new_char = """    const slugMap = {
      teen: ["teen-00-spukkind-lotta","teen-01-aschenhexe-maren","teen-02-nebelwolf","teen-03-gruftkoenig-ramseth","teen-04-graefin-vespera","teen-05-moorwaechter-jakob"],
      adult: ["adult-00-puppenmutter","adult-01-verbrannte","adult-02-knochenhaeuter","adult-03-eingemauerte","adult-04-blutbraut","adult-05-leichengeflecht"]
    };
    const imgSrc = CHAR_IMAGES[slugMap[edition][r.id]];
    return `<div class="char-card" style="--realm-color:${r.hex}">
      ${imgSrc ? `<img src="${imgSrc}" alt="${s.character_name}" style="width:100%;aspect-ratio:3/4;object-fit:cover;border-radius:10px;border:1px solid rgba(255,255,255,0.12)" />` : ""}
      <div class="char-head">"""
    assert old_char in html
    html = html.replace(old_char, new_char, 1)

    old_host = """  document.getElementById("hostGrid").innerHTML = DECK.host_phases.map(p => {"""
    new_host = """  const hostSrc = CHAR_IMAGES[edition === "adult" ? "adult-host-waechter-der-gruft" : "teen-host-nachtwaechter"];
  document.getElementById("hostGrid").innerHTML = (hostSrc ? `<div class="char-card" style="--realm-color:var(--accent)"><img src="${hostSrc}" alt="Host" style="width:100%;aspect-ratio:3/4;object-fit:cover;border-radius:10px"/><div class="char-name">${edition==="adult"?"Der Wächter der Gruft":"Der Nachtwächter"}</div><div class="char-arch">Die Pforte · Host</div></div>` : "") + DECK.host_phases.map(p => {"""
    assert old_host in html
    html = html.replace(old_host, new_host, 1)

    PREVIEW_PATH.write_text(html, encoding="utf-8")
    print(f"Wired {len(mapping)} portraits into {PREVIEW_PATH}")


def make_host_evolution_sheet():
    bg = (16, 7, 9)
    card_bg = (30, 14, 17)
    accent = (239, 68, 68)
    stages = [
        ("adult-host-waechter-der-gruft", "Phase 1 · 100%–70%", "Der Empfang (Im Mantel)"),
        ("adult-host-phase2-uncloaked", "Phase 2 · 70%–40%", "Die Jagd (Der Mantel fällt)"),
        ("adult-host-phase3-wrath", "Phase 3 · 40%–15%", "Der Zorn (Entfesselt)"),
        ("adult-host-phase4-finale", "Phase 4 · 15%–0%", "Die letzte Stunde (Ohne Mantel)"),
    ]
    cw, ch, img_h, pad, header_h = 420, 620, 520, 24, 90
    W = pad + 4 * (cw + pad)
    H = header_h + pad + ch + pad
    canvas = Image.new("RGB", (W, H), bg)
    draw = ImageDraw.Draw(canvas)
    f_head = load_font(34, bold=True)
    f_name = load_font(21, bold=True)
    f_sub = load_font(15, bold=False)
    draw.text((pad, 26), "DER GEHÖRNTE WÄCHTER — 4 PHASEN BIS 00:00 (MIT MANTEL → ENTFESSELT)", fill=accent, font=f_head)
    for idx, (jid, title, sub) in enumerate(stages):
        x0 = pad + idx * (cw + pad)
        y0 = header_h + pad
        draw.rounded_rectangle((x0, y0, x0 + cw, y0 + ch), radius=16, fill=card_bg, outline=accent, width=3)
        p = find_image(jid)
        if p:
            im = ImageOps.fit(Image.open(p).convert("RGB"), (cw - 16, img_h - 12), method=Image.Resampling.LANCZOS)
            canvas.paste(im, (x0 + 8, y0 + 8))
        else:
            draw.rectangle((x0 + 8, y0 + 8, x0 + cw - 8, y0 + img_h - 4), fill=(40, 20, 25))
            draw.text((x0 + 30, y0 + 220), f"MISSING: {jid}", fill=(255, 120, 120), font=f_sub)
        draw.text((x0 + 16, y0 + img_h + 12), title, fill=(245, 242, 245), font=f_name)
        draw.text((x0 + 16, y0 + img_h + 44), sub, fill=(205, 175, 180), font=f_sub)
    out_path = REPORT_DIR / "nachtwache-host-evolution.jpg"
    canvas.save(out_path, quality=92)
    print(f"Saved {out_path} ({W}x{H})")


if __name__ == "__main__":
    make_edition_sheet("teen", "nachtwache-characters-spuknacht.jpg")
    make_edition_sheet("adult", "nachtwache-characters-blutnacht.jpg")
    make_host_evolution_sheet()
    wire_preview()
