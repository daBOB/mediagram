"""A still of one set from its stage camera, with a full room of players on its spots: the picture a world's
look is judged by. Nothing is baked; the players are the real avatars, lit by the set's own lamps."""
import os

import bpy
import numpy as np
from mathutils import Vector

import kn_common

AVATARS = os.path.expanduser("~/Workspace/mediagram/assets/game-night/avatars")  # out of git, in the main checkout
OUT = os.path.expanduser("~/.cache/kopfnuss-arena/worlds")
CAST = ["fox", "witch", "ghost", "panda", "princess", "android", "bear", "frog"]
POSES = {"witch": "cheer_with_one_hand_up", "panda": "shrug", "android": "cheer_with_one_hand_up"}
HEIGHT = 1.95  # an avatar standing, as the TV shows them beside the sets
HILL_STEPS = (3, 5, 7, 9, 10, 13, 16, 19)  # a field spread up the hill


def _bounds(objects):
    """World-space bounding box of meshes as they stand now, posed."""
    graph = bpy.context.evaluated_depsgraph_get()
    low, high = np.full(3, 1e9), np.full(3, -1e9)
    for obj in objects:
        if obj.type != "MESH" or obj.name.startswith("Icosphere") or obj.hide_render:  # the importer's bone shapes
            continue
        shown = obj.evaluated_get(graph)
        mesh = shown.to_mesh()
        co = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
        mesh.vertices.foreach_get("co", co)
        world = co.reshape(-1, 3) @ np.array(shown.matrix_world.to_3x3()).T + np.array(shown.matrix_world.translation)
        low, high = np.minimum(low, world.min(0)), np.maximum(high, world.max(0))
        shown.to_mesh_clear()
    return low, high


def _bring_in(path, name, coll):
    """Import a GLB under one handle. Returns (handle, its objects, its clips)."""
    seen, clips = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=path)
    new = [o for o in bpy.data.objects if o not in seen]
    handle = kn_common.empty(name, coll)
    for obj in new:
        if obj.parent is None:
            obj.parent = handle
    return handle, new, [a for a in bpy.data.actions if a not in clips]


def _play(objects, clips, wanted):
    """Put the rig into the clip whose name holds `wanted` (else its idle)."""
    rig = next((o for o in objects if o.type == "ARMATURE"), None)
    pick = lambda word: next((c for c in clips if word in c.name.lower()), None)
    clip = pick(wanted) or pick("idle_15") or pick("idle")
    if rig and clip:
        data = rig.animation_data or rig.animation_data_create()
        for track in data.nla_tracks:
            track.mute = True
        data.action = clip
        if clip.slots:
            data.action_slot = clip.slots[0]


def _stand(handle, objects, at, height=None):
    """Scale a figure to `height` (if given) and set it down with its feet on `at`."""
    bpy.context.view_layer.update()
    if height:
        low, high = _bounds(objects)
        handle.scale = (height / (high[2] - low[2]),) * 3
        bpy.context.view_layer.update()
    low, high = _bounds(objects)
    handle.location = Vector(handle.location) + Vector((at[0] - (low[0] + high[0]) / 2, at[1] - (low[1] + high[1]) / 2, at[2] - low[2]))
    bpy.context.view_layer.update()


def places(name):
    """Where the players stand in a set, from the left."""
    if name == "Pyramid":
        names = [f"ClimbSpot_{step}" for step in HILL_STEPS]
    else:
        names = [f"{name}Spot_{i}" for i in range(1, 9)]
    return [bpy.data.objects[n].matrix_world.translation.copy() for n in names if n in bpy.data.objects]


def render(name, camera, samples=128, width=1920):
    """Render the set `name` through `camera` to OUT/<name>.png and return the path."""
    scene = bpy.data.scenes["KN_Set_" + name]
    bpy.context.window.scene = scene
    coll = kn_common.collection(f"COL_{name}_Preview", scene)
    layer = scene.view_layers[0]
    layer.active_layer_collection = layer.layer_collection.children[coll.name]
    scene.frame_set(1)
    for obj in scene.objects:  # the still shows the world at rest, whatever frame poses the players
        if obj.get("beat"):
            obj.animation_data.action = None
    figures = []
    for who in CAST[:len(places(name))]:
        handle, objects, clips = _bring_in(f"{AVATARS}/{who}/{who}-master.glb", "Preview_" + who, coll)
        _play(objects, clips, "idle_15")
        figures.append((who, handle, objects, clips))
    scene.frame_set(20)
    for (who, handle, objects, clips), at in zip(figures, places(name)):
        _stand(handle, objects, at, HEIGHT)  # measured standing idle, so raised arms shrink nobody
        _play(objects, clips, POSES.get(who, "idle_15"))
    scene.frame_set(24)
    for (who, handle, objects, clips), at in zip(figures, places(name)):
        _stand(handle, objects, at)
    scene.camera = bpy.data.objects[camera]
    scene.cycles.samples = samples
    scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = width, width * 9 // 16, 100
    os.makedirs(OUT, exist_ok=True)
    scene.render.filepath = os.path.join(OUT, name.lower() + ".png")
    bpy.ops.render.render(write_still=True)
    print("KN_PREVIEW", name, scene.render.filepath)
    return scene.render.filepath
