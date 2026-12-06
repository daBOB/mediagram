# Code review: Lebensberg board builder (2026-11-19)

Reviewer: `code-reviewer` agent, reading only (Cycles held all cores). Scope: the 11 files of
`crates/mediagram-game/tools/lebensweg-board/` plus the reused `kopfnuss-arena` modules. The reviewer could not
write this file; it is its findings as returned, with what was done about each.

Verdict: Blender modules sound (no wrong 5.x API use, coordinates and colour spaces correct, the "standing" snow
assumption true for this board: 691 roots within 0.17 m of their lowest point). Weak: the export script's error
paths, and four QA lines that could not fail.

## Would break or silently corrupt a rebuild

| # | Finding | Done |
|---|---|---|
| A1 high | Snow line read from the browser's console log, which the daemon keeps across pages: a second export in one daemon reads the first board's line | Log cleared before the page loads; named error when the line is missing |
| A2 | `blender -b --python` exits 0 when the script raises: old `.blend` and pictures stay, QA passes on them | `--python-exit-code 1` in both usage lines and the plan |
| A3 | `named[name]` throws on a layout with no stream or no pavement | `named.get(name, ())` |
| A4 | `browse()` ignored exit codes and mixed stderr into the answer: a failed shot or goto went unseen | Throws on a non-zero exit, returns stdout alone (verified: the browser exits 1 with the reason on stderr) |
| A5 | Two sheets of a fall merged by rounding to 0.1 m; one foot sits 3 mm from a rounding edge, so a small move gives a fourth mist ball | Feet within 0.2 m are one foot |
| A6 | A scan failing to load in the browser turns its material into an untextured "picture" | Export fails on "texture failed" in the log |
| A8 | `cameras.json` written before the GLB upload; PUT accepted any file name | Written last; PUT only for `lebensberg.glb` |
| A7 | `lw_mesh` is the first mesh that used a shared material; a prop reusing the stream's paint would be misread | Not changed: the five special materials have no other users today |
| A9 | `fetch_board_textures.py` works by overwriting `fetch_textures.py`'s module globals | Not changed: fix belongs in the Kopfnuss downloader when it is next touched |

## QA lines that did not test what they printed

| # | Finding | Done |
|---|---|---|
| B1 | "in the snow" compared with the scatter's own cut, so it could only fail if the scatter broke; the shader's drifts begin 0.7 m lower, so grass stands in the first drifts | Line reworded to say so. Grass through the first drifts is kept (reads as thin early snow) |
| B2 | Nothing tested tufts under the mountain's shell or a ledge's lip, the two faults found while building | New count: ground above the root |
| B3 | No tufts at all passed every check | "none at all" count |
| B4 | Mist check true by construction | Ball count against sheets / 2 |
| B5 | Tests are at the roots; blades lean up to 15 cm out | Said in the docstring and the lines |

## Cosmetic, dead, unused

- C1 `lw_glow` exported, never read: lamp heads, the campfire and headlights were plain paint. Now exported with
  their colour and used as emission.
- C2 59 MB of unused downloads: `gravelly_sand`, and normal maps of the ten world-space scans. Removed from the list.
- C3 The importer's bone-shape spheres rendered only because the build linked every mesh into the standing
  collection. Import now runs with `disable_bone_shape=True`; the hide code and its QA line are gone.
- C4 Coat weight on the field discs was set twice (the importer already reads the clearcoat extension; verified
  on the raw import). Removed.
- C5 Material cache keys left out roughness and the vertex-colour flag. Added.
- C6 A 30 m ray let the balloon clear a bald disc of tufts. Only what reaches within a metre of its ground counts now.
- C7 `FOV` duplicated the page's camera; a comment pointed at a plan. Both fixed. The export still reads the
  prototype from its dated plan folder: that is where the prototype lives.
- C8 QA repeated the build's constants. It imports them now (`build_board.py` got a main guard).
- C9 A change to the Kopfnuss `Shader` changes this board with no test between them. Accepted.

## After the fixes

Export reruns in 20 s (138 materials). Build exit 0, 116 materials, 3 mist balls. `qa_board.py`: every count 0
with 55,792 tufts. Largest file 149 lines.

## Unresolved

- Version: the repo asks for a Spieltisch-line bump before a commit; nothing is committed.
