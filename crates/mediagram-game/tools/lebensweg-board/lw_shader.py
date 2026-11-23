"""Node-building shorthand for the Lebensberg board's materials, on top of the Kopfnuss stage builder's Shader.

A surface is handled as a layer: (colour, roughness, height). Layers are blended by a mask and wired into one
Principled BSDF at the end, so every blend (grass into snow, rock into moss) moves all three together.
"""
import os
import sys

import bpy

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "kopfnuss-arena"))
from kn_common import rgba  # noqa: E402,F401  re-exported for the material modules
from kn_materials import Shader  # noqa: E402

CACHE = os.path.expanduser("~/.cache/lebensweg-board")
ABC = {"a": 0, "b": 1, "c": 2}


class Board(Shader):
    def __init__(self, name):
        super().__init__(name)
        self.mat.name = "LW_" + name
        geometry = self.node("ShaderNodeNewGeometry")
        self.pos, self.normal = geometry.outputs["Position"], geometry.outputs["Normal"]
        coords = self.node("ShaderNodeTexCoord")
        self.uv, self.local = coords.outputs["UV"], coords.outputs["Object"]

    def feed(self, node, **inputs):
        """Set a node's inputs by name (a, b, c = first three): a socket is linked, anything else is the value."""
        for key, value in inputs.items():
            socket = node.inputs[ABC[key]] if key in ABC else node.inputs[key.replace("_", " ")]
            if isinstance(value, bpy.types.NodeSocket):
                self.tree.links.new(value, socket)
            else:
                socket.default_value = value
        return node

    def math(self, operation, a, b=0.0, clamp=False):
        return self.feed(self.node("ShaderNodeMath", operation=operation, use_clamp=clamp), a=a, b=b).outputs[0]

    def mix(self, a, b, factor, blend="MIX"):
        """Colour a towards b. Constants may be #rrggbb."""
        a, b = (rgba(v) if isinstance(v, str) else v for v in (a, b))
        node = self.node("ShaderNodeMix", data_type="RGBA", blend_type=blend)
        return self.feed(node, Factor=factor, A=a, B=b).outputs["Result"]

    def fade(self, a, b, factor):
        """Number a towards b."""
        return self.feed(self.node("ShaderNodeMix", data_type="FLOAT"), Factor=factor, A=a, B=b).outputs["Result"]

    def step(self, value, low, high):
        """0 below low, 1 above high, smooth between."""
        node = self.node("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP")
        return self.feed(node, Value=value, From_Min=low, From_Max=high).outputs["Result"]

    def axis(self, vector, name):
        return self.feed(self.node("ShaderNodeSeparateXYZ"), Vector=vector).outputs[name]

    def scaled(self, vector, scale):
        scale = (scale,) * 3 if isinstance(scale, (int, float)) else scale
        return self.feed(self.node("ShaderNodeMapping"), Vector=vector, Scale=scale).outputs["Vector"]

    def noise(self, scale, detail=3.0, vector=None, roughness=.5):
        node = self.node("ShaderNodeTexNoise")
        return self.feed(node, Vector=vector or self.pos, Scale=scale, Detail=detail, Roughness=roughness).outputs["Factor"]

    def cells(self, scale, vector=None):
        """Voronoi cells: (distance to the cell's point, a random colour per cell)."""
        node = self.feed(self.node("ShaderNodeTexVoronoi"), Vector=vector or self.pos, Scale=scale)
        return node.outputs["Distance"], node.outputs["Color"]

    def picture(self, asset, name, vector, boxed, data=False):
        node = self.node("ShaderNodeTexImage", projection="BOX" if boxed else "FLAT", projection_blend=.3)
        node.image = bpy.data.images.load(os.path.join(CACHE, f"{asset}_{name}.jpg"), check_existing=True)
        if data:
            node.image.colorspace_settings.name = "Non-Color"
        self.tree.links.new(vector, node.inputs["Vector"])
        return node.outputs["Color"]

    def tone(self, colour, saturation, value=1.0):
        return self.feed(self.node("ShaderNodeHueSaturation"), Saturation=saturation, Value=value, Color=colour).outputs["Color"]

    def footing(self):
        """Height of the ground this object stands on: `lw_base`, which the build writes on every object."""
        return self.node("ShaderNodeAttribute", attribute_type="OBJECT", attribute_name="lw_base").outputs[2]

    def scan(self, asset, vector, relief=False, boxed=True):
        """A Poly Haven scan as a layer. Its height is the displacement map where one was fetched, else the
        roughness map: box-projected scans have no tangents for a normal map, a height works from any side."""
        colour = self.picture(asset, "Diffuse", vector, boxed)
        rough = self.picture(asset, "Rough", vector, boxed, data=True)
        return colour, rough, self.picture(asset, "Displacement", vector, boxed, data=True) if relief else rough

    def blend(self, low, high, mask):
        return self.mix(low[0], high[0], mask), self.fade(low[1], high[1], mask), self.fade(low[2], high[2], mask)

    def facing_up(self, low, high):
        return self.step(self.axis(self.normal, "Z"), low, high)

    def finish(self, layer, relief=.5, distance=.02, normal=None):
        """Wire a layer into the BSDF; the height becomes a bump over `normal` (or the surface's own)."""
        colour, rough, height = layer
        self.link(colour, "Base Color")
        self.link(rough, "Roughness")
        bump = self.feed(self.node("ShaderNodeBump"), Strength=relief, Distance=distance, Height=height)
        if normal:
            self.tree.links.new(normal, bump.inputs["Normal"])
        self.link(bump.outputs["Normal"], "Normal")
        return self.mat
