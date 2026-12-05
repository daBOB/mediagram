"""Placed models, daylight, cameras and render settings for the Grundstück town.

Bearings are compass-like: 0 is +y (north), 90 is +x (east).
"""
import glob
import math
import os

import bpy
from mathutils import Vector

from gs_materials import CACHE

_library = {}


def _load(asset):
    """A Poly Haven model's objects in a collection of their own, outside the scene, and the model's height."""
    if asset not in _library:
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=glob.glob(os.path.join(CACHE, "models", asset, "*.gltf"))[0])
        bpy.context.view_layer.update()
        lib, top = bpy.data.collections.new("LIB_" + asset), 0.0
        for obj in set(bpy.data.objects) - before:
            if obj.type == "MESH":
                top = max(top, max((obj.matrix_world @ Vector(corner)).z for corner in obj.bound_box))
            for owner in obj.users_collection:
                owner.objects.unlink(obj)
            lib.objects.link(obj)
        _library[asset] = (lib, top)
    return _library[asset]


def stand(coll, asset, x, y, height=None, turn=0.0, z=0.0):
    """One instance of a model with its foot at (x, y, z), scaled to `height` metres if given."""
    lib, top = _load(asset)
    obj = bpy.data.objects.new(asset, None)
    obj.instance_type, obj.instance_collection = "COLLECTION", lib
    obj.location, obj.rotation_euler.z = (x, y, z), turn
    if height:
        obj.scale = (height / top,) * 3
    coll.objects.link(obj)
    return obj


def _towards(bearing, pitch):
    a, p = math.radians(bearing), math.radians(pitch)
    return Vector((math.sin(a) * math.cos(p), math.cos(a) * math.cos(p), math.sin(p)))


def daylight(scene, coll, elevation=27.0, bearing=228.0, sky=.14, sun=7.0):
    """A clear late-afternoon sky and its sun, the sun standing at `bearing`, `elevation` degrees up. The sky
    lights and mirrors; the lamp is the one sun, so its direction is exactly what is asked for."""
    world = bpy.data.worlds.new("GS_World")
    world.use_nodes = True
    nodes, link = world.node_tree.nodes, world.node_tree.links.new
    nodes.clear()
    air = nodes.new("ShaderNodeTexSky")
    kinds = [item.identifier for item in air.bl_rna.properties["sky_type"].enum_items]
    air.sky_type = next((k for k in kinds if "MULTIPLE" in k), kinds[0])
    air.sun_disc, air.sun_elevation, air.sun_rotation = False, math.radians(elevation), math.radians(bearing)
    light = nodes.new("ShaderNodeBackground")
    light.inputs["Strength"].default_value = sky
    link(air.outputs["Color"], light.inputs["Color"])
    link(light.outputs["Background"], nodes.new("ShaderNodeOutputWorld").inputs["Surface"])
    scene.world = world
    lamp = bpy.data.lights.new("GS_Sun", "SUN")
    lamp.energy, lamp.color, lamp.angle = sun, (1.0, .9, .76), math.radians(.9)
    obj = bpy.data.objects.new("GS_Sun", lamp)
    obj.rotation_euler = (-_towards(bearing, elevation)).to_track_quat("-Z", "Y").to_euler()
    coll.objects.link(obj)


def camera(coll, name, at, pitch, bearing, distance, lens=50.0, ortho=None):
    """A camera standing `distance` from `at` on `bearing`, looking down on it by `pitch` degrees. With `ortho`
    it sees without perspective, that many metres wide: every plot then has the same shape in the picture."""
    data = bpy.data.cameras.new("CAM_" + name)
    data.lens, data.clip_end = lens, 3000
    if ortho:
        data.type, data.ortho_scale = "ORTHO", ortho
    obj = bpy.data.objects.new(data.name, data)
    obj.location = Vector(at) + _towards(bearing, pitch) * distance
    obj.rotation_euler = (Vector(at) - obj.location).to_track_quat("-Z", "Y").to_euler()
    coll.objects.link(obj)
    return obj


def render_settings(scene, size, samples, view="AgX", look="AgX - Medium High Contrast", exposure=0.0):
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples, scene.cycles.use_adaptive_sampling, scene.cycles.adaptive_threshold = samples, True, .02
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces, scene.cycles.transparent_max_bounces = 6, 24   # leaves are cut out by alpha
    scene.cycles.caustics_reflective = scene.cycles.caustics_refractive = False
    scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = 1920, 1080, size
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform, scene.view_settings.exposure = view, exposure
    try:
        scene.view_settings.look = look
    except TypeError:                     # a look belongs to its view transform; another view simply has none
        scene.view_settings.look = "None"


def stand_all(coll, plants):
    """Stand every (kind, x, y, height); a tree's turn comes from where it stands, so it is the same whatever
    else is built."""
    for kind, x, y, height in plants:
        stand(coll, kind, x, y, height, turn=(x * .37 + y * .91) % math.tau if kind.startswith("tree") else 0.0)


def part(coll, name):
    """A new collection inside `coll`, to build one piece of the town in its own frame."""
    sub = bpy.data.collections.new(name)
    coll.children.link(sub)
    return sub


def frame(sub, coll, x, y, degrees):
    """Move everything built in `sub` by a turn of `degrees` about the origin, then to (x, y): its parentless
    objects hang under one empty."""
    holder = bpy.data.objects.new(sub.name + "_frame", None)
    holder.location, holder.rotation_euler.z = (x, y, 0.0), math.radians(degrees)
    coll.objects.link(holder)
    for obj in sub.objects:
        if obj.parent is None:
            obj.parent = holder
