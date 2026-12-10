"""Run inside Blender, in this folder: blender -b --factory-startup --python-exit-code 1 --python test_bumper_letters.py"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "kopfnuss-arena")]

import bpy

import bumper_letters
import kn_common

cast = kn_common.collection("Test", bpy.context.scene)


def box(letter):
    """A letter's left and right edge in the row, and its height."""
    obj, offset = letter
    xs, ys = [v.co.x for v in obj.data.vertices], [v.co.y for v in obj.data.vertices]
    return offset.x + min(xs), offset.x + max(xs), max(ys) - min(ys)


def near(a, b):
    return abs(a - b) < 1e-3


# the pilot's name: eleven letters, as wide as the row
row = bumper_letters.row("Gipfelsturm", 15.6, 3.0, cast)
assert len(row) == 11
assert near(box(row[0])[0], -7.8) and near(box(row[-1])[1], 7.8), (box(row[0]), box(row[-1]))

# a long name is made smaller to fit the row
row = bumper_letters.row("Allgemeinwissen", 15.6, 3.0, cast)
assert near(box(row[0])[0], -7.8) and near(box(row[-1])[1], 7.8)

# a short one grows only as far as the largest letter allowed, and stays centred
small, large = bumper_letters.row("Hi", 15.6, 2.5, cast), bumper_letters.row("Hi", 15.6, 3.0, cast)
assert near(box(large[0])[2] / box(small[0])[2], 1.2), (box(large[0]), box(small[0]))
assert box(large[-1])[1] < 7.8 and near(box(large[0])[0], -box(large[-1])[1])

# a space is no letter, only a gap of half the letter size where letters stand a quarter apart
row = bumper_letters.row("hh hh", 15.6, bumper_letters.SIZE, cast)
assert len(row) == 4
assert near(box(row[1])[0] - box(row[0])[1], bumper_letters.GAP)
assert near(box(row[2])[0] - box(row[1])[1], bumper_letters.SIZE / 2)

# a letter with a tail under the line stands on its tail: the floor would swallow it, and QUAL would read OUAL
row = bumper_letters.row("Qual", 15.6, 3.0, cast)
lows = [min(v.co.y for v in obj.data.vertices) for obj, _ in row]
assert all(low > -1e-3 for low in lows), lows
assert near(lows[1], 0) and near(lows[3], 0), lows  # the others keep their line
print("ok")
