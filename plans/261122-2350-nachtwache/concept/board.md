# Nachtwache: Board Architecture & 3D Build Plan

Status: draft for user review · 2026-11-22 · Verified against `PXL_20261122_211151879.jpg` and implemented in `crates/mediagram-game/src/nachtwache/board.rs`.

---

## 1. Exact Graph Topology (86 Playable Stones + Central Gate)

The board is modeled as a **directed/mixed graph of typed stones** (`TileId(0..86)`), completely data-driven in Rust (`src/nachtwache/board.rs`), ready to be exported to JSON for both the Blender 3D generator and the Three.js TV client.

### Node ID Allocation
| Range | Count | Region | Movement Rule |
|---|---|---|---|
| `0..49` | **49** | **Outer Ring** (6 realms × 8 stones + 1 Black Key stone at index `40`) | **Clockwise only** (`i → (i + 1) % 49`), plus optional inward branch onto a Spoke at each of the 6 realm-boundary exits |
| `49..67` | **18** | **6 Inner Spokes** (3 stepping stones per spoke, `spoke_idx * 3 + 0..3`) | **One-way inward only** (`step 0 → step 1 → step 2 → Inner Ring junction`); cannot reverse |
| `67..85` | **18** | **Inner Ring** (6 junctions + 12 intermediates, `inner_idx 0..18`) | **Bidirectional** (player picks clockwise or counter-clockwise when entering or starting on the Inner Ring) |
| `85` | **1** | **Gate Threshold** (*Stein vor der Pforte*, at 12:00) | Reached from Inner Ring `67 + 1` (11:40) or `67 + 2` (12:20); **exact roll NOT required** — landing stops movement immediately and queues the Fear-draw finale on the next turn |

### Spoke Junction Mapping (Exact Boundary Symmetry)
Every spoke connects the **last stone of a realm** (or the Black Key stone at 9:00) directly into an **Inner Ring junction** (`67 + spoke * 3`):

| Spoke | Clock Angle | Outer Entry Tile (leaving this tile may step inward) | Spoke Stones | Inner Ring Junction |
|---|---|---|---|---|
| 0 (11:00) | `-120°` (Green → Purple) | Outer `48` (Green's 8th stone) | `49, 50, 51` | `67` (`inner 0`) |
| 1 (01:00) | `-60°` (Purple → Orange) | Outer `7` (Purple's 8th stone) | `52, 53, 54` | `70` (`inner 3`) |
| 2 (03:00) | `0°` (Orange → Blue) | Outer `15` (Orange's 8th stone) | `55, 56, 57` | `73` (`inner 6`) |
| 3 (05:00) | `+60°` (Blue → Yellow) | Outer `23` (Blue's 8th stone) | `58, 59, 60` | `76` (`inner 9`) |
| 4 (07:00) | `+120°` (Yellow → Red) | Outer `31` (Yellow's 8th stone) | `61, 62, 63` | `79` (`inner 12`) |
| 5 (09:00) | `180°` (Red → Green) | Outer `40` (**Black Key Stone**) | `64, 65, 66` | `82` (`inner 15`) |

*(Angle convention: `0°` = 3 o'clock / +X, increasing clockwise so `-90°` = 12 o'clock / top of screen, matching canvas/SVG & top-down Three.js XZ layout.)*

### Special Tile Lookups (Guaranteed by Unit Tests)
- **6 Gravestones**: Outer `4` (Purple), `11` (Orange), `20` (Blue), `28` (Yellow), `35` (Red), `44` (Green)
- **6 Key Stones**: Outer `1` (Purple), `13` (Orange), `19` (Blue), `26` (Yellow), `36` (Red), `42` (Green)
- **6 Time Stones**: Outer `3` (Purple), `14` (Orange), `21` (Blue), `30` (Yellow), `37` (Red), `45` (Green)
- **6 Duel Stones**: Outer `5` (Purple), `12` (Orange), `22` (Blue), `29` (Yellow), `33` (Red), `47` (Green)
- **6 Fly Stones**: Outer `0` (Purple), `8` (Orange), `17` (Blue), `24` (Yellow), `32` (Red), `43` (Green)
- **3 Fate Stones**: Outer `10` (Orange), `25` (Yellow), `41` (Green)
- **2 Black Holes**: Outer `16` (Blue, 3:15), Outer `39` (Red, 8:45)
- **1 Black Key Stone**: Outer `40` (9:00 Red/Green border)

---

## 2. Visual & 3D Design: Two Themes on One Geometry

Just like `lebensweg-board`, we build **one master 3D stone geometry in Blender** (irregular carved flagstones, raised 6-realm gravestones, bronze/iron central Gate ring, recessed rune inlays), and export **two material/texture & lighting skins**:

### Shared 3D Layout (Top-Down Tilted Camera, ~52° Pitch)
- **Circular Stone Courtyard**: 6 wedged flagstone sectors separated by deep shadowed radial fissures (where the 6 spokes run).
- **Raised Gravestone Shrines**: Each realm's starting tile has a miniature 3D gothic headstone/monument tinted in the realm's signature color, emitting a subtle point/baked glow.
- **Central Gate (*Die Pforte*)**: Recessed circular iron-and-stone well at `(0, 0)` — doubles as the **in-scene portal where Der Nachtwächter appears** (reusing the `VideoTexture` / 3D portrait plane inside the Three.js scene — zero HTML overlay!).
- **Dice Tray**: Flanking dark stone altar beside the board where 1 or 2 `grand-allee-dice.ts` 3D dice clatter into view.
- **Player Pawns**: 2D upright gothic tokens / character medallions on dark stone plinths (matching Spieltisch's 2D-sprite board rule) with realm color halo and player number badge `1–6` (keys stay strictly **hidden** on each player's phone!).
- **Cursed Black Key Token**: Physical 3D/sprite iron skull-key resting on Outer `40` until picked up, then floating darkly above whoever carries the curse? *(No — hidden in the physical game until revealed, OR shown as a subtle dark aura only on the holder's phone! Keeping it hidden on the board once taken preserves Duel bluffing!)*

### Theme Swap: Spuknacht (12+) vs. Blutnacht (18+)
| Element | **Spuknacht** (12+ · Teenager) | **Blutnacht** (18+ · Adult Gore) |
|---|---|---|
| Stone surface | Weathered mossy limestone, moonlit blue-grey highlights, carved runes glowing softly in each realm's color | Wet black volcanic basalt, crimson blood pooling in mortar cracks, bone fragments & rusted iron staples |
| Black Holes | Swirling violet-black ethereal smoke vortex | Jagged gaping flesh-and-teeth abyssal pit dripping dark ichor |
| Gravestones | Classic gothic stone monuments (lantern, music box, bat crest, scarab, wolf, spade) | Macabre bone shrines, iron cages, hanging chains, blood-stained altars |
| Center Gate | Ornate bronze crypt seal with eerie mist rising | Rusted iron slaughter-grate ringed with skulls, pulsing dark crimson glow |
| Lighting & Fog | Cool silvery moonlight + warm amber lantern rim light | Harsh flickering blood-red hearth glow + cold dead-white lightning flashes |

---

## 3. Reusing Existing Spieltisch TV Modules

- **`client/src/tv/table/TvTableShell.tsx` & `table-shell.ts`**: Mounts the Three.js stage, handles remote settings menu, cheers/ranking handoff.
- **`client/src/tv/table/tv-sound.ts`**: Schedules dice clatter, stone footsteps, key pickup chimes, Host entrance thunder, and countdown heartbeat on the WebAudio clock.
- **`client/src/tv/grand-allee/grand-allee-dice.ts`**: Reused for 1-die and 2-dice rolls (number die + second identical die when the player picks 2 dice).
- **`client/src/tv/race/race-print.ts` & `hud-label.ts`**: Pre-drawn canvas textures for the huge ominous countdown clock (`49:00`), active player turn strip, and player number badges (`1–6`).
- **Blender build tool**: New `crates/mediagram-game/tools/nachtwache-board/` following `tools/lebensweg-board/` (Poly Haven CC0 stone/moss/metal PBR scans + procedural rune decals + `qa_board.py` mesh checks).
