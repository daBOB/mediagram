"""Pieces of a set that move: a world's one short move when the round's next item comes (its beat), and the
making of one piece out of several so that it moves as one."""
import bmesh
import bpy
from mathutils import Matrix, Vector

from kn_common import place

FPS = 30  # the scene's frame rate, so a beat's seconds export as seconds


def beat(set_name, obj, path, keys, bake=None, **more):
    """Key the beat of the set `set_name` on one piece: `keys` are (seconds, value[, "CONSTANT"]) on the property
    `path`, further properties follow as keywords (scale=[...]). Every track ends on its first value, so the move
    can play again and again. A key marked CONSTANT holds until the next one. A piece that must be somewhere else
    unseen shrinks to nothing first: the export samples every frame, so a bare jump would show for a frame.
    `bake` names the scale the piece is baked at when it rests shrunk away. The piece is baked apart from the
    rest of its set, so it can move."""
    edit = bpy.context.preferences.edit
    was = edit.keyframe_new_interpolation_type
    tracks = {path: keys, **more}
    try:
        for prop, track in tracks.items():
            for key in track:
                edit.keyframe_new_interpolation_type = key[2] if len(key) > 2 else "BEZIER"
                setattr(obj, prop, key[1])
                obj.keyframe_insert(prop, frame=1 + round(key[0] * FPS))
    finally:
        edit.keyframe_new_interpolation_type = was
    obj.animation_data.action.name = "Beat_" + set_name
    for prop, track in tracks.items():
        setattr(obj, prop, track[0][1])
    obj["beat"] = True
    if bake is not None:
        obj["bake_scale"] = bake
    return obj


def merge(name, parts, coll, parent=None, origin=(0, 0, 0)):
    """Pieces made one mesh, so a beat moves them as one, with its origin (the pivot) at `origin` in the parent's
    space. Parts are taken without their modifiers: build them unbevelled."""
    bm, materials = bmesh.new(), []
    for part in parts:
        matrix, up = part.matrix_basis.copy(), part.parent
        while up and up != parent:
            matrix, up = up.matrix_basis @ matrix, up.parent
        mesh = part.data.copy()
        mesh.transform(Matrix.Translation(-Vector(origin)) @ matrix)
        slots = []
        for mat in mesh.materials:
            if mat not in materials:
                materials.append(mat)
            slots.append(materials.index(mat))
        before = len(bm.faces)
        bm.from_mesh(mesh)
        bm.faces.ensure_lookup_table()
        for face in bm.faces[before:]:
            face.material_index = slots[face.material_index] if slots else 0
        bpy.data.meshes.remove(mesh)
        data = part.data
        bpy.data.objects.remove(part)
        if not data.users:
            bpy.data.meshes.remove(data)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for mat in materials:
        mesh.materials.append(mat)
    return place(name, mesh, None, coll, parent, origin)
