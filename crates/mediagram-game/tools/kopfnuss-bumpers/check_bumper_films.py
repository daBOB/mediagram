"""Check finished bumper films against what the TV page and the app expect, and against each other.

usage: python3 check_bumper_films.py <film.mp4>... [--final]

Every film: H.264 in yuv420p, AAC sound, 30 frames a second, 5.8 s long. With --final also 1920x1080, colours tagged
BT.709, the index at the front of the file (so it starts before it is fully read) and 3 MB at most. Prints each
film's loudness and fails if the films given are more than 1 LU apart: a round must not be announced louder than
the one before. Fails too if two of them are the same file.
"""
import hashlib
import json
import os
import re
import struct
import subprocess
import sys

from bumper_timeline import FPS, LENGTH_S

MAX_BYTES, MAX_SPREAD_LU = 3_000_000, 1.0


def index_first(path):
    """Whether the file's index (moov) comes before its pictures (mdat)."""
    with open(path, "rb") as f:
        while header := f.read(8):
            size, kind = struct.unpack(">I4s", header)
            if kind in (b"moov", b"mdat"):
                return kind == b"moov"
            if size == 1:  # a 64-bit size follows the name
                size = struct.unpack(">Q", f.read(8))[0] - 8
            if size < 8:  # a box that runs to the end of the file, or a broken one
                return False
            f.seek(size - 8, os.SEEK_CUR)
    return False


def loudness(path):
    """Integrated loudness in LUFS, as ffmpeg's ebur128 measures it."""
    log = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-af", "ebur128", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])


def faults(path, final):
    probe = json.loads(subprocess.run(["ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", path],
                                      capture_output=True, text=True, check=True).stdout)
    video = next((s for s in probe["streams"] if s["codec_type"] == "video"), {})
    audio = next((s for s in probe["streams"] if s["codec_type"] == "audio"), {})
    seconds = float(probe["format"]["duration"])
    found = [
        video.get("codec_name") != "h264" and f"video is {video.get('codec_name')}, not h264",
        video.get("pix_fmt") != "yuv420p" and f"pixels are {video.get('pix_fmt')}, not yuv420p",
        audio.get("codec_name") != "aac" and f"sound is {audio.get('codec_name')}, not aac",
        video.get("r_frame_rate") != f"{FPS}/1" and f"{video.get('r_frame_rate')} frames a second, not {FPS}",
        abs(seconds - LENGTH_S) > .02 and f"{seconds:.2f} s long, not {LENGTH_S}",
    ]
    if final:
        size = (video.get("width"), video.get("height"))
        tags = [video.get(tag, "nothing") for tag in ("color_space", "color_primaries", "color_transfer")]
        found += [
            tags != ["bt709"] * 3 and f"colours are tagged {'/'.join(tags)}, not bt709: a player would have to guess them",
            size != (1920, 1080) and f"{size[0]}x{size[1]}, not 1920x1080",
            not index_first(path) and "the index is at the end of the file (no +faststart)",
            os.path.getsize(path) > MAX_BYTES and f"{os.path.getsize(path) / 1e6:.1f} MB, over {MAX_BYTES / 1e6:.0f}",
        ]
    return [f for f in found if f]


def main():
    final = "--final" in sys.argv
    films = [a for a in sys.argv[1:] if a != "--final"]
    bad, loud, seen = False, [], {}
    for path in films:
        found = faults(path, final)
        loud.append(loudness(path))
        label = os.sep.join(os.path.abspath(path).split(os.sep)[-2:])  # with its folder: every draft is draft.mp4
        first = seen.setdefault(hashlib.sha256(open(path, "rb").read()).hexdigest(), label)
        if first != label:  # one round's film copied under another round's name
            found.append(f"the same file as {first}")
        print(f"{label:24s} {loud[-1]:6.1f} LUFS  " + ("; ".join(found) or "ok"))
        bad = bad or bool(found)
    spread = max(loud) - min(loud)
    if spread > MAX_SPREAD_LU:
        print(f"the films are {spread:.1f} LU apart, more than {MAX_SPREAD_LU:.0f}")
    sys.exit(1 if bad or spread > MAX_SPREAD_LU else 0)


if __name__ == "__main__":
    main()
