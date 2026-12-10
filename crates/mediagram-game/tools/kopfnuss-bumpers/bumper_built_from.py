"""What a film's frames are made from, as one line. make-bumper.sh keeps frames between runs, so that a stopped
render picks up where it stopped, and throws them away when this line is no longer the one they were made under.

usage: python3 bumper_built_from.py <film> <width> <height> <samples>

In the line: the film's name and place, the place's module and the modules it is built from, everything the kit
and the stage kit share, how long the voice says the name (the walnut's mouth moves for that long), the picture's
size and how finely it is rendered. Not in it: another film's place, the sound and the tests, so changing those
keeps the frames.
"""
import glob
import hashlib
import os
import sys

from bumper_rounds import ROUNDS, said_s

HERE = os.path.dirname(os.path.abspath(__file__))
NOT_PICTURE = ("test_", "mix_", "check_", "place_", "bumper_sound_takes", "bumper_rounds")


def built_from(film, width, height, samples):
    name, place = ROUNDS[film]
    shared = sorted(path for folder in (HERE, os.path.join(HERE, "..", "kopfnuss-arena"))
                    for path in glob.glob(os.path.join(folder, "*.py")) if not os.path.basename(path).startswith(NOT_PICTURE))
    made_of = hashlib.sha256(b"".join(open(path, "rb").read() for path in shared + [os.path.join(HERE, place + ".py")]))
    return f"{made_of.hexdigest()} {name} {place} said in {said_s(film)} s {width}x{height} {samples} samples"


if __name__ == "__main__":
    print(built_from(*sys.argv[1:5]))
