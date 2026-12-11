"""Build and render one Kopfnuss round bumper on the stage kit, in Cycles: the round's name arrives in the round's
own place, the walnut reads it, then flies at the camera and swallows it.

Stills:  blender -b --factory-startup --python build_bumper.py -- <film> <out> --frames 1,53,100
Film:    blender -b --factory-startup --python build_bumper.py -- <film> <out> --anim
Options: --res 960 540   --samples 48   --range 1 150

<film> is a key of bumper_rounds.ROUNDS. Stills land in <out> as still-fNNN.jpg, a film's frames in <out>/frames;
frames already there are not rendered again, so a stopped render picks up where it stopped.
"""
import importlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "kopfnuss-arena")]  # Blender does not add the script's folder

import bpy

import build_arena
import bumper_film
import kn_library
from bumper_rounds import ROUNDS, said_s

film, out, *options = sys.argv[sys.argv.index("--") + 1:]
if film not in ROUNDS:
    sys.exit(f"no film '{film}': {', '.join(ROUNDS)}")
name, place_module = ROUNDS[film]
scene = bpy.context.scene
for obj in list(scene.objects):
    bpy.data.objects.remove(obj, do_unlink=True)
M = kn_library.build()
build_arena._render_settings(scene)
place = importlib.import_module(place_module).build(scene, M)
bumper_film.shoot(place, name, scene, said_s(film))
bumper_film.render(scene, os.path.expanduser(out), options)
