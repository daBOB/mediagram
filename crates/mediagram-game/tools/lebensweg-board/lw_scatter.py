"""Static grass and wild flowers on the turf: a geometry-nodes scatter, the way flock tufts are strewn on a model.

Tufts stand only on turf that faces up and lies open to the sky: off the road and the water, not under the
mountain's shell, a building, a rock or a car (tree crowns do not count), below the snow, and in patches. Each
takes the colour of the life stage it stands in: the scatter hands the turf's vertex colour on to its instances.
"""
import math
import random

import bpy

from lw_shader import Board, rgba

PETALS = ("#ffffff", "#ffe36b", "#f29ac0", "#b58cf0", "#ff7a5c")
SNOW_CUT = .3  # tufts stop this far below the snow line; below that, grass stands through the first drifts


def _tuft_material():
    """Blades in the stage colour, paler towards the tip."""
    s = Board("Tuft").set(Roughness=.65)
    stage = s.node("ShaderNodeAttribute", attribute_type="INSTANCER", attribute_name="Color").outputs["Color"]
    tip = s.step(s.axis(s.local, "Z"), .0, .09)
    s.link(s.mix(stage, s.mix("#465c26", "#93aa58", tip), 1.0, "MULTIPLY"), "Base Color")
    return s.mat


def _petal_material():
    """One of five petal colours per flower, picked by the instance's random number."""
    s = Board("Petal").set(Roughness=.5)
    pick = s.node("ShaderNodeValToRGB")
    pick.color_ramp.interpolation = "CONSTANT"
    while len(pick.color_ramp.elements) < len(PETALS):
        pick.color_ramp.elements.new(.5)
    for i, (stop, colour) in enumerate(zip(pick.color_ramp.elements, PETALS)):
        stop.position, stop.color = i / len(PETALS), rgba(colour)
    s.feed(pick, Factor=s.node("ShaderNodeObjectInfo").outputs["Random"])
    s.link(pick.outputs["Color"], "Base Color")
    return s.mat


def _tuft(name, blades, bloom, seed):
    """A clump of tapering, outward-bending blades; with `bloom`, a blossom on every third."""
    rnd, verts, faces, slots = random.Random(seed), [], [], []
    for i in range(blades):
        turn = math.tau * (i + rnd.random() * .6) / blades
        out = (math.cos(turn), math.sin(turn))
        lean, tall, wide, root = rnd.uniform(.15, .55), rnd.uniform(.05, .11), rnd.uniform(.006, .011), rnd.uniform(0, .012)
        base = len(verts)
        for step in range(3):
            t = step / 3
            reach, half = root + lean * tall * 1.6 * t * t, wide * (1 - t * .7)
            verts += [(out[0] * reach + out[1] * half, out[1] * reach - out[0] * half, tall * t),
                      (out[0] * reach - out[1] * half, out[1] * reach + out[0] * half, tall * t)]
        tip = (out[0] * (root + lean * tall * 1.6), out[1] * (root + lean * tall * 1.6), tall)
        verts.append(tip)
        faces += [(base, base + 1, base + 3, base + 2), (base + 2, base + 3, base + 5, base + 4), (base + 4, base + 5, base + 6)]
        slots += [0, 0, 0]
        if bloom and i % 3 == 0:
            r, top = .013, len(verts)
            verts += [(tip[0] + dx, tip[1] + dy, tip[2] + dz) for dx, dy, dz in
                      ((r, 0, 0), (0, r, 0), (-r, 0, 0), (0, -r, 0), (0, 0, r * .7), (0, 0, -r * .7))]
            for k in range(4):
                faces += [(top + k, top + (k + 1) % 4, top + 4), (top + (k + 1) % 4, top + k, top + 5)]
                slots += [1, 1]
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.polygons.foreach_set("material_index", slots)
    return bpy.data.objects.new(name, mesh)  # not linked into the scene: it exists only as the scatter's instance


def _tree(turf, paths, mountain, standing, grass, flower, snow_line):
    tree = bpy.data.node_groups.new("LW_Scatter", "GeometryNodeTree")
    tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    link = tree.links.new

    def node(kind, links=(), **values):
        """A node; `links` are (output socket, input name or index); `values` are properties or input values."""
        n = tree.nodes.new(kind)
        for key, value in values.items():
            if hasattr(n, key):
                setattr(n, key, value)
            else:
                n.inputs[key.replace("_", " ")].default_value = value
        for out, name in links:
            link(out, n.inputs[name])
        return n

    def both(a, b):
        return node("FunctionNodeBooleanMath", [(a, 0), (b, 1)], operation="AND").outputs[0]

    def chance(kind, seed, **values):
        return node("FunctionNodeRandomValue", data_type=kind, Seed=seed, **values).outputs["Value"]

    source = node("NodeGroupInput").outputs[0]
    on_turf = node("GeometryNodeMaterialSelection", Material=turf).outputs[0]
    strewn = node("GeometryNodeDistributePointsOnFaces", [(source, "Mesh"), (on_turf, "Selection")], Density=75.0)
    points = strewn.outputs["Points"]

    def gathered(coll):
        instances = node("GeometryNodeCollectionInfo", transform_space="RELATIVE", Collection=coll).outputs[0]
        return node("GeometryNodeRealizeInstances", [(instances, 0)]).outputs[0]

    def open_above(target):
        """No face of `target` anywhere over the point."""
        ray = node("GeometryNodeRaycast", [(target, "Target Geometry"), (lifted, "Source Position")], Ray_Direction=(0, 0, 1),
                   Ray_Length=30.0)
        return node("FunctionNodeBooleanMath", [(ray.outputs["Is Hit"], 0)], operation="NOT").outputs[0]

    position = node("GeometryNodeInputPosition").outputs[0]
    lifted = node("ShaderNodeVectorMath", [(position, 0)], operation="ADD").outputs["Vector"]
    lifted.node.inputs[1].default_value = (0, 0, .01)
    gap = node("GeometryNodeProximity", [(gathered(paths), "Geometry")], target_element="FACES").outputs["Distance"]
    clear = node("FunctionNodeCompare", [(gap, "A")], operation="GREATER_THAN", B=.08).outputs[0]
    upward = node("ShaderNodeSeparateXYZ", [(strewn.outputs["Normal"], 0)]).outputs["Z"]
    clear = both(clear, node("FunctionNodeCompare", [(upward, "A")], operation="GREATER_THAN", B=.5).outputs[0])
    # the mountain's own tree tests against its own mesh: a modifier cannot read the object it sits on
    shell = node("GeometryNodeObjectInfo", transform_space="RELATIVE", Object=mountain).outputs["Geometry"] if mountain else source
    clear = both(clear, both(open_above(shell), open_above(gathered(standing))))
    height = node("ShaderNodeSeparateXYZ", [(position, 0)]).outputs["Z"]
    green = node("FunctionNodeCompare", [(height, "A")], operation="LESS_THAN", B=snow_line - SNOW_CUT).outputs[0]
    patch = node("FunctionNodeCompare", [(node("ShaderNodeTexNoise", Scale=1.3).outputs["Factor"], "A")],
                 operation="GREATER_THAN", B=.42).outputs[0]
    grows = both(both(clear, green), patch)
    blooms = chance("BOOLEAN", 7, Probability=.1)
    wilds = node("FunctionNodeBooleanMath", [(blooms, 0)], operation="NOT").outputs[0]
    spin = node("ShaderNodeCombineXYZ", [(chance("FLOAT", 3, Max=math.tau), "Z")]).outputs[0]
    size = chance("FLOAT", 5, Min=.55, Max=1.35)
    joined = node("GeometryNodeJoinGeometry", [(source, 0)])
    for obj, chosen in ((grass, both(grows, wilds)), (flower, both(grows, blooms))):
        one = node("GeometryNodeObjectInfo", Object=obj, As_Instance=True).outputs["Geometry"]
        placed = node("GeometryNodeInstanceOnPoints", [(points, "Points"), (chosen, "Selection"), (one, "Instance"),
                                                       (spin, "Rotation"), (size, "Scale")])
        link(placed.outputs[0], joined.inputs[0])
    link(joined.outputs[0], node("NodeGroupOutput").inputs[0])
    return tree


def strew(grounds, turf, paths, standing, snow_line):
    """Put the scatter on every ground object (they must carry the `Color` attribute the tufts are tinted by).
    `grounds[0]` is the mountain; `paths` and `standing` are collections of what tufts keep off and out from under."""
    blade, petal = _tuft_material(), _petal_material()
    grass, flower = _tuft("FX_Tuft", 9, False, 1), _tuft("FX_FlowerTuft", 7, True, 2)
    for obj in (grass, flower):
        obj.data.materials.append(blade)
        obj.data.materials.append(petal)
    for obj in grounds:
        shell = None if obj is grounds[0] else grounds[0]
        obj.modifiers.new("LW_Scatter", "NODES").node_group = _tree(turf, paths, shell, standing, grass, flower, snow_line)
