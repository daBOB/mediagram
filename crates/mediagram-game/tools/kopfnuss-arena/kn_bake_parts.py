"""What a baked set is made of besides its one joined mesh: the picture's material, the prop that moves on the
world's beat (cut out of the joined mesh, so it keeps its place on the atlas), and the pieces the TV draws itself."""
import bmesh
import bpy


def baked_material(name, path):
    """The baked picture as the surface's own light. glTF carries it as an emissive map on a black material;
    the TV shows that map as it is, untouched by its lights."""
    mat = bpy.data.materials.new("KN_Baked_" + name)
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    nodes.clear()
    out, glow, tex = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeEmission"), nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(path, check_existing=False)
    links.new(tex.outputs["Color"], glow.inputs["Color"])
    links.new(glow.outputs["Emission"], out.inputs["Surface"])
    mat.use_backface_culling = False  # drapes and the sky are seen from either side
    return mat


def pose_beats(sources, scene):
    """Put the set's moving prop into the pose it is baked in (at rest; at its `bake_scale` if it rests shrunk
    away) and take its action off it. Returns {name: (rest pose, action, slot, world matrix while baked)}."""
    scene.frame_set(1)
    held = {}
    for src in (s for s in sources if s.get("beat")):
        data = src.animation_data
        held[src.name] = [(src.location.copy(), src.rotation_euler.copy(), src.scale.copy()), data.action, data.action_slot]
        data.action = None
        if "bake_scale" in src:
            src.scale = (src["bake_scale"],) * 3
    scene.view_layers[0].update()
    for src in (s for s in sources if s.name in held):
        held[src.name].append(src.matrix_world.copy())
    if len(held) > 1:
        raise RuntimeError(f"a set has one moving prop, this one has {sorted(held)}")
    return held


def split_beat(joined, held, coll, set_name):
    """Cut the moving prop's faces out of the baked mesh into an object of their own, standing in its rest pose
    with its action: the engine plays that action as the world's beat."""
    mesh = joined.data
    if held:
        (rest, action, slot, world), = held.values()
        rest_of_set, prop_faces = bmesh.new(), bmesh.new()
        for bm, keep in ((rest_of_set, 0), (prop_faces, 1)):
            bm.from_mesh(mesh)
            layer = bm.faces.layers.int["beat"]
            bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] != keep], context="FACES")
        rest_of_set.to_mesh(mesh)
        prop_mesh = bpy.data.meshes.new("SM_Beat_" + set_name)
        prop_faces.to_mesh(prop_mesh)
        rest_of_set.free()
        prop_faces.free()
        prop_mesh.transform(world.inverted())  # back into the prop's own space
        prop_mesh.materials.append(mesh.materials[0])
        prop = bpy.data.objects.new("SM_Beat_" + set_name, prop_mesh)
        prop.parent = joined.parent
        prop.location, prop.rotation_euler, prop.scale = rest
        coll.objects.link(prop)
        prop.animation_data_create().action = action
        prop.animation_data.action_slot = slot
        prop_mesh.attributes.remove(prop_mesh.attributes["beat"])
    mesh.attributes.remove(mesh.attributes["beat"])


def release_fx(geo, fxc):
    """Set pieces the TV draws itself (glass, which must be seen through) leave the source pieces for the
    effects, without the material they were rendered with."""
    for obj in [o for o in geo.all_objects if o.type == "MESH" and o.get("fx")]:
        geo.objects.unlink(obj)
        fxc.objects.link(obj)
        obj.data.materials.clear()
