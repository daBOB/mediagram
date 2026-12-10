"""Geometry check of Kopfnuss sets before a render of them is shown: the Blender asset QA over each set's pieces
together (clipping, holes, floating parts, z-fighting, flipped normals).

blender -b ~/.cache/kopfnuss-arena/kopfnuss-stages.blend --python qa_sets.py -- <Set> [<Set> …]

The .blend is the one a plain `build_arena.py` run saves. Every finding is printed; the run exits 1 if any finding
is not one of the few allowed below, each with its reason.
"""
import glob
import os
import re
import sys

import bpy

SKILL = sorted(glob.glob(os.path.expanduser(
    "~/.claude/plugins/cache/blender-agent-skills/blender-agent-skills/*/skills/blender-asset-qa/scripts")))[-1]
sys.path.insert(0, SKILL)
import qa_check  # noqa: E402

# (kind of finding, piece name prefix) -> why it is meant
ALLOWED = {
    ("floating", "Pieces_"): "the chamber's cards fly in the air",
    ("floating", "ChamberBeatPuff"): "the beat's puff of cards is blown into the air",
    ("scale", "ChamberBeatPuff"): "the puff rests shrunk to nothing until its beat",
    ("floating", "EspalierLeaves"): "leaf clusters sit just off the branches",
    ("floating", "SugarCloud"): "clouds float",
    ("z-fighting", "SugarCloud"): "a cloud's own puffs graze each other: one colour, baked into one picture",
    ("floating", "Rainbow"): "the rainbow's feet end in the cloud sea",
}
KINDS = (("z-fighting", r"^z-fighting: (\S+)"), ("floating", r"^floating/detached part in (\S+)"),
         ("scale", r"^(\S+): unapplied scale"))


def kind_of(finding):
    for kind, pattern in KINDS:
        match = re.match(pattern, finding)
        if match:
            return kind, match.group(1)
    return "other", finding.split(":")[0]


def check(name):
    """Print the set's findings; return how many are not allowed."""
    scene = bpy.data.scenes["KN_Set_" + name]
    bpy.context.window.scene = scene
    pieces = sorted(o.name for o in bpy.data.collections[f"COL_{name}_Geo"].all_objects if o.type == "MESH")
    result = qa_check.run(objects=pieces, profile="game", eps=.003, uv=False)
    tris = sum(m.get("tris", 0) for m in result["objects"].values())
    bad = 0
    for finding in result["errors"]:
        kind, piece = kind_of(finding)
        why = next((reason for (k, prefix), reason in ALLOWED.items() if k == kind and piece.startswith(prefix)), None)
        bad += why is None
        print(f"@@QA {name} {'allowed' if why else 'FINDING'}: {finding}" + (f"  ({why})" if why else ""))
    for warning in result["warnings"][:12]:
        print(f"@@QA {name} warning: {warning}")
    print(f"@@QA {name} {len(pieces)} pieces, {tris} tris, {bad} findings")
    return bad


if __name__ == "__main__":
    names = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    failed = sum(check(name) for name in names)
    sys.exit(1 if failed else 0)
