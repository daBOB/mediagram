"""Light, cameras and render settings for the Lebensberg: a diorama on a table, photographed close with a soft sun.

Places come from the prototype (y up); `up` turns them into Blender's (z up).
"""
import math
import os

import bpy
from mathutils import Vector

from lw_shader import CACHE, rgba

SKY = "kloofendal_48d_partly_cloudy_puresky_hdri.hdr"


def up(point):
    x, y, z = point
    return Vector((x, -z, y))


def world(scene):
    """The scanned sky lights and mirrors; the camera sees a soft room backdrop, as behind a model on a table.
    The sky's own sun is clipped off: the lamp below is the only sun, so there is one set of shadows."""
    w = bpy.data.worlds.new("LW_World")
    w.use_nodes = True
    nodes, link = w.node_tree.nodes, w.node_tree.links.new
    nodes.clear()
    sky = nodes.new("ShaderNodeTexEnvironment")
    sky.image = bpy.data.images.load(os.path.join(CACHE, SKY), check_existing=True)
    clip = nodes.new("ShaderNodeVectorMath")
    clip.operation = "MINIMUM"
    clip.inputs[1].default_value = (5, 5, 5)
    link(sky.outputs["Color"], clip.inputs[0])
    light = nodes.new("ShaderNodeBackground")
    light.inputs["Strength"].default_value = .8
    link(clip.outputs["Vector"], light.inputs["Color"])
    # backdrop: warm grey at eye level, darker overhead
    tilt = nodes.new("ShaderNodeSeparateXYZ")
    link(nodes.new("ShaderNodeTexCoord").outputs["Generated"], tilt.inputs[0])
    rise = nodes.new("ShaderNodeMapRange")
    rise.inputs["From Min"].default_value, rise.inputs["From Max"].default_value = -.05, .6
    link(tilt.outputs["Z"], rise.inputs["Value"])
    wall = nodes.new("ShaderNodeMix")
    wall.data_type = "RGBA"
    wall.inputs["A"].default_value, wall.inputs["B"].default_value = rgba("#b9aea2"), rgba("#6b5f55")
    link(rise.outputs["Result"], wall.inputs["Factor"])
    backdrop = nodes.new("ShaderNodeBackground")
    link(wall.outputs["Result"], backdrop.inputs["Color"])
    seen = nodes.new("ShaderNodeMixShader")
    link(nodes.new("ShaderNodeLightPath").outputs["Is Camera Ray"], seen.inputs[0])
    link(light.outputs["Background"], seen.inputs[1])
    link(backdrop.outputs["Background"], seen.inputs[2])
    link(seen.outputs["Shader"], nodes.new("ShaderNodeOutputWorld").inputs["Surface"])
    scene.world = w


def sun(coll, towards):
    """The one sun, from where the prototype has it. A wide disc: shadows with soft edges read as a small model."""
    data = bpy.data.lights.new("LGT_Sun", "SUN")
    data.energy, data.color, data.angle = 5.5, (1.0, .93, .82), math.radians(2.0)
    obj = bpy.data.objects.new("LGT_Sun", data)
    obj.rotation_euler = (-up(towards)).to_track_quat("-Z", "Y").to_euler()
    coll.objects.link(obj)


def camera(coll, name, shot, fov):
    """A shot's camera, focused on its target with a wide-open lens: the shallow focus of a close-up of a model."""
    data = bpy.data.cameras.new("CAM_" + name)
    data.sensor_fit, data.angle_y, data.clip_end = "VERTICAL", math.radians(fov), 600
    eye, at = up(shot["eye"]), up(shot["at"])
    data.dof.use_dof, data.dof.focus_distance = True, (at - eye).length
    data.dof.aperture_fstop = (at - eye).length / 90  # the same share of the frame stays sharp from near or far
    obj = bpy.data.objects.new(data.name, data)
    obj.location = eye
    obj.rotation_euler = (at - eye).to_track_quat("-Z", "Y").to_euler()
    coll.objects.link(obj)
    return obj


def render_settings(scene, size, samples):
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples, scene.cycles.use_adaptive_sampling, scene.cycles.adaptive_threshold = samples, True, .02
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces, scene.cycles.transparent_max_bounces, scene.cycles.volume_bounces = 6, 16, 1
    scene.cycles.caustics_reflective = scene.cycles.caustics_refractive = False
    scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = 1920, 1080, size
    scene.render.image_settings.file_format = "PNG"
    # Khronos PBR Neutral keeps a paint's own colour (it is what three.js calls NeutralToneMapping): a board game's
    # field colours and autumn trees stay as bright as designed. AgX greyed them.
    scene.view_settings.view_transform, scene.view_settings.exposure = "Khronos PBR Neutral", -.35
