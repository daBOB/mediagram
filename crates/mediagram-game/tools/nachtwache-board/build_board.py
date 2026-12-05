"""Builds, QAs, renders, and Cycles-bakes Nachtwache's 3D circular 86-stone board in Blender 5.3:
- Spuknacht (12+ · Teenager Gothic Crypt)
- Blutnacht (18+ · Adult H.R. Giger Biomechanical Horror)

Usage:
  blender -b --python-exit-code 1 --python build_board.py -- --edition both --samples 64 --size 65 --bake

Baked runtime GLB structure (matching Spieltisch's Grand Allee & Kopfnuss pipeline):
  - `board_ground`    (2048x2048 WebP unlit Cycles lightmap: slabs, blood/fissure pool, 86 stones, emblems)
  - `board_arch`      (2048x2048 WebP unlit Cycles lightmap: 6 shrines, central gate, ribs/tracery, outer rim)
  - `portal_floor`    (separate named mesh at center well so Three.js can animate/overlay Der Nachtwächter)
  - `black_key_prop`  (separate named mesh on tile 40 so Three.js can hide/animate it when claimed)
"""

import argparse
import json
import math
import os
import sys
import pathlib

import bpy
import bmesh
from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import board_data  # noqa: E402
import giger_geo   # noqa: E402
import nw_materials  # noqa: E402
import qa_board    # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[4]
OUT_DIR = ROOT / "plans/261122-2350-nachtwache/concept/boards"
REPORT_DIR = ROOT / "plans/261122-2350-nachtwache/reports"

PASSES = {"EMIT", "DIRECT", "INDIRECT", "DIFFUSE", "GLOSSY", "TRANSMISSION"}


def setup_collection(name: str):
    c = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(c)
    return c


def _select(objs, active):
    for o in bpy.context.view_layer.objects:
        o.select_set(False)
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = active


def _join_and_unwrap(name: str, sources: list, eyes: list[Vector], depsgraph):
    """Joins source meshes into one world-space mesh, shrinking camera-away faces before UV pack
    so almost 100% of the atlas resolution serves faces visible to the TV camera."""
    bm = bmesh.new()
    materials = []
    for src in sorted(sources, key=lambda o: o.name):
        ev = src.evaluated_get(depsgraph)
        me = bpy.data.meshes.new_from_object(ev, preserve_all_data_layers=True, depsgraph=depsgraph)
        me.transform(ev.matrix_world)
        slots = []
        for mat in me.materials:
            if mat not in materials:
                materials.append(mat)
            slots.append(materials.index(mat))
        sub = bmesh.new()
        sub.from_mesh(me)
        true_layer = sub.verts.layers.float_vector.new("true_position")
        for f in sub.faces:
            f.material_index = slots[f.material_index] if slots else 0
        for v in sub.verts:
            v[true_layer] = v.co.copy()
        # Shrink downward/back-facing polygons so they consume minimal UV area
        away = [f for f in sub.faces if all((eye - f.calc_center_median()).dot(f.normal) <= 0.0 for eye in eyes)]
        if away and len(away) < len(sub.faces):
            split = bmesh.ops.split(sub, geom=away)["geom"]
            unseen = {v for elem in split if isinstance(elem, bmesh.types.BMFace) for v in elem.verts}
            cen = sum((v.co for v in sub.verts), Vector()) / max(1, len(sub.verts))
            for v in unseen:
                v.co = cen + (v.co - cen) * 0.12
        sub.to_mesh(me)
        sub.free()
        bm.from_mesh(me)
        bpy.data.meshes.remove(me)

    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for mat in materials:
        mesh.materials.append(mat)
    while mesh.uv_layers:
        mesh.uv_layers.remove(mesh.uv_layers[0])
    mesh.uv_layers.new(name="Atlas")

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    _select([obj], obj)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.0, scale_to_bounds=False)
    bpy.ops.uv.pack_islands(rotate=True, margin=0.003, shape_method="AABB")
    bpy.ops.object.mode_set(mode="OBJECT")

    # Restore exact world vertex positions after UV pack
    true_attr = mesh.attributes["true_position"]
    co = [0.0] * (len(mesh.vertices) * 3)
    true_attr.data.foreach_get("vector", co)
    mesh.vertices.foreach_set("co", co)
    mesh.attributes.remove(true_attr)
    mesh.update()
    return obj


def _unlit_mat(name: str, img_path: pathlib.Path):
    """Unlit glTF material (`KHR_materials_unlit`) carrying the Cycles-baked sRGB atlas."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bg = nt.nodes.new("ShaderNodeBackground")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(img_path), check_existing=False)
    nt.links.new(tex.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])
    return mat


def _bake_group(scene, obj, hide_sources: list, img_path: pathlib.Path, res: int, samples: int):
    img = bpy.data.images.new(obj.name + "_bake", res, res, alpha=False, float_buffer=True)
    added = []
    for mat in obj.data.materials:
        if mat is None:
            continue
        node = mat.node_tree.nodes.new("ShaderNodeTexImage")
        node.image = img
        mat.node_tree.nodes.active = node
        added.append((mat, node))

    for src in hide_sources:
        src.hide_render = True
    try:
        scene.cycles.samples = samples
        scene.render.bake.view_from = "ACTIVE_CAMERA"
        scene.render.bake.margin = max(4, res // 256)
        scene.render.bake.use_clear = True
        _select([obj], obj)
        res_op = bpy.ops.object.bake(type="COMBINED", pass_filter=PASSES)
        if res_op != {"FINISHED"}:
            raise RuntimeError(f"Bake failed for {obj.name}: {res_op}")
        scene.render.image_settings.file_format = "PNG"
        scene.render.image_settings.color_mode = "RGB"
        scene.render.image_settings.color_depth = "8"
        img.save_render(str(img_path), scene=scene)
    finally:
        for src in hide_sources:
            src.hide_render = False
        for mat, node in added:
            mat.node_tree.nodes.remove(node)
        bpy.data.images.remove(img)

    obj.data.materials.clear()
    obj.data.materials.append(_unlit_mat("MAT_Baked_" + obj.name, img_path))
    obj.data.polygons.foreach_set("material_index", [0] * len(obj.data.polygons))
    obj.data.update()


def build_edition(edition: str, samples: int, size: int, shots: list[str], do_bake: bool, bake_res: int, bake_samples: int):
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    REPORT_DIR.mkdir(parents=True, exist_ok=True)

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    col_geo = setup_collection("COL_Board_Geo")
    col_lights = setup_collection("COL_Board_Lights")
    col_cams = setup_collection("COL_Board_Cameras")

    pal = nw_materials.make_palette(edition)
    board_r = 10.0
    base_z = 0.20

    # 1. Dark tabletop surface under the board (not exported into runtime GLB)
    bm_tbl = bmesh.new()
    bmesh.ops.create_grid(bm_tbl, x_segments=4, y_segments=4, size=34.0, matrix=Matrix.Translation((0, 0, -0.02)))
    giger_geo._new_mesh_obj(col_geo, "ENV_Table", bm_tbl, mat=pal["table"])

    # 2. Circular recessed under-slab (dark fissure / glossy arterial blood pool in adult edition; 5mm below sector base!)
    bm_pool = bmesh.new()
    bmesh.ops.create_cone(bm_pool, cap_ends=True, segments=64, radius1=10.32, radius2=10.32, depth=0.194,
                          matrix=Matrix.Translation((0, 0, 0.097)))
    giger_geo._new_mesh_obj(col_geo, "BOARD_FissurePool", bm_pool, mat=pal["fissure"], smooth=True)

    # 3. Six curved realm sector wedges + rich mid-sector masonry/tracery/ribs
    for s in range(6):
        a0 = math.radians(-120.0 + s * 60.0)
        a1 = math.radians(-60.0 + s * 60.0)
        # Outer realm band (where the 8 colored realm stones sit)
        giger_geo.make_sector_wedge(col_geo, f"SECTOR_Outer_{s}", a0, a1, 7.62, 9.96, base_z, 0.16, pal["realm_wedge"][s], segs=12)
        # Mid-ring masonry + Gothic tracery (teen) or Giger spine & ribcage (adult)
        giger_geo.make_sector_masonry(col_geo, s, a0, a1, 4.18, 7.42, base_z, 0.13, pal["realm_wedge"][s], pal, edition)
        # Inner sanctuary apron (starts outside Gate Well Rim at r=2.04 -> zero overlap!)
        giger_geo.make_sector_wedge(col_geo, f"SECTOR_Inner_{s}", a0, a1, 2.04, 4.02, base_z, 0.14, pal["base_slab"], segs=8)

    # 4. All 86 playable stepping stones (exact 1:1 coordinates from board.rs!)
    tiles = board_data.build_tiles(board_radius=board_r)
    for t in tiles:
        tid = t["id"]
        kind = t["kind"]
        realm = t["realm"]
        zone = t["zone"]

        if kind == "gate_threshold":
            giger_geo.make_gate_threshold_stone(col_geo, t, base_z + 0.145, pal, edition)
            continue

        if kind == "black_key":
            mat = pal["black_key_stone"]
            rad, h = 0.54, 0.24
        elif realm is not None:
            mat = pal["realm_stone"][realm]
            rad = 0.56 if kind == "gravestone" else 0.48
            h = 0.24 if kind == "gravestone" else 0.20
        elif zone == "inner":
            mat = pal["inner_ring_stone"]
            rad, h = 0.43, 0.19
        else:
            mat = pal["neutral_stone"]
            rad, h = 0.40, 0.18

        stone_z = base_z + (0.162 if zone == "outer" else 0.142)
        giger_geo.make_flagstone(
            col_geo,
            f"TILE_{tid:02d}_{kind}",
            t["x"], t["y"], stone_z,
            radius=rad, height=h,
            seed=1000 + tid * 37,
            mat=mat,
            rot_z=-t["angle"],
            giger=(edition == "adult"),
            inner_ring=(zone == "inner"),
        )

        # Subtle inward chevron rune on all 18 one-way spoke stones
        if zone.startswith("spoke"):
            giger_geo.add_spoke_chevron(col_geo, t, stone_z + h, pal)

        # Special 3D emblems & per-realm shrines
        if kind not in ("blank", "gravestone"):
            giger_geo.add_tile_emblem(col_geo, t, stone_z + h, pal, edition)
        if kind == "gravestone":
            giger_geo.make_gravestone_shrine(col_geo, t, base_z + 0.12, pal, edition)

    # 5. Hero Central Gate + Perimeter Rim
    giger_geo.make_central_gate(col_geo, base_z + 0.10, pal, edition)

    # 6. Moody World & Dramatic Lighting
    world = bpy.data.worlds.new(f"NW_World_{edition}")
    if not world.node_tree:
        world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if edition == "adult":
        bg.inputs["Color"].default_value = (0.010, 0.012, 0.020, 1.0)
        bg.inputs["Strength"].default_value = 0.52
    else:
        bg.inputs["Color"].default_value = (0.014, 0.020, 0.036, 1.0)
        bg.inputs["Strength"].default_value = 0.68
    scene.world = world

    # Cold silvery-blue moonlight key light (raking angle so reliefs & carvings pop!)
    sun_d = bpy.data.lights.new("LGT_MoonKey", "AREA")
    sun_d.shape = "DISK"
    sun_d.size = 6.0
    sun_d.energy = 14500 if edition == "adult" else 14800
    sun_d.color = (0.68, 0.80, 1.0) if edition == "adult" else (0.72, 0.84, 1.0)
    sun = bpy.data.objects.new("LGT_MoonKey", sun_d)
    sun.location = (-12.5, -14.5, 15.5)
    sun.rotation_euler = (Vector((0, 0, 0)) - sun.location).to_track_quat("-Z", "Y").to_euler()
    col_lights.objects.link(sun)

    # Warm crimson/amber rim fill from opposite side
    rim_d = bpy.data.lights.new("LGT_RimFill", "AREA")
    rim_d.shape = "DISK"
    rim_d.size = 5.0
    rim_d.energy = 7800 if edition == "adult" else 5600
    rim_d.color = (1.0, 0.15, 0.11) if edition == "adult" else (1.0, 0.58, 0.24)
    rim = bpy.data.objects.new("LGT_RimFill", rim_d)
    rim.location = (14.0, 11.0, 9.2)
    rim.rotation_euler = (Vector((0, 0, 0)) - rim.location).to_track_quat("-Z", "Y").to_euler()
    col_lights.objects.link(rim)

    # Central Gate up-light erupting through the portal
    gate_l = bpy.data.lights.new("LGT_PortalCore", "POINT")
    gate_l.energy = 2600 if edition == "adult" else 1900
    gate_l.shadow_soft_size = 1.15
    gate_l.color = (1.0, 0.08, 0.06) if edition == "adult" else (0.62, 0.28, 1.0)
    gate_o = bpy.data.objects.new("LGT_PortalCore", gate_l)
    gate_o.location = (0.0, 0.0, 1.35)
    col_lights.objects.link(gate_o)

    # 6 Colored realm accent point lights near each Gravestone shrine
    for t in tiles:
        if t["kind"] == "gravestone":
            r_idx = t["realm"]
            col = board_data.hex_to_linear_rgba(board_data.REALM_COLORS_HEX[r_idx])[:3]
            pl = bpy.data.lights.new(f"LGT_Realm_{r_idx}", "POINT")
            pl.energy = 440 if edition == "adult" else 420
            pl.shadow_soft_size = 0.85
            pl.color = col
            po = bpy.data.objects.new(f"LGT_Realm_{r_idx}", pl)
            po.location = (t["x"] * 1.07, t["y"] * 1.07, 1.72)
            col_lights.objects.link(po)

    # 7. Render Settings (Cycles CPU + OpenImageDenoise + Khronos PBR Neutral)
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.025
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 4
    scene.cycles.caustics_reflective = False
    scene.cycles.caustics_refractive = False
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = size
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Khronos PBR Neutral"
    scene.view_settings.exposure = 0.16 if edition == "adult" else 0.08

    # 8. Cameras
    cam_defs = {
        "overview": ((0.0, -19.2, 20.6), (0.0, -0.2, 0.2), 38.0),
        "topdown":  ((0.0, -0.01, 31.0), (0.0, 0.0, 0.0), 42.0),
        "gate":     ((0.0, -7.0, 4.7),   (0.0, 0.2, 0.65), 36.0),
        "shrine":   ((-6.8, -11.8, 5.2), (-5.2, -6.5, 0.8), 35.0),
    }
    cam_objs = {}
    for name, (eye, at, fov) in cam_defs.items():
        cd = bpy.data.cameras.new(f"CAM_{name}")
        cd.sensor_fit = "VERTICAL"
        cd.angle_y = math.radians(fov)
        cd.clip_end = 200.0
        co = bpy.data.objects.new(cd.name, cd)
        co.location = Vector(eye)
        co.rotation_euler = (Vector(at) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
        col_cams.objects.link(co)
        cam_objs[name] = co

    bpy.context.view_layer.update()

    # 9. QA check before saving/rendering
    qa = qa_board.run_qa()
    print(f"[{edition}] QA: {qa}")

    # Save master procedural .blend
    blend_path = OUT_DIR / f"nachtwache_board_{edition}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    # 10. Render high-res Cycles preview shots
    rendered = {}
    for name in shots:
        if name not in cam_objs:
            continue
        scene.camera = cam_objs[name]
        out_img = OUT_DIR / f"{edition}_{name}.png"
        scene.render.filepath = str(out_img)
        bpy.ops.render.render(write_still=True)
        rendered[name] = out_img
        print(f"Rendered {out_img}")

    # 11. Cycles Bake -> Runtime GLB (with embedded WebP unlit lightmaps for 60 FPS Three.js!)
    if do_bake:
        scene.camera = cam_objs["overview"]
        all_board = [o for o in col_geo.objects if o.type == "MESH" and not o.name.startswith("ENV_")]
        portal_src = [o for o in all_board if o.name == "PORTAL_Floor"]
        key_src = [o for o in all_board if o.name == "PROP_BlackKey_40"]
        ground_src = [
            o for o in all_board
            if o.name.startswith(("BOARD_", "SECTOR_", "TILE_", "EMB_"))
        ]
        arch_src = [
            o for o in all_board
            if o not in portal_src and o not in key_src and o not in ground_src
        ]

        eyes = [cam_objs["overview"].location.copy(), cam_objs["topdown"].location.copy()]
        depsgraph = bpy.context.evaluated_depsgraph_get()

        baked_objs = []
        groups = [
            ("board_ground", ground_src, bake_res),
            ("board_arch", arch_src, bake_res),
            ("portal_floor", portal_src, 512),
            ("black_key_prop", key_src, 512),
        ]
        for gname, gsrc, gres in groups:
            if not gsrc:
                continue
            joined = _join_and_unwrap(gname, gsrc, eyes, depsgraph)
            atlas_png = OUT_DIR / f"atlas_{edition}_{gname}.png"
            _bake_group(scene, joined, gsrc, atlas_png, gres, bake_samples)
            baked_objs.append(joined)
            print(f"Baked {gname} ({len(joined.data.polygons)} faces) -> {atlas_png}")

        glb_path = OUT_DIR / f"nachtwache_board_{edition}.glb"
        _select(baked_objs, baked_objs[0])
        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            export_format="GLB",
            use_selection=True,
            export_lights=False,
            export_image_format="WEBP",
            export_image_quality=90,
            export_yup=True,
        )
        glb_size = glb_path.stat().st_size
        tris = {o.name: sum(len(p.vertices) - 2 for p in o.data.polygons) for o in baked_objs}
        print("@@BAKE_JSON@@" + json.dumps({"edition": edition, "glb": str(glb_path), "bytes": glb_size, "tris": sum(tris.values()), "meshes": tris}))

        # Render a verification shot of the baked unlit runtime meshes to prove GLB parity!
        for o in all_board:
            o.hide_render = True
        scene.cycles.samples = 16
        scene.camera = cam_objs["overview"]
        verify_img = OUT_DIR / f"{edition}_baked_verify.png"
        scene.render.filepath = str(verify_img)
        bpy.ops.render.render(write_still=True)
        print(f"Rendered baked verification: {verify_img}")

    return rendered


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    ap = argparse.ArgumentParser()
    ap.add_argument("--edition", choices=["teen", "adult", "both"], default="both")
    ap.add_argument("--samples", type=int, default=48)
    ap.add_argument("--size", type=int, default=65)
    ap.add_argument("--shots", default="overview,topdown,gate,shrine")
    ap.add_argument("--bake", action="store_true", help="Bake Cycles lightmaps & export WebP runtime GLB")
    ap.add_argument("--bake-res", type=int, default=2048)
    ap.add_argument("--bake-samples", type=int, default=48)
    args = ap.parse_args(argv)

    shots = [s.strip() for s in args.shots.split(",") if s.strip()]
    editions = ["teen", "adult"] if args.edition == "both" else [args.edition]
    for ed in editions:
        build_edition(ed, args.samples, args.size, shots, args.bake, args.bake_res, args.bake_samples)


if __name__ == "__main__":
    main()
