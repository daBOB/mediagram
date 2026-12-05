"""The stream down the Lebensberg: resin water, falling sheets, foam, and the mist where a fall lands."""
import bmesh
import bpy

from mathutils import Vector

from lw_shader import Board, rgba


def water():
    """Resin water: clear and glossy over the pebble bed a centimetre below, a slow ripple on top."""
    s = Board("Water").set(Base_Color=rgba("#8fcfce"), Transmission_Weight=.92, IOR=1.33, Roughness=.02)
    s.bump(s.math("ADD", s.noise(7.0, 2.0), s.math("MULTIPLY", s.noise(23.0, 2.0), .4)), .22, .02)
    return s.mat


def fall():
    """Falling water: white streaks drawn out along the drop, on a sheet you can see the rock through."""
    s = Board("Waterfall").set(Roughness=.18, Subsurface_Weight=.5, Subsurface_Radius=(.4, .7, 1.0), Subsurface_Scale=.08)
    s.bsdf.subsurface_method = "BURLEY"  # a sheet has no inside to walk through
    streaks = s.step(s.noise(1.0, 5.0, s.scaled(s.uv, (9.0, .5, 1.0)), roughness=.65), .4, .68)
    s.link(s.mix("#a9d6ea", "#ffffff", streaks), "Base Color")
    s.feed(s.bsdf, Alpha=s.fade(.3, .97, streaks))
    return s.mat


def foam():
    s = Board("Foam").set(Base_Color=rgba("#f6fafc"), Roughness=.6, Subsurface_Weight=.8, Subsurface_Radius=(.6, .8, 1.0),
                          Subsurface_Scale=.03)
    s.bump(s.noise(60.0, 3.0), .6, .01)
    return s.mat


def _mist_material():
    """Spray: densest at the middle of its ball, torn by a noise, nothing at the rim."""
    s = Board("Mist")
    s.tree.nodes.remove(s.bsdf)  # spray has no surface
    reach = s.feed(s.node("ShaderNodeVectorMath", operation="LENGTH"), a=s.local).outputs["Value"]
    density = s.math("MULTIPLY", s.math("MULTIPLY", s.step(reach, 1.0, .2), s.noise(2.5, 4.0, s.local)), 1.1)
    cloud = s.feed(s.node("ShaderNodeVolumePrincipled"), Color=(1, 1, 1, 1), Density=density)
    s.tree.links.new(cloud.outputs["Volume"], s.out.inputs["Volume"])
    return s.mat


def mist(coll, falls):
    """A ball of spray at the foot of every fall. A fall is two sheets a few centimetres apart: they share a foot."""
    material, feet = _mist_material(), []
    for obj in falls:
        corners = [obj.matrix_world @ v.co for v in obj.data.vertices]
        low = min(c.z for c in corners)
        foot = [c for c in corners if c.z < low + .3]
        at = Vector((sum(c.x for c in foot) / len(foot), sum(c.y for c in foot) / len(foot), low + .3))
        if all((at - other).length > .2 for other in feet):
            feet.append(at)
    for i, at in enumerate(feet):
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=2, radius=1.0)
        mesh = bpy.data.meshes.new(f"FX_Mist_{i}")
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(material)
        obj = bpy.data.objects.new(mesh.name, mesh)
        obj.location, obj.scale = at, (1.1, 1.1, .7)
        coll.objects.link(obj)
    return len(feet)
