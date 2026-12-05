"""The Grundstück town's materials: Poly Haven scans laid by the Builder's metre UVs, and a few procedural ones.

Every maker is memoised by its arguments, so two houses asking for the same plaster share one material.
"""
import functools
import os

import bpy

import kn_materials
from kn_common import rgba
from kn_materials import Shader

CACHE = os.path.expanduser("~/.cache/grundstueck-board")
kn_materials.CACHE = CACHE
memo = functools.lru_cache(maxsize=None)


def _socket(sockets, name):
    """A Mix node has one socket of each name per data type; only the current type's is enabled."""
    return next(s for s in sockets if s.name == name and s.enabled)


def _feed(s, node, index, value):
    if isinstance(value, bpy.types.NodeSocket):
        s.link(value, node.inputs[index])
    else:
        node.inputs[index].default_value = value


def _math(s, operation, a, b=0.0):
    node = s.node("ShaderNodeMath", operation=operation)
    _feed(s, node, 0, a)
    _feed(s, node, 1, b)
    return node.outputs[0]


def _times(s, colour, by):
    """A colour times a colour or a number."""
    node = s.node("ShaderNodeVectorMath", operation="MULTIPLY")
    s.link(colour, node.inputs[0])
    _feed(s, node, 1, by if isinstance(by, bpy.types.NodeSocket) else by[:3])
    return node.outputs["Vector"]


def _blend(s, a, b, factor):
    node = s.node("ShaderNodeMix", data_type="RGBA")
    for name, value in (("Factor", factor), ("A", a), ("B", b)):
        socket = _socket(node.inputs, name)
        if isinstance(value, bpy.types.NodeSocket):
            s.link(value, socket)
        else:
            socket.default_value = value
    return _socket(node.outputs, "Result")


def _picture(s, asset, name, vector, data=False):
    node = s.node("ShaderNodeTexImage")
    node.image = bpy.data.images.load(os.path.join(CACHE, f"{asset}_{name}.jpg"), check_existing=True)
    if data:
        node.image.colorspace_settings.name = "Non-Color"
    s.link(vector, node.inputs["Vector"])
    return node.outputs["Color"]


def _axis(s, vector, name):
    node = s.node("ShaderNodeSeparateXYZ")
    s.link(vector, node.inputs[0])
    return node.outputs[name]


@memo
def scan(asset, tile_m, tint=None, hsv=None, relief=.6, depth=.02, grime=False):
    """A scan one tile every `tile_m` metres. Large soft patches keep the tiling from showing from the air;
    `grime` darkens a wall towards the ground."""
    s = Shader(asset)
    uv = s.node("ShaderNodeTexCoord").outputs["UV"]
    mapping = s.node("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (1 / tile_m,) * 3
    s.link(uv, mapping.inputs["Vector"])
    vector = mapping.outputs["Vector"]
    colour = _picture(s, asset, "Diffuse", vector)
    if hsv:
        node = s.node("ShaderNodeHueSaturation")
        for key, value in zip(("Hue", "Saturation", "Value"), hsv):
            node.inputs[key].default_value = value
        s.link(colour, node.inputs["Color"])
        colour = node.outputs["Color"]
    shade = s.ranged(s.noise(.09, 2.0), .84, 1.1)
    if grime:
        shade = _math(s, "MULTIPLY", shade, s.ranged(_math(s, "MINIMUM", _axis(s, s.pos, "Z"), 1.0), .7, 1.0))
    colour = _times(s, colour, shade)
    s.link(_times(s, colour, rgba(tint)) if tint else colour, "Base Color")
    s.link(_picture(s, asset, "Rough", vector, data=True), "Roughness")
    s.bump(_picture(s, asset, "Displacement", vector, data=True), relief, depth)
    return s.mat


@memo
def grass(stripes=0.0, meadow=False):
    """Grass from the air: two muted greens in flecks and patches a few metres wide. A lawn is mown
    in stripes `stripes` deep; a `meadow` is paler and patchier, with drier stretches."""
    s = Shader("meadow" if meadow else "grass")
    s.set(Roughness=.85)
    low, high = ("#4b6529", "#8d9a4d") if meadow else ("#36552a", "#63823c")
    colour = _blend(s, rgba(low), rgba(high), s.noise(11.0, 6.0))
    if meadow:
        colour = _blend(s, colour, rgba("#8b8648"), s.ranged(s.noise(.5, 3.0), -.25, .6))
    shade = _math(s, "MULTIPLY", s.ranged(s.noise(.09, 2.0), .82, 1.1), s.ranged(s.noise(.4, 3.0), .8, 1.16))
    if stripes:
        u = _axis(s, s.node("ShaderNodeTexCoord").outputs["UV"], "X")
        band = _math(s, "GREATER_THAN", _math(s, "SINE", _math(s, "MULTIPLY", u, 5.2)), 0.0)
        shade = _math(s, "MULTIPLY", shade, s.ranged(band, 1 - stripes, 1 + stripes))
    s.link(_times(s, colour, shade), "Base Color")
    s.bump(s.noise(170.0, 2.0), .5, .03)
    return s.mat


@memo
def paint(colour, roughness=.5, metallic=0.0):
    """Painted wood or metal, with faint blotches so it is not one flat value."""
    s = Shader("paint_" + colour.lstrip("#"))
    s.set(Roughness=roughness, Metallic=metallic)
    base = s.node("ShaderNodeRGB")
    base.outputs[0].default_value = rgba(colour)
    s.link(_times(s, base.outputs[0], s.ranged(s.noise(3.0), .88, 1.06)), "Base Color")
    return s.mat


@memo
def glass():
    """A window from outside by day: it mirrors the sky, and the room behind it is dark."""
    s = Shader("glass")
    s.set(Roughness=.03, Coat_Weight=1.0, Coat_Roughness=.01)
    s.bsdf.inputs["Specular IOR Level"].default_value = 1.0
    s.set(Base_Color=rgba("#0b0f14"))
    return s.mat


@memo
def water():
    s = Shader("water")
    s.set(Base_Color=rgba("#27505a"), Roughness=.02, Coat_Weight=1.0)
    s.bump(s.noise(9.0, 2.0), .12, .02)
    return s.mat


@memo
def awning(a="#b8322a", b="#f2ead8", width_m=.34):
    """Striped cloth: the stripes run up the slope, across the Builder's level u."""
    s = Shader("awning")
    s.set(Roughness=.85)
    u = _axis(s, s.node("ShaderNodeTexCoord").outputs["UV"], "X")
    band = _math(s, "GREATER_THAN", _math(s, "SINE", _math(s, "MULTIPLY", u, 3.14159 / width_m)), 0.0)
    s.link(_blend(s, rgba(a), rgba(b), band), "Base Color")
    return s.mat


@memo
def foliage(kind="hedge"):
    """Clipped leaves or a flower bed: no scan, since a hedge is all small shadow and two greens."""
    s = Shader(kind)
    s.set(Roughness=.62)
    leaves = _blend(s, rgba("#1f4220"), rgba("#4f7d2c"), s.noise(26.0, 4.0))
    if kind == "flowers":
        cells = s.node("ShaderNodeTexVoronoi")
        cells.inputs["Scale"].default_value = 13.0
        s.link(s.pos, cells.inputs["Vector"])
        hue = s.node("ShaderNodeHueSaturation")
        hue.inputs["Color"].default_value = rgba("#d8324a")
        s.link(_math(s, "MULTIPLY", _axis(s, cells.outputs["Color"], "X"), .3), hue.inputs["Hue"])
        bloom = _math(s, "LESS_THAN", cells.outputs["Distance"], .3)
        leaves = _blend(s, leaves, hue.outputs["Color"], bloom)
    s.link(leaves, "Base Color")
    s.bump(s.noise(70.0, 3.0), .9, .05)
    return s.mat
