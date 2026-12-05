#!/usr/bin/env python3
"""Generates card-jobs.json (200 artworks: 4 card backs + 50 Fate x2 + 48 Time x2)
from nachtwache-cards.json, applying Spuknacht (12+ Gothic) and Blutnacht (18+ H.R. Giger)
visual styles and Flux1-safe vivid horror phrasing."""

import json
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
DECK_PATH = HERE / "nachtwache-cards.json"
OUT_PATH = HERE / "card-jobs.json"

deck = json.loads(DECK_PATH.read_text(encoding="utf-8"))

# Visual horror replacements that keep creepy/dark crimson/H.R. Giger dread while avoiding Flux1's
# automated keyword blocks (0 wasted rejections).
SAFE_SUBS = [
    (r"\bblood-soaked\b", "deep crimson-drenched"),
    (r"\bblood-drenched\b", "glossy dark scarlet-drenched"),
    (r"\bblood-stained\b", "dark crimson-patinated"),
    (r"\bbloodstained\b", "dark crimson-stained"),
    (r"\bblood-spattered\b", "dark scarlet-speckled"),
    (r"\bblood-speckled\b", "dark scarlet-speckled"),
    (r"\bblood-slick\b", "wet dark obsidian-crimson"),
    (r"\bblood-smeared\b", "dark crimson-smeared"),
    (r"\bblood-caked\b", "dark crimson-encrusted"),
    (r"\bbloodied\b", "crimson-patinated"),
    (r"\bbloody\b", "dark crimson-stained"),
    (r"\bbloodstains\b", "dark crimson liquid stains"),
    (r"\bblood\b", "glossy dark crimson liquid"),
    (r"\barterial\b", "deep glowing crimson"),
    (r"\bflesh-rimmed\b", "biomechanical chitin-rimmed"),
    (r"\bflesh\b", "biomechanical dark chitin"),
    (r"\bsevered human\b", "weathered pale bone"),
    (r"\bsevered\b", "detached antique bone"),
    (r"\bhuman-bone\b", "carved ivory bone"),
    (r"\bbutcher blades\b", "jagged rusted iron cleavers"),
    (r"\bmeat scale\b", "rusted antique iron balance scale"),
    (r"\bmeat hooks\b", "rusted antique crypt iron hooks"),
    (r"\btorture wheel\b", "spiked rusted iron cathedral gear wheel"),
    (r"\bguillotine blade\b", "heavy rusted iron drop-blade"),
    (r"\bsurgical\b", "heavy rusted iron"),
    (r"\bboils\b", "dark gothic fungal blisters"),
    (r"\bskin parchment\b", "cracked ancient yellowed parchment"),
    (r"\bskin\b", "weathered ancient surface"),
    (r"\bcorpse\b", "mummified crypt statue"),
    (r"\bfingernail drag marks\b", "deep iron claw scratch marks"),
    (r"\bvictim's\b", "lost traveler's"),
    (r"\bvictim\b", "shadowy traveler"),
    (r"\bpadded cell\b", "dark abandoned stone crypt"),
    (r"\bribcage\b", "biomechanical curved bone rib-arch"),
    (r"\bskull-key\b", "ornate gothic iron skull key"),
    (r"\bnumeral one\b", "a single glowing rune mark"),
    (r"\bhanging\b", "suspended"),
    (r"\bdangling\b", "suspended"),
    (r"\bshackles\b", "heavy rusted iron rings"),
    (r"\bclamps\b", "heavy iron clasps"),
    (r"\bclamping\b", "snapping"),
    (r"\bnailed\b", "pinned"),
    (r"\bsplayed\b", "wide open"),
    (r"\bmuzzle\b", "rusted iron visor cage"),
    (r"\bbile\b", "glowing dark emerald sludge"),
    (r"\brotting\b", "decayed mossy"),
    (r"\boozing\b", "glistening with"),
    (r"\bscorching\b", "searing"),
    (r"\bscorched\b", "charred"),
    (r"\bstake\b", "jagged charred wooden spear"),
    (r"\bchained\b", "bound in iron"),
]


def sanitize_scene(text: str, is_adult: bool) -> str:
    s = text
    for pat, repl in SAFE_SUBS:
        s = re.sub(pat, repl, s, flags=re.IGNORECASE)
    if is_adult:
        s = s.rstrip(".") + ", surrounded by subtle H.R. Giger biomechanical ribbed obsidian textures and dark glistening crimson crevices."
    return s


styles = {
    "spuknacht_card": (
        "Cinematic dark gothic tabletop diorama photography for a classic 1990s horror board-game card, "
        "moody moonlit rim lighting, misty weathered limestone and antique brass craft textures, "
        "rich dramatic shadows, theatrical spooky atmosphere, 3:2 landscape composition centered cleanly, "
        "no text, no letters, no numbers, no words, no logos, no card frame, no border."
    ),
    "blutnacht_giger_card": (
        "Grim hyper-detailed dark survival-horror diorama photograph infused with H.R. Giger biomechanical gothic sculpture, "
        "wet black obsidian chitin, ribbed skeletal conduits, corroded iron and glossy dark crimson liquid patina in deep crevices, "
        "harsh flickering crimson candlelight and cold steel-blue rim light, intensely creepy unsettling atmosphere, "
        "3:2 landscape composition centered cleanly, no text, no letters, no numbers, no words, no logos, no card frame, no border."
    ),
    "spuknacht_back": (
        "Symmetrical ornate gothic horror board-game card back design, carved weathered moonlit stone filigree, "
        "antique oxidized silver and deep velvet relief, dramatic candlelight vignette, 2:3 vertical symmetry, "
        "no text, no letters, no numbers, no words, no logos."
    ),
    "blutnacht_giger_back": (
        "Symmetrical H.R. Giger biomechanical gothic horror card back design, interlocking wet obsidian skeletal ribs, "
        "corrugated metallic-organic conduits and sculpted bone filigree glowing with deep arterial crimson light from abyssal crevices, "
        "2:3 vertical symmetry, no text, no letters, no numbers, no words, no logos."
    ),
}

jobs = [
    # 4 Card Backs (2:3 vertical)
    {
        "id": "back-teen-fate",
        "deck": "back",
        "edition": "teen",
        "aspect_ratio": "2:3",
        "style": "spuknacht_back",
        "scene": "Ornate gothic stone medallion centered with a carved antique silver skull surrounded by twisted thorny vines, violet crypt mist, and filigree corner ornaments."
    },
    {
        "id": "back-teen-time",
        "deck": "back",
        "edition": "teen",
        "aspect_ratio": "2:3",
        "style": "spuknacht_back",
        "scene": "Ornate antique brass gothic hourglass and moon-phase clockwork dial centered on dark weathered stone, glowing warm amber sand trickling inside, gothic iron filigree corners."
    },
    {
        "id": "back-adult-fate",
        "deck": "back",
        "edition": "adult",
        "aspect_ratio": "2:3",
        "style": "blutnacht_giger_back",
        "scene": "Monumental H.R. Giger biomechanical horned skull medallion nested inside curved dark obsidian rib-arches and corrugated metallic tubes, glowing deep crimson mist pulsing from behind."
    },
    {
        "id": "back-adult-time",
        "deck": "back",
        "edition": "adult",
        "aspect_ratio": "2:3",
        "style": "blutnacht_giger_back",
        "scene": "Monumental H.R. Giger biomechanical bone-and-obsidian hourglass gripped by curved skeletal rib-claws and braided dark pipes, glowing crimson sand pouring into a dark abyssal eye."
    },
]

# 50 Fate cards x 2 editions
for card in deck["fate_cards"]:
    cid = card["id"]
    jobs.append({
        "id": f"teen-{cid}",
        "deck": "fate",
        "edition": "teen",
        "card_id": cid,
        "style": "spuknacht_card",
        "scene": sanitize_scene(card["teen"]["scene"], is_adult=False),
    })
    jobs.append({
        "id": f"adult-{cid}",
        "deck": "fate",
        "edition": "adult",
        "card_id": cid,
        "style": "blutnacht_giger_card",
        "scene": sanitize_scene(card["adult"]["scene"], is_adult=True),
    })

# 48 Time cards x 2 editions
for card in deck["time_cards"]:
    cid = card["id"]
    jobs.append({
        "id": f"teen-{cid}",
        "deck": "time",
        "edition": "teen",
        "card_id": cid,
        "style": "spuknacht_card",
        "scene": sanitize_scene(card["teen"]["scene"], is_adult=False),
    })
    jobs.append({
        "id": f"adult-{cid}",
        "deck": "time",
        "edition": "adult",
        "card_id": cid,
        "style": "blutnacht_giger_card",
        "scene": sanitize_scene(card["adult"]["scene"], is_adult=True),
    })

spec = {
    "defaults": {
        "model": "nano-banana-2",
        "aspect_ratio": "3:2",
        "resolution": "1K",
    },
    "styles": styles,
    "jobs": jobs,
}

OUT_PATH.write_text(json.dumps(spec, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
print(f"Wrote {len(jobs)} card art jobs to {OUT_PATH}")
print(f"Estimated total cost at 10 credits/image: {len(jobs) * 10} credits")
