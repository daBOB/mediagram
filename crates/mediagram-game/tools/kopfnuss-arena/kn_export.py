"""Export the baked stages, one file per world, and the showmaster for the TV."""
import os

import bpy
from kn_beat import FPS

PARTS = ("Rig", "Baked", "FX", "Cameras")


def export_world(path, set_name):
    """One set as the world's own file: its rig empties (spots, stage groups), baked meshes, effect meshes, stage
    cameras and, where it has one, its beat as a clip. No lights, no source pieces."""
    scene = bpy.data.scenes.new("KN_Export_" + set_name)
    scene.render.fps = FPS  # a new scene counts 24 frames a second: the beat, keyed at 30, would play a quarter slower
    for part in PARTS:
        scene.collection.children.link(bpy.data.collections[f"COL_{set_name}_{part}"])
    _write(scene, path, stage=True)


def export_host(path):
    _write(bpy.data.scenes["KN_Host"], path, stage=False)


def _write(scene, path, stage):
    """The stage goes out with its cameras and without normals: its sets are unlit pictures, and the few effect
    meshes that shade by their normal get one computed on the TV. The host is lit, so it keeps its normals."""
    bpy.context.window.scene = scene
    result = bpy.ops.export_scene.gltf(
        filepath=path, export_format="GLB", use_active_scene=True, export_apply=True, export_cameras=stage,
        export_normals=not stage, export_lights=False, export_extras=True, export_image_format="WEBP",
        export_image_quality=85, export_animation_mode="ACTIONS", export_anim_slide_to_zero=True)
    if result != {"FINISHED"} or not os.path.getsize(path):
        raise RuntimeError(f"export of {path} ended with {result}")
    print("KN_EXPORTED", path, os.path.getsize(path), "bytes")
