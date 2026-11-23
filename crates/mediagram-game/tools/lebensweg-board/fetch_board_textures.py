"""Download the CC0 Poly Haven sources the Lebensberg board is built from.

Run with plain Python: python3 fetch_board_textures.py
Files land in ~/.cache/lebensweg-board (out of git, re-fetchable).
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "kopfnuss-arena"))
import fetch_textures as stage  # noqa: E402  the same downloader; only the list and the folder differ

LAID = ("Diffuse", "Rough")  # laid on in world space: no tangents, so no normal map; the roughness is the height
RELIEF = LAID + ("Displacement",)  # rock, snow and asphalt read by their depth, so these carry a height map
SCAN = LAID + ("nor_gl",)  # on a building's own UVs

stage.CACHE = os.path.expanduser("~/.cache/lebensweg-board")
stage.TEXTURES = {
    # ground
    "leafy_grass": ("2k", LAID), "aerial_grass_rock": ("2k", LAID), "forrest_ground_01": ("2k", LAID),
    "snow_02": ("2k", RELIEF), "clean_asphalt": ("2k", RELIEF),
    # rock, and the pebbles of the stream bed
    "rock_face_03": ("2k", RELIEF), "cliff_side": ("2k", RELIEF), "mossy_rock": ("2k", LAID), "gray_rocks": ("2k", RELIEF),
    # buildings and props, the prototype's own scans one size up and with their normal maps
    "painted_plaster_wall": ("2k", SCAN), "brick_wall_001": ("2k", SCAN),
    "brown_planks_05": ("2k", SCAN), "large_sandstone_blocks": ("2k", SCAN), "coast_sand_01": ("2k", SCAN),
    "roof_slates_02": ("2k", SCAN), "red_slate_roof_tiles_01": ("2k", SCAN),
    "clay_roof_tiles": ("2k", SCAN), "grey_roof_tiles": ("2k", SCAN), "bark_brown_02": ("2k", LAID),
    # the table the diorama stands on, and its plinth
    "fine_grained_wood": ("2k", SCAN),
}
stage.HDRIS = {"kloofendal_48d_partly_cloudy_puresky": "2k"}

if __name__ == "__main__":
    stage.main()
