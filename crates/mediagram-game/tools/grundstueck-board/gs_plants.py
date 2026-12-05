"""Foliage for the Grundstück town: hedges, shrubs and broadleaf trees clad in thousands of small leaf faces
around a dark core, so light breaks up in them as it does in real leaves. Built with numpy: a town has
hundreds of thousands of leaves.

Trees and shrubs are made once each and registered with gs_scene, which places them as instances.
"""
import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix

import gs_materials as m
import gs_scene
from gs_mesh import Builder, turning
from kn_common import from_bmesh, place, rgba
from kn_materials import Shader

RNG = np.random.default_rng(7)
CORE = "#16260f"
TREES = {  # name: (trunk height, crown centre height, crown radii x, y, z, lobes)
    "tree_round": (2.2, 5.0, 3.4, 3.2, 3.2, 26), "tree_tall": (2.4, 6.4, 2.5, 2.4, 4.3, 22),
    "tree_wide": (2.0, 4.6, 4.6, 4.3, 3.0, 32), "shrub": (0.0, .75, .95, .9, .7, 5),
}


@m.memo
def leaf(dark="#22401b", light="#5f8f2d"):
    """Leaves: each face its own green, and some of the light goes through."""
    s = Shader("leaf")
    s.set(Roughness=.5)
    colour = m._blend(s, rgba(dark), rgba(light), s.node("ShaderNodeNewGeometry").outputs["Random Per Island"])
    own = s.node("ShaderNodeHueSaturation")                # every tree its own shade of green
    plant = s.node("ShaderNodeObjectInfo").outputs["Random"]
    s.link(s.ranged(plant, .47, .53), own.inputs["Hue"])
    s.link(s.ranged(plant, .75, 1.15), own.inputs["Value"])
    s.link(colour, own.inputs["Color"])
    colour = own.outputs["Color"]
    s.link(colour, "Base Color")
    through, mix = s.node("ShaderNodeBsdfTranslucent"), s.node("ShaderNodeMixShader")
    mix.inputs[0].default_value = .3
    s.link(colour, through.inputs["Color"])
    s.link(s.bsdf.outputs[0], mix.inputs[1])
    s.link(through.outputs[0], mix.inputs[2])
    s.link(mix.outputs[0], s.out.inputs["Surface"])
    return s.mat


def _leaves(name, centres, size, coll, rng=RNG):
    """One diamond-shaped leaf face at every centre, turned every which way."""
    n = len(centres)
    a = rng.normal(size=(n, 3))
    a /= np.linalg.norm(a, axis=1, keepdims=True)
    c = np.cross(a, rng.normal(size=(n, 3)))
    c /= np.linalg.norm(c, axis=1, keepdims=True)
    s = (size * rng.uniform(.7, 1.3, n))[:, None]
    verts = np.stack([centres - a * s, centres - c * s * .6, centres + a * s, centres + c * s * .6], axis=1)
    mesh = bpy.data.meshes.new(name)
    mesh.vertices.add(4 * n)
    mesh.loops.add(4 * n)
    mesh.polygons.add(n)
    mesh.vertices.foreach_set("co", verts.ravel())
    mesh.loops.foreach_set("vertex_index", np.arange(4 * n, dtype=np.int32))
    mesh.polygons.foreach_set("loop_start", np.arange(0, 4 * n, 4, dtype=np.int32))
    mesh.update()
    return place(name, mesh, leaf(), coll)


def hedges(coll, boxes, density=170, size=.085):
    """Clipped hedges: boxes (x0, y0, x1, y1, height) of dark core, clad in leaves on the top and the sides. The
    leaves' randomness comes from the boxes themselves, so the same hedges grow the same whatever else is built."""
    core, centres = Builder("hedge_cores"), []
    rng = np.random.default_rng(int(abs(np.asarray(boxes, float)).sum() * 1000) % 2 ** 32)
    for x0, y0, x1, y1, h in boxes:
        core.box((x0 + .05, y0 + .05, 0), (x1 - .05, y1 - .05, h - .05), m.paint(CORE, .9))
        w, d = x1 - x0, y1 - y0
        for area, lo, span in ((w * d, (x0, y0, h), (w, d, 0)), (w * h, (x0, y0, 0), (w, 0, h)), (w * h, (x0, y1, 0), (w, 0, h)),
                               (d * h, (x0, y0, 0), (0, d, h)), (d * h, (x1, y0, 0), (0, d, h))):
            count = int(area * density)
            centres.append(np.array(lo) + rng.uniform(0, 1, (count, 3)) * np.array(span) + rng.normal(0, .03, (count, 3)))
    core.object(coll)
    return _leaves("hedge_leaves", np.concatenate(centres), size, coll, rng)


def _plant(name, trunk, centre, rx, ry, rz, lobes, count, size):
    """A tree or shrub in a collection of its own: a trunk, and a crown of lobes scattered through an egg-shaped
    envelope, each a dark core with leaves in its shell, so the outline is ragged like a real crown's."""
    lib = bpy.data.collections.new("LIB_" + name)
    if trunk:
        turning(name + "_trunk", [(.34, 0), (.24, trunk * .5), (.18, centre)], m.paint("#4a3a2c", .9), lib, segments=10)
    out = RNG.normal(size=(lobes, 3))
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    radii = np.array((rx, ry, rz))
    at = np.array((0, 0, centre)) + out * radii * RNG.uniform(.25, .9, (lobes, 1))
    at[0] = (0, 0, centre)                                  # one lobe in the middle, so the crown has no hole
    size_of = min(radii) * RNG.uniform(.26, .5, lobes)
    bm = bmesh.new()
    for (x, y, z), r in zip(at, size_of):
        bmesh.ops.create_icosphere(bm, subdivisions=2, radius=r * .78, matrix=Matrix.Translation((x, y, z)))
    place(name + "_core", from_bmesh(name + "_core", bm), m.paint(CORE, .9), lib)
    pick = RNG.choice(lobes, count, p=size_of ** 2 / (size_of ** 2).sum())
    way = RNG.normal(size=(count, 3))
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    centres = at[pick] + way * (size_of[pick] * RNG.uniform(.74, 1.08, count))[:, None]
    _leaves(name + "_leaves", centres, size, lib)
    gs_scene._library[name] = (lib, float(centres[:, 2].max()))


def grow():
    """Make every tree and shrub kind, ready for gs_scene.stand(coll, name, x, y, height)."""
    for name, (trunk, centre, rx, ry, rz, lobes) in TREES.items():
        shrub = name == "shrub"
        _plant(name, trunk, centre, rx, ry, rz, lobes, 900 if shrub else 26000, .08 if shrub else .13)
