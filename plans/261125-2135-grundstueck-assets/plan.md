# Grundstück assets

User, 2026-11-25: "lets build the assets for game grundstück"; then picked "32 fields, 22 plots" and
"write it and build". Design: spieltisch `design/grundstueck-design.md`. Look (approved 2026-11-24): slanted
drone view, Blender town turned into a photo by the image model (route 2).

## Phases

At 23:25 the user turned the board into the original's shape ("Square ring of tiles", "40 fields like
Monopoly"), approved the square render with drawn tile marks, and chose krea.ai for the photo pass.
The 32-field photo town below "Findings" is superseded; its tools carried over.

| # | Phase | Status |
|---|---|---|
| 1 | Design doc for 40 fields (spieltisch `design/grundstueck-design.md`) | done |
| 2 | Square town in Blender: ring, 22 plots, 18 special lots, 4 corners, green, railway, outskirts | done, geometry checked |
| 3 | Base photo: 18 tiles of the 6144 x 6144 board through Krea, joined | waits for KREA_API_KEY |
| 4 | Plot cells: 22 plots x levels 1-5 from 85 crops through Krea (about $10) | 85 crops + outlines rendered and checked, jobs-LpP.json written; photos wait for the key |
| 5 | Ereignis card pictures (32, flux1) | done |
| 6 | Field map for the TV (`python3 gs_layout.py map`) | done |
| 7 | Tile marks (group band, name, price, corner titles) as TV overlay | mock in reports/square; client work |

## Tools (crates/mediagram-game/tools/grundstueck-board)

- `build_town.py`: builds the town, renders the board or pixel-exact crops (`--crops`), ID masks (`--masks`),
  street mask (`--streets`). Layout and camera in `gs_layout.py` (no Blender; `python3 gs_layout.py map`).
- `photo_jobs.py`: crops per level (`crops L:P`), job lists for the flux1 card tool.
- `photo_mosaic.py`: joins base tiles; the cut picks the tile truer to the render, avoids plots and tile
  edges; streets, railway and car park come from the render graded to the photo; lavender tints removed.
- `photo_cells.py`: cuts each plot's cell (ground + exact building outline), matches its colours, derives its
  cast shadow from the renders; `compose` builds a board for given levels.
- `photo_krea.py`: runs a job list through Krea (google/nano-banana-2, $0.12 at 2K), records each Krea job id
  before waiting, stops at `--max-usd`, saves each picture at its reference's pixel size.
- Card pictures: `generate-card-images.mjs` of the Lebensweg branch (`mediagram-lebensweg-board`), run in place.
  When both branches are on main, keep one copy of it.

## Work files (out of git, ~/.cache/grundstueck-board/photo)

renders/ (Cycles crops, 0-board.png, masks), photos/ (model output), base-board.png, cells/, board-map.json,
crops-*.json, jobs-*.json with manifest.json (paid requests; never delete).

## Findings

- 4K photo pass (5504 px) drops the paving bands between fields: not usable; 2K at 1:1 keeps them.
- The model invents most near tile edges (a level crossing, a cobbled street, missing bands, a lavender
  cast): one tile per region is not enough, hence 16 overlapping tiles and the render-guided cut.
- Blender's flat (Workbench) masks need the camera's near clip at 100 m: at 0.1 m, 3 cm apart z-fights.
- Credits: flux1 floor 1 000 (user's rule); another session spends on the same account at the same time.

## Open

- Square board (~/.cache/grundstueck-board/square): base-jobs.json (18) and jobs-{1..5}p{0,1}.json (85) ready,
  103 x $0.12 = $12.36 under the $15 cap. First run one base tile to check Krea keeps the paving bands:
  `photo_krea.py base-jobs.json photos --only '^0-1696-1843$'`.
- Pawn figure on the photo untested; owner colours as overlays untested.
