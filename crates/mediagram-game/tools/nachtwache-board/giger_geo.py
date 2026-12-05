"""Procedural 3D geometry builders for Nachtwache's 86-stone board (Refined Pass):
- Irregular beveled flagstones with distinct Outer, Spoke (directional chevron), Inner Ring,
  and Gate Threshold silhouettes — zero coplanar visible z-fighting.
- Recessed/collared crisp 3D tile emblems (true sculpted skull with eye sockets & teeth,
  hollow-bow key, beveled clock dial, layered crossed blades, swept 3-feather wings,
  deep recessed fanged/runic Black Holes, forged Black Key prop).
- 6 distinct per-realm Gravestone Shrines for BOTH Spuknacht (12+ gothic monuments) and
  Blutnacht (18+ H.R. Giger biomechanical totems).
- Rich Gothic tracery mid-sectors & iron-arched bronze Crypt Gate for Spuknacht;
  fused anatomical vertebral spine & curved ribcage mid-sectors for Blutnacht.
"""

import math
import random
import bpy
import bmesh
from mathutils import Matrix, Vector


def _link(coll, obj):
    coll.objects.link(obj)
    return obj


def _new_mesh_obj(coll, name: str, bm: bmesh.types.BMesh, mat=None, smooth: bool = False):
    mesh = bpy.data.meshes.new(name)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()
    if smooth:
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    obj = bpy.data.objects.new(name, mesh)
    if mat is not None:
        obj.data.materials.append(mat)
    return _link(coll, obj)


def _xy(r: float, ang: float):
    """Board polar -> Blender XY (+Y = 12 o'clock / angle=-90 deg)."""
    return r * math.cos(ang), -r * math.sin(ang)


def make_flagstone(
    coll,
    name: str,
    x: float,
    y: float,
    z: float,
    radius: float,
    height: float,
    seed: int,
    mat,
    rot_z: float = 0.0,
    giger: bool = False,
    inner_ring: bool = False,
):
    """Creates a chiseled beveled flagstone (or anatomical chitin plate for Blutnacht)."""
    rng = random.Random(seed)
    bm = bmesh.new()
    sides = 10 if giger else 8
    bottom_verts = []
    mid_verts = []
    top_verts = []
    inset_verts = []

    for i in range(sides):
        a = (i / sides) * math.tau + rng.uniform(-0.11, 0.11)
        r = radius * rng.uniform(0.88, 1.09)
        if giger and i % 2 == 0:
            r *= 1.06
        cx, cy = r * math.cos(a), r * math.sin(a)
        bottom_verts.append(bm.verts.new((cx * 1.05, cy * 1.05, 0.0)))
        mid_verts.append(bm.verts.new((cx * 1.00, cy * 1.00, height * 0.62)))
        top_verts.append(bm.verts.new((cx * 0.91, cy * 0.91, height * 0.94)))
        # Subtle dished top on Giger plates / raised collar on inner-ring stones
        z_in = height - (0.012 if giger else 0.0) + (0.014 if inner_ring else 0.0) + rng.uniform(-0.005, 0.005)
        inset_verts.append(bm.verts.new((cx * 0.74, cy * 0.74, z_in)))

    bm.faces.new(list(reversed(bottom_verts)))
    for i in range(sides):
        j = (i + 1) % sides
        bm.faces.new((bottom_verts[i], bottom_verts[j], mid_verts[j], mid_verts[i]))
        bm.faces.new((mid_verts[i], mid_verts[j], top_verts[j], top_verts[i]))
        bm.faces.new((top_verts[i], top_verts[j], inset_verts[j], inset_verts[i]))
    bm.faces.new(inset_verts)

    obj = _new_mesh_obj(coll, name, bm, mat=mat, smooth=giger)
    obj.location = (x, y, z)
    obj.rotation_euler = (0.0, 0.0, rot_z)
    return obj


def make_gate_threshold_stone(coll, tile: dict, z: float, pal: dict, edition: str):
    """Monumental keystone slab at 12:00 (*Stein vor der Pforte*) so players immediately spot the finale."""
    x, y = tile["x"], tile["y"]
    h = 0.25
    bm = bmesh.new()
    # Stepped trapezoidal keystone silhouette facing the gate
    pts_bot = [(-0.48, -0.34), (0.48, -0.34), (0.58, 0.34), (-0.58, 0.34)]
    pts_mid = [(-0.44, -0.30), (0.44, -0.30), (0.53, 0.30), (-0.53, 0.30)]
    pts_top = [(-0.36, -0.22), (0.36, -0.22), (0.44, 0.22), (-0.44, 0.22)]
    vb = [bm.verts.new((px, py, 0.0)) for px, py in pts_bot]
    vm = [bm.verts.new((px, py, h * 0.72)) for px, py in pts_mid]
    vt = [bm.verts.new((px, py, h)) for px, py in pts_top]
    bm.faces.new(list(reversed(vb)))
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((vb[i], vb[j], vm[j], vm[i]))
        bm.faces.new((vm[i], vm[j], vt[j], vt[i]))
    bm.faces.new(vt)
    obj = _new_mesh_obj(coll, "TILE_85_gate_threshold", bm, mat=pal["gate_metal"], smooth=(edition == "adult"))
    obj.location = (x, y, z)

    # Glowing amber/crimson portal-arch sigil inlaid cleanly above the keystone top
    bm_sig = bmesh.new()
    segs = 12
    r_out, r_in, sh = 0.24, 0.16, 0.042
    for i in range(segs):
        a0 = (i / segs) * math.pi
        a1 = ((i + 1) / segs) * math.pi
        v = [
            bm_sig.verts.new((r_in * math.cos(a0), r_in * math.sin(a0) - 0.08, 0.0)),
            bm_sig.verts.new((r_out * math.cos(a0), r_out * math.sin(a0) - 0.08, 0.0)),
            bm_sig.verts.new((r_out * math.cos(a1), r_out * math.sin(a1) - 0.08, 0.0)),
            bm_sig.verts.new((r_in * math.cos(a1), r_in * math.sin(a1) - 0.08, 0.0)),
            bm_sig.verts.new((r_in * math.cos(a0), r_in * math.sin(a0) - 0.08, sh)),
            bm_sig.verts.new((r_out * math.cos(a0), r_out * math.sin(a0) - 0.08, sh)),
            bm_sig.verts.new((r_out * math.cos(a1), r_out * math.sin(a1) - 0.08, sh)),
            bm_sig.verts.new((r_in * math.cos(a1), r_in * math.sin(a1) - 0.08, sh)),
        ]
        bm_sig.faces.new((v[4], v[5], v[6], v[7]))
        bm_sig.faces.new((v[1], v[2], v[6], v[5]))
        bm_sig.faces.new((v[3], v[0], v[4], v[7]))
    # Threshold baseline bar (slightly lower than arch so zero coplanar overlap at feet!)
    bmesh.ops.create_cube(
        bm_sig,
        size=1.0,
        matrix=Matrix.Translation((0.0, -0.10, 0.017)) @ Matrix.Diagonal((0.48, 0.065, 0.034, 1.0)),
    )
    sig = _new_mesh_obj(coll, "EMB_GateThreshold_85", bm_sig, mat=pal["gate_threshold"])
    sig.location = (x, y, z + h + 0.008)
    return obj


def make_sector_wedge(
    coll,
    name: str,
    a_start: float,
    a_end: float,
    r_in: float,
    r_out: float,
    z0: float,
    height: float,
    mat,
    segs: int = 12,
    gap_rad: float = math.radians(1.5),
    bevel_r: float = 0.07,
):
    """Curved beveled stone slab forming a realm sector or masonry block."""
    bm = bmesh.new()
    bot_in, bot_out, top_in, top_out = [], [], [], []
    a0, a1 = a_start + gap_rad, a_end - gap_rad
    if a1 <= a0:
        a0, a1 = a_start, a_end
    for i in range(segs + 1):
        t = i / segs
        ang = a0 + t * (a1 - a0)
        ca, sa = math.cos(ang), -math.sin(ang)
        bot_in.append(bm.verts.new((r_in * ca, r_in * sa, z0)))
        bot_out.append(bm.verts.new((r_out * ca, r_out * sa, z0)))
        top_in.append(bm.verts.new(((r_in + bevel_r) * ca, (r_in + bevel_r) * sa, z0 + height)))
        top_out.append(bm.verts.new(((r_out - bevel_r) * ca, (r_out - bevel_r) * sa, z0 + height)))

    for i in range(segs):
        bm.faces.new((top_in[i], top_out[i], top_out[i + 1], top_in[i + 1]))
        bm.faces.new((bot_out[i], bot_in[i], bot_in[i + 1], bot_out[i + 1]))
        bm.faces.new((bot_out[i], bot_out[i + 1], top_out[i + 1], top_out[i]))
        bm.faces.new((bot_in[i + 1], bot_in[i], top_in[i], top_in[i + 1]))
    bm.faces.new((bot_in[0], bot_out[0], top_out[0], top_in[0]))
    bm.faces.new((bot_out[-1], bot_in[-1], top_in[-1], top_out[-1]))
    return _new_mesh_obj(coll, name, bm, mat=mat, smooth=False)


def make_corrugated_tube(
    coll,
    name: str,
    points,
    base_radius: float,
    rib_amp: float,
    rib_freq: float,
    mat,
    ring_segs: int = 12,
    taper_ends: float = 1.0,
):
    """Corrugated biomechanical cable / molded stone rib sweeping cleanly along 3D points."""
    bm = bmesh.new()
    rings = []
    n = len(points)
    for idx, pt in enumerate(points):
        p = Vector(pt)
        if idx == 0:
            tangent = (Vector(points[1]) - p).normalized()
        elif idx == n - 1:
            tangent = (p - Vector(points[-2])).normalized()
        else:
            tangent = (Vector(points[idx + 1]) - Vector(points[idx - 1])).normalized()

        ref = Vector((0, 0, 1)) if abs(tangent.z) < 0.92 else Vector((1, 0, 0))
        binorm = tangent.cross(ref).normalized()
        norm = binorm.cross(tangent).normalized()

        t = idx / max(1, n - 1)
        end_scale = taper_ends + (1.0 - taper_ends) * math.sin(t * math.pi)
        r = (base_radius + rib_amp * math.sin(t * rib_freq * math.tau)) * end_scale
        ring = []
        for s in range(ring_segs):
            a = (s / ring_segs) * math.tau
            offset = (norm * math.cos(a) + binorm * math.sin(a)) * r
            ring.append(bm.verts.new(p + offset))
        rings.append(ring)

    for i in range(n - 1):
        r0, r1 = rings[i], rings[i + 1]
        for s in range(ring_segs):
            sn = (s + 1) % ring_segs
            bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    return _new_mesh_obj(coll, name, bm, mat=mat, smooth=True)


def make_giger_rib_arch(
    coll,
    name: str,
    p_start: Vector,
    p_apex: Vector,
    p_end: Vector,
    r_base: float,
    r_tip: float,
    mat,
    steps: int = 18,
    pulse_amp: float = 0.20,
    pulse_freq: float = 6.5,
):
    """Curved biomechanical skeletal rib with anatomical cross-section & vertebral flares."""
    pts = []
    for i in range(steps + 1):
        t = i / steps
        p = (1 - t) ** 2 * p_start + 2 * (1 - t) * t * p_apex + t ** 2 * p_end
        pts.append(p)
    bm = bmesh.new()
    rings = []
    segs = 10
    for idx, p in enumerate(pts):
        t = idx / steps
        if idx == 0:
            tang = (pts[1] - p).normalized()
        elif idx == steps:
            tang = (p - pts[-2]).normalized()
        else:
            tang = (pts[idx + 1] - pts[idx - 1]).normalized()
        ref = Vector((0, 0, 1)) if abs(tang.z) < 0.9 else Vector((1, 0, 0))
        b = tang.cross(ref).normalized()
        n = b.cross(tang).normalized()
        r_mid = r_base * (1.0 - t) + r_tip * t
        pulse = 1.0 + pulse_amp * math.sin(t * pulse_freq * math.tau)
        rx = r_mid * pulse * 1.18
        ry = r_mid * pulse * 0.76
        ring = [
            bm.verts.new(p + n * (rx * math.cos(s / segs * math.tau)) + b * (ry * math.sin(s / segs * math.tau)))
            for s in range(segs)
        ]
        rings.append(ring)
    for i in range(steps):
        for s in range(segs):
            sn = (s + 1) % segs
            bm.faces.new((rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    return _new_mesh_obj(coll, name, bm, mat=mat, smooth=True)


def _add_ring_mesh(bm, r_in: float, r_out: float, h: float, segs: int = 20, cx: float = 0.0, cy: float = 0.0, z0: float = 0.0):
    """Appends a clean beveled hollow circular ring into an existing BMesh."""
    for i in range(segs):
        a0, a1 = (i / segs) * math.tau, ((i + 1) / segs) * math.tau
        v = [
            bm.verts.new((cx + r_in * math.cos(a0), cy + r_in * math.sin(a0), z0)),
            bm.verts.new((cx + r_out * math.cos(a0), cy + r_out * math.sin(a0), z0)),
            bm.verts.new((cx + r_out * math.cos(a1), cy + r_out * math.sin(a1), z0)),
            bm.verts.new((cx + r_in * math.cos(a1), cy + r_in * math.sin(a1), z0)),
            bm.verts.new((cx + r_in * math.cos(a0), cy + r_in * math.sin(a0), z0 + h)),
            bm.verts.new((cx + r_out * math.cos(a0), cy + r_out * math.sin(a0), z0 + h)),
            bm.verts.new((cx + r_out * math.cos(a1), cy + r_out * math.sin(a1), z0 + h)),
            bm.verts.new((cx + r_in * math.cos(a1), cy + r_in * math.sin(a1), z0 + h)),
        ]
        bm.faces.new((v[4], v[5], v[6], v[7]))
        bm.faces.new((v[1], v[2], v[6], v[5]))
        bm.faces.new((v[3], v[0], v[4], v[7]))
        bm.faces.new((v[3], v[2], v[1], v[0]))


def add_spoke_chevron(coll, tile: dict, top_z: float, pal: dict):
    """Sleek single-mesh inward-pointing carved chevron on all 18 one-way Spoke stones (zero self-overlap)."""
    x, y = tile["x"], tile["y"]
    tid = tile["id"]
    ang_in = math.atan2(-y, -x)
    bm = bmesh.new()
    # Clean 6-vertex arrow chevron pointing toward +X
    h = 0.022
    pts = [
        (0.145, 0.0),      # front tip
        (-0.045, 0.145),   # left outer wing
        (-0.105, 0.105),   # left inner wing
        (0.035, 0.0),      # inner notch
        (-0.105, -0.105),  # right inner wing
        (-0.045, -0.145),  # right outer wing
    ]
    vb = [bm.verts.new((px, py, 0.0)) for px, py in pts]
    vt = [bm.verts.new((px * 0.90, py * 0.90, h)) for px, py in pts]
    # Split concave chevron into 2 clean quads on top & bottom (no degenerate faces)
    bm.faces.new((vt[0], vt[1], vt[2], vt[3]))
    bm.faces.new((vt[0], vt[3], vt[4], vt[5]))
    bm.faces.new((vb[3], vb[2], vb[1], vb[0]))
    bm.faces.new((vb[5], vb[4], vb[3], vb[0]))
    for i in range(6):
        j = (i + 1) % 6
        bm.faces.new((vb[i], vb[j], vt[j], vt[i]))
    obj = _new_mesh_obj(coll, f"EMB_SpokeChevron_{tid}", bm, mat=pal["spoke_rune"])
    obj.location = (x, y, top_z + 0.008)
    obj.rotation_euler = (0.0, 0.0, ang_in)


def _add_emblem_collar(coll, name: str, x: float, y: float, top_z: float, pal: dict, r_out=0.33, r_in=0.285):
    """Thin forged metallic medallion bezel framing a special tile's sculpted icon."""
    bm = bmesh.new()
    _add_ring_mesh(bm, r_in=r_in, r_out=r_out, h=0.024, segs=20, z0=0.0)
    obj = _new_mesh_obj(coll, name, bm, mat=pal["trim_metal"], smooth=True)
    obj.location = (x, y, top_z + 0.006)


def add_tile_emblem(coll, tile: dict, top_z: float, pal: dict, edition: str):
    """Crisp 3D sculpted/glowing emblems with dark collar bezels so every tile reads cleanly on TV."""
    kind = tile["kind"]
    x, y = tile["x"], tile["y"]
    tid = tile["id"]
    realm = tile["realm"]
    glow_mat = pal["realm_glow"][realm] if realm is not None else pal["emblem_gold"]
    metal_mat = pal["gate_metal"]
    rot_z = -tile["angle"] + math.pi * 0.5
    ez = top_z + 0.010  # clean 1cm lift above stone top: zero z-fighting!

    if kind == "key":
        _add_emblem_collar(coll, f"EMB_Collar_{tid}", x, y, top_z, pal)
        bm = bmesh.new()
        # Stepped heights (bow 0.052, collar 0.056, shaft 0.044, teeth 0.038) -> crisp relief & zero coplanar z-fight!
        _add_ring_mesh(bm, r_in=0.085, r_out=0.145, h=0.052, segs=18, cx=0.0, cy=0.14, z0=0.0)
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.0, -0.075, 0.022)) @ Matrix.Diagonal((0.062, 0.29, 0.044, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.0, 0.025, 0.028)) @ Matrix.Diagonal((0.11, 0.042, 0.056, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.085, -0.185, 0.019)) @ Matrix.Diagonal((0.12, 0.055, 0.038, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.070, -0.105, 0.019)) @ Matrix.Diagonal((0.09, 0.045, 0.038, 1.0)))
        obj = _new_mesh_obj(coll, f"EMB_Key_{tid}", bm, mat=glow_mat)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, rot_z)

    elif kind == "time":
        _add_emblem_collar(coll, f"EMB_Collar_{tid}", x, y, top_z, pal)
        bm = bmesh.new()
        _add_ring_mesh(bm, r_in=0.185, r_out=0.245, h=0.048, segs=24, z0=0.0)
        # 4 cardinal hour ticks (12, 3, 6, 9)
        for k in range(4):
            a = k * math.pi * 0.5
            bmesh.ops.create_cube(
                bm,
                size=1.0,
                matrix=Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((0.0, 0.16, 0.028)) @ Matrix.Diagonal((0.032, 0.055, 0.038, 1.0)),
            )
        # Central pin + offset hour & minute hands (offset in Z to avoid coplanar overlap!)
        bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=0.042, radius2=0.032, depth=0.058, matrix=Matrix.Translation((0, 0, 0.029)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Rotation(math.radians(-18), 4, "Z") @ Matrix.Translation((0.0, 0.075, 0.022)) @ Matrix.Diagonal((0.036, 0.15, 0.036, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Rotation(math.radians(-105), 4, "Z") @ Matrix.Translation((0.0, 0.058, 0.034)) @ Matrix.Diagonal((0.038, 0.115, 0.034, 1.0)))
        obj = _new_mesh_obj(coll, f"EMB_Time_{tid}", bm, mat=glow_mat)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, rot_z)

    elif kind == "duel":
        _add_emblem_collar(coll, f"EMB_Collar_{tid}", x, y, top_z, pal)
        bm = bmesh.new()
        for idx_s, sign in enumerate((-1.0, 1.0)):
            z_off = 0.022 + idx_s * 0.014  # offset crossing blades cleanly!
            m = Matrix.Rotation(sign * math.radians(38), 4, "Z")
            # Tapered blade
            bmesh.ops.create_cube(bm, size=1.0, matrix=m @ Matrix.Translation((0, 0.06, z_off)) @ Matrix.Diagonal((0.048, 0.34, 0.032, 1.0)))
            # Pointed tip
            bmesh.ops.create_cone(bm, cap_ends=True, segments=4, radius1=0.034, radius2=0.004, depth=0.08,
                                  matrix=m @ Matrix.Translation((0, 0.26, z_off)) @ Matrix.Rotation(math.radians(-90), 4, "X") @ Matrix.Diagonal((1.0, 0.55, 1.0, 1.0)))
            # Crossguard + grip + pommel
            bmesh.ops.create_cube(bm, size=1.0, matrix=m @ Matrix.Translation((0, -0.11, z_off + 0.004)) @ Matrix.Diagonal((0.17, 0.042, 0.038, 1.0)))
            bmesh.ops.create_cube(bm, size=1.0, matrix=m @ Matrix.Translation((0, -0.175, z_off)) @ Matrix.Diagonal((0.038, 0.095, 0.032, 1.0)))
            bmesh.ops.create_uvsphere(bm, u_segments=8, v_segments=6, radius=0.036, matrix=m @ Matrix.Translation((0, -0.225, z_off)))
        obj = _new_mesh_obj(coll, f"EMB_Duel_{tid}", bm, mat=glow_mat)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, rot_z)

    elif kind == "fly":
        _add_emblem_collar(coll, f"EMB_Collar_{tid}", x, y, top_z, pal)
        bm = bmesh.new()
        # Central winged crest hub
        bmesh.ops.create_cone(bm, cap_ends=True, segments=8, radius1=0.055, radius2=0.035, depth=0.055, matrix=Matrix.Translation((0, 0.01, 0.028)))
        # Swept arched 3-feather wings on both sides
        for sign in (-1.0, 1.0):
            for ox, oy, sx, sy, ang, z_st in [
                (0.14, 0.095, 0.23, 0.052, 26, 0.032),
                (0.125, 0.005, 0.195, 0.048, 10, 0.026),
                (0.095, -0.080, 0.14, 0.042, -12, 0.020),
            ]:
                m = Matrix.Translation((sign * ox, oy, z_st)) @ Matrix.Rotation(sign * math.radians(ang), 4, "Z") @ Matrix.Diagonal((sx, sy, 0.034, 1.0))
                bmesh.ops.create_cube(bm, size=1.0, matrix=m)
        obj = _new_mesh_obj(coll, f"EMB_Fly_{tid}", bm, mat=glow_mat)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, rot_z)

    elif kind == "fate":
        # Sculpted unmistakable SKULL medallion (cranium, cheekbones, jaw/teeth, + dark eye sockets!)
        _add_emblem_collar(coll, f"EMB_Collar_{tid}", x, y, top_z, pal)
        bm = bmesh.new()
        # Cranium dome
        bmesh.ops.create_uvsphere(
            bm, u_segments=16, v_segments=12, radius=0.175,
            matrix=Matrix.Translation((0.0, 0.055, 0.038)) @ Matrix.Diagonal((1.05, 1.02, 0.38, 1.0)),
        )
        # Cheekbones
        for sx in (-0.11, 0.11):
            bmesh.ops.create_uvsphere(
                bm, u_segments=10, v_segments=8, radius=0.068,
                matrix=Matrix.Translation((sx, -0.025, 0.032)) @ Matrix.Diagonal((1.0, 0.85, 0.45, 1.0)),
            )
        # Jaw & 4 sculpted teeth blocks
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.0, -0.115, 0.025)) @ Matrix.Diagonal((0.165, 0.095, 0.042, 1.0)))
        for tx in (-0.055, -0.018, 0.018, 0.055):
            bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((tx, -0.162, 0.028)) @ Matrix.Diagonal((0.026, 0.045, 0.048, 1.0)))
        obj = _new_mesh_obj(coll, f"EMB_Fate_{tid}", bm, mat=glow_mat, smooth=True)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, rot_z)

        # Dark recessed eye sockets + nasal triangle (separate dark mesh sitting proud on skull face so eyes read from TV!)
        bm_e = bmesh.new()
        for ex in (-0.068, 0.068):
            bmesh.ops.create_cone(
                bm_e, cap_ends=True, segments=12, radius1=0.048, radius2=0.042, depth=0.032,
                matrix=Matrix.Translation((ex, 0.030, 0.088)),
            )
        bmesh.ops.create_cone(
            bm_e, cap_ends=True, segments=3, radius1=0.036, radius2=0.028, depth=0.032,
            matrix=Matrix.Translation((0.0, -0.045, 0.080)) @ Matrix.Rotation(math.radians(30), 4, "Z"),
        )
        eye_obj = _new_mesh_obj(coll, f"EMB_FateEyes_{tid}", bm_e, mat=pal["socket_dark"])
        eye_obj.location = (x, y, ez)
        eye_obj.rotation_euler = (0, 0, rot_z)

    elif kind == "black_hole":
        # Stepped abyssal vortex pit + glowing throat core + curved Giger fangs (adult) / runic ring (teen)
        bm_collar = bmesh.new()
        _add_ring_mesh(bm_collar, r_in=0.33, r_out=0.47, h=0.09, segs=24, z0=0.0)
        c_obj = _new_mesh_obj(coll, f"EMB_BlackHoleCollar_{tid}", bm_collar, mat=pal["giger_bone"] if edition == "adult" else pal["trim_metal"], smooth=True)
        c_obj.location = (x, y, top_z)

        bm_void = bmesh.new()
        bmesh.ops.create_cone(bm_void, cap_ends=True, segments=24, radius1=0.34, radius2=0.32, depth=0.04, matrix=Matrix.Translation((0, 0, 0.02)))
        v_obj = _new_mesh_obj(coll, f"EMB_BlackHoleVoid_{tid}", bm_void, mat=pal["black_hole_void"], smooth=True)
        v_obj.location = (x, y, top_z + 0.005)

        # Glowing deep abyssal eye in center of vortex
        bm_core = bmesh.new()
        bmesh.ops.create_cone(bm_core, cap_ends=True, segments=18, radius1=0.11, radius2=0.09, depth=0.03, matrix=Matrix.Translation((0, 0, 0.045)))
        core_obj = _new_mesh_obj(coll, f"EMB_BlackHoleCore_{tid}", bm_core, mat=pal["black_hole_throat"], smooth=True)
        core_obj.location = (x, y, top_z + 0.005)

        # Tight descending spiral coil
        pts = []
        for s in range(40):
            t = s / 39.0
            a = t * 2.75 * math.tau
            r = 0.07 + t * 0.30
            pts.append((x + r * math.cos(a), y + r * math.sin(a), top_z + 0.055 + t * 0.05))
        make_corrugated_tube(
            coll,
            f"EMB_BlackHoleSpiral_{tid}",
            pts,
            0.028,
            0.007 if edition == "adult" else 0.003,
            14.0,
            pal["black_hole_throat"] if edition == "teen" else pal["giger_bone"],
            ring_segs=8,
            taper_ends=0.45,
        )

        if edition == "adult":
            # 12 wicked inward-curving bone fangs ringing the abyssal maw
            for k in range(12):
                a = (k / 12.0) * math.tau
                p0 = Vector((x + 0.45 * math.cos(a), y + 0.45 * math.sin(a), top_z + 0.02))
                p1 = Vector((x + 0.38 * math.cos(a), y + 0.38 * math.sin(a), top_z + 0.34))
                p2 = Vector((x + 0.17 * math.cos(a), y + 0.17 * math.sin(a), top_z + 0.22))
                make_giger_rib_arch(coll, f"EMB_BH_Fang_{tid}_{k}", p0, p1, p2, 0.048, 0.009, pal["giger_bone"], steps=8, pulse_amp=0.12)
        else:
            # 8 carved gothic iron claws gripping the violet vortex rim
            for k in range(8):
                a = (k / 8.0) * math.tau
                p0 = Vector((x + 0.45 * math.cos(a), y + 0.45 * math.sin(a), top_z + 0.03))
                p1 = Vector((x + 0.41 * math.cos(a), y + 0.41 * math.sin(a), top_z + 0.22))
                p2 = Vector((x + 0.29 * math.cos(a), y + 0.29 * math.sin(a), top_z + 0.14))
                make_giger_rib_arch(coll, f"EMB_BH_Claw_{tid}_{k}", p0, p1, p2, 0.036, 0.012, pal["trim_metal"], steps=6, pulse_amp=0.0)

    elif kind == "black_key":
        # Forged 3D Black Iron Skull-Key resting on tile 40 (stepped heights -> zero coplanar overlap!)
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(
            bm, u_segments=16, v_segments=12, radius=0.175,
            matrix=Matrix.Translation((0, 0.21, 0.082)) @ Matrix.Diagonal((1.0, 1.12, 0.48, 1.0)),
        )
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, 0.075, 0.068)) @ Matrix.Diagonal((0.14, 0.08, 0.064, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, -0.10, 0.056)) @ Matrix.Diagonal((0.072, 0.42, 0.060, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.105, -0.24, 0.052)) @ Matrix.Diagonal((0.17, 0.065, 0.052, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0.085, -0.135, 0.052)) @ Matrix.Diagonal((0.125, 0.052, 0.052, 1.0)))
        obj = _new_mesh_obj(coll, "PROP_BlackKey_40", bm, mat=metal_mat, smooth=True)
        obj.location = (x, y, ez)
        obj.rotation_euler = (0, 0, math.radians(-28))


def make_gravestone_shrine(coll, tile: dict, base_z: float, pal: dict, edition: str):
    """Builds 6 distinct iconic 3D Gravestone monuments matching the 6 realms of each edition."""
    realm = tile["realm"]
    ang = tile["angle"]
    r_mon = tile["radius"] + 1.06
    mx, my = _xy(r_mon, ang)
    rot_z = -ang + math.pi * 0.5  # local +Y faces inward toward center gate
    glow = pal["realm_glow"][realm]
    stone = pal["realm_stone"][realm]
    fw = Vector((-math.cos(ang), math.sin(ang), 0.0))  # inward
    rt = Vector((math.sin(ang), math.cos(ang), 0.0))   # right
    center = Vector((mx, my, base_z))

    if edition == "adult":
        # H.R. GIGER BIOMECHANICAL TOTEM SHRINE with per-realm horror silhouette!
        # 1. Stepped anatomical altar plinth + segmented vertebral spine column (replaces smooth cone!)
        bm = bmesh.new()
        bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=0.76, radius2=0.62, depth=0.22, matrix=Matrix.Translation((0, 0, 0.11)))
        bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=0.58, radius2=0.46, depth=0.16, matrix=Matrix.Translation((0, 0, 0.30)))
        # 6 stacked sculpted vertebrae forming the rear spine pillar
        for v_i in range(6):
            vz = 0.46 + v_i * 0.24
            vr = 0.26 - v_i * 0.022
            bmesh.ops.create_cone(
                bm, cap_ends=True, segments=8, radius1=vr * 1.15, radius2=vr * 0.85, depth=0.19,
                matrix=Matrix.Translation((0, -0.18, vz)) @ Matrix.Diagonal((1.15, 0.72, 1.0, 1.0)),
            )
            # Transverse vertebral fins
            bmesh.ops.create_cube(
                bm, size=1.0,
                matrix=Matrix.Translation((0, -0.24, vz + 0.02)) @ Matrix.Diagonal((vr * 2.5, 0.12, 0.075, 1.0)),
            )
        mon = _new_mesh_obj(coll, f"SHRINE_GigerSpine_{realm}", bm, mat=pal["giger_bone"], smooth=True)
        mon.location = (mx, my, base_z)
        mon.rotation_euler = (0, 0, rot_z)

        # 2. Primary twin arching skeletal rib-cradle
        for side in (-1.0, 1.0):
            for tier, h_mul in [(0, 1.0), (1, 0.74)]:
                p0 = center + rt * (side * (0.50 - tier * 0.08)) - fw * (0.16 + tier * 0.10) + Vector((0, 0, 0.30))
                p1 = center + rt * (side * (0.80 - tier * 0.12)) + fw * 0.10 + Vector((0, 0, 1.88 * h_mul))
                p2 = center + rt * (side * 0.10) + fw * 0.28 + Vector((0, 0, 2.28 * h_mul))
                make_giger_rib_arch(coll, f"SHRINE_Rib_{realm}_{int(side)}_{tier}", p0, p1, p2, 0.11, 0.032, pal["giger_bone"], steps=14)

        # 3. Realm-unique iconic biomechanical crown / motif
        if realm == 0:  # Puppenkeller: crossed rusted sewing needles piercing the cradle
            bm_x = bmesh.new()
            for sign in (-1.0, 1.0):
                m = Matrix.Translation((0, -0.05, 1.85)) @ Matrix.Rotation(sign * math.radians(38), 4, "Y")
                bmesh.ops.create_cone(bm_x, cap_ends=True, segments=8, radius1=0.045, radius2=0.006, depth=1.65, matrix=m)
            o = _new_mesh_obj(coll, f"SHRINE_Motif_{realm}", bm_x, mat=pal["gate_metal"], smooth=True)
            o.location, o.rotation_euler = (mx, my, base_z), (0, 0, rot_z)
        elif realm == 1:  # Scheiterhaufen: jagged thorn-crown & 3 dripping ember-candle spikes
            bm_x = bmesh.new()
            for cx_o, ch_o in [(-0.28, 0.65), (0.0, 0.85), (0.28, 0.60)]:
                bmesh.ops.create_cone(bm_x, cap_ends=True, segments=8, radius1=0.085, radius2=0.055, depth=ch_o,
                                      matrix=Matrix.Translation((cx_o, -0.14, 1.95 + ch_o * 0.5)))
            o = _new_mesh_obj(coll, f"SHRINE_Motif_{realm}", bm_x, mat=pal["giger_bone"], smooth=True)
            o.location, o.rotation_euler = (mx, my, base_z), (0, 0, rot_z)
        elif realm == 2:  # Schlachtgrund: sweeping jagged predator bone antlers
            for side in (-1.0, 1.0):
                p0 = center + rt * (side * 0.18) - fw * 0.12 + Vector((0, 0, 1.95))
                p1 = center + rt * (side * 0.95) - fw * 0.18 + Vector((0, 0, 2.55))
                p2 = center + rt * (side * 1.12) + fw * 0.12 + Vector((0, 0, 2.95))
                make_giger_rib_arch(coll, f"SHRINE_Antler_{realm}_{int(side)}", p0, p1, p2, 0.085, 0.018, pal["giger_bone"], steps=10)
        elif realm == 3:  # Beinhaus: monolithic wired ossuary arch framing the ribs
            bm_x = bmesh.new()
            for side in (-0.42, 0.42):
                bmesh.ops.create_cube(bm_x, size=1.0, matrix=Matrix.Translation((side, -0.22, 1.25)) @ Matrix.Diagonal((0.20, 0.24, 1.75, 1.0)))
            bmesh.ops.create_cube(bm_x, size=1.0, matrix=Matrix.Translation((0.0, -0.22, 2.18)) @ Matrix.Diagonal((1.15, 0.28, 0.22, 1.0)))
            o = _new_mesh_obj(coll, f"SHRINE_Motif_{realm}", bm_x, mat=pal["trim_metal"])
            o.location, o.rotation_euler = (mx, my, base_z), (0, 0, rot_z)
        elif realm == 4:  # Adergewölbe: tall razor bridal-shears bone blades rising above
            for side in (-1.0, 1.0):
                p0 = center + rt * (side * 0.25) - fw * 0.14 + Vector((0, 0, 1.65))
                p1 = center + rt * (side * 0.48) + fw * 0.02 + Vector((0, 0, 2.45))
                p2 = center + rt * (side * 0.04) + fw * 0.12 + Vector((0, 0, 3.05))
                make_giger_rib_arch(coll, f"SHRINE_Blade_{realm}_{int(side)}", p0, p1, p2, 0.095, 0.014, pal["gate_metal"], steps=12)
        else:  # Leichengrube: 5 grasping root-fingers curling around the bog orb
            for k in range(5):
                a_f = math.radians(-50 + k * 25)
                dir_f = rt * math.sin(a_f) - fw * (0.25 * math.cos(a_f))
                p0 = center + dir_f * 0.55 + Vector((0, 0, 0.35))
                p1 = center + dir_f * 0.92 + Vector((0, 0, 1.65))
                p2 = center + dir_f * 0.28 + fw * 0.22 + Vector((0, 0, 2.45))
                make_giger_rib_arch(coll, f"SHRINE_Root_{realm}_{k}", p0, p1, p2, 0.075, 0.020, pal["giger_tube"], steps=10)

        # 4. Glowing realm orb suspended inside the ribcage
        bm_orb = bmesh.new()
        bmesh.ops.create_uvsphere(bm_orb, u_segments=16, v_segments=12, radius=0.25)
        orb = _new_mesh_obj(coll, f"SHRINE_Orb_{realm}", bm_orb, mat=glow, smooth=True)
        orb.location = (mx + fw.x * 0.12, my + fw.y * 0.12, base_z + 1.24)

    else:
        # SPUKNACHT (12+ · GOTHIC CRYPT): 6 Distinct Sculpted Gothic Monuments!
        # Common 2-tier beveled masonry plinth
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, 0, 0.10)) @ Matrix.Diagonal((1.30, 0.78, 0.20, 1.0)))
        bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, 0, 0.28)) @ Matrix.Diagonal((1.10, 0.64, 0.16, 1.0)))

        if realm == 0:  # Spiegelkammer: Ornate arched Victorian mirror-stele with side pilasters
            bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, -0.04, 1.02)) @ Matrix.Diagonal((0.88, 0.30, 1.32, 1.0)))
            bmesh.ops.create_cone(bm, cap_ends=True, segments=16, radius1=0.44, radius2=0.44, depth=0.28,
                                  matrix=Matrix.Translation((0, -0.04, 1.68)) @ Matrix.Rotation(math.radians(90), 4, "X"))
            for sx in (-0.48, 0.48):
                bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((sx, 0.04, 0.98)) @ Matrix.Diagonal((0.14, 0.36, 1.24, 1.0)))
                bmesh.ops.create_uvsphere(bm, u_segments=10, v_segments=8, radius=0.11, matrix=Matrix.Translation((sx, 0.04, 1.68)))
            crest_z = 1.25
        elif realm == 1:  # Aschenhain: Gothic stone archway holding a hanging forged ember-lantern!
            for sx in (-0.40, 0.40):
                bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((sx, -0.02, 1.08)) @ Matrix.Diagonal((0.20, 0.34, 1.44, 1.0)))
            bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, -0.02, 1.88)) @ Matrix.Diagonal((1.08, 0.40, 0.20, 1.0)))
            bmesh.ops.create_cone(bm, cap_ends=True, segments=4, radius1=0.72, radius2=0.06, depth=0.48,
                                  matrix=Matrix.Translation((0, -0.02, 2.22)) @ Matrix.Rotation(math.radians(45), 4, "Z") @ Matrix.Diagonal((1.0, 0.48, 1.0, 1.0)))
            crest_z = 1.22
        elif realm == 2:  # Nebelforst: Tall carved runic monolith + crescent-moon topper
            bmesh.ops.create_cone(bm, cap_ends=True, segments=6, radius1=0.52, radius2=0.36, depth=1.55,
                                  matrix=Matrix.Translation((0, -0.04, 1.14)) @ Matrix.Diagonal((1.0, 0.52, 1.0, 1.0)))
            for sx in (-0.36, 0.36):
                bmesh.ops.create_cone(bm, cap_ends=True, segments=5, radius1=0.14, radius2=0.02, depth=0.75,
                                      matrix=Matrix.Translation((sx, 0.0, 1.42)) @ Matrix.Rotation(math.radians(-14 if sx < 0 else 14), 4, "Y"))
            crest_z = 1.18
        elif realm == 3:  # Sandgruft: Stepped sandstone Egyptian obelisk with beveled pyramidion
            bmesh.ops.create_cone(bm, cap_ends=True, segments=4, radius1=0.46, radius2=0.28, depth=1.55,
                                  matrix=Matrix.Translation((0, -0.02, 1.14)) @ Matrix.Rotation(math.radians(45), 4, "Z"))
            bmesh.ops.create_cone(bm, cap_ends=True, segments=4, radius1=0.28, radius2=0.01, depth=0.48,
                                  matrix=Matrix.Translation((0, -0.02, 2.15)) @ Matrix.Rotation(math.radians(45), 4, "Z"))
            crest_z = 1.15
        elif realm == 4:  # Blutsaal: Tall gothic cathedral spire with twin sculpted bat-wing buttresses
            bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Translation((0, -0.04, 1.05)) @ Matrix.Diagonal((0.76, 0.32, 1.38, 1.0)))
            bmesh.ops.create_cone(bm, cap_ends=True, segments=4, radius1=0.54, radius2=0.02, depth=0.88,
                                  matrix=Matrix.Translation((0, -0.04, 2.18)) @ Matrix.Rotation(math.radians(45), 4, "Z") @ Matrix.Diagonal((1.0, 0.56, 1.0, 1.0)))
            for sign in (-1.0, 1.0):
                bmesh.ops.create_cube(
                    bm, size=1.0,
                    matrix=Matrix.Translation((sign * 0.54, -0.02, 1.35)) @ Matrix.Rotation(sign * math.radians(-22), 4, "Y") @ Matrix.Diagonal((0.36, 0.14, 0.72, 1.0)),
                )
            crest_z = 1.18
        else:  # Moorfriedhof: Weathered tilted cemetery stone cross + overhanging iron lantern hook
            tilt = Matrix.Rotation(math.radians(6.5), 4, "Y")
            bmesh.ops.create_cube(bm, size=1.0, matrix=tilt @ Matrix.Translation((0, -0.04, 1.12)) @ Matrix.Diagonal((0.34, 0.28, 1.56, 1.0)))
            bmesh.ops.create_cube(bm, size=1.0, matrix=tilt @ Matrix.Translation((0, -0.04, 1.42)) @ Matrix.Diagonal((1.02, 0.26, 0.28, 1.0)))
            crest_z = 1.42

        mon = _new_mesh_obj(coll, f"SHRINE_Gothic_{realm}", bm, mat=stone, smooth=False)
        mon.location = (mx, my, base_z)
        mon.rotation_euler = (0, 0, rot_z)

        # Bronze/iron trim cap or hanging lantern accent
        if realm in (1, 5):
            # Hanging glowing lantern/wisp orb inside iron cage!
            bm_orb = bmesh.new()
            bmesh.ops.create_uvsphere(bm_orb, u_segments=14, v_segments=10, radius=0.20)
            orb = _new_mesh_obj(coll, f"SHRINE_Lantern_{realm}", bm_orb, mat=glow, smooth=True)
            off_x = 0.0 if realm == 1 else 0.34
            orb.location = center + rt * off_x + fw * 0.16 + Vector((0, 0, 1.16))
        else:
            # Framed bronze medallion bezel + glowing realm sigil on front face
            bm_bez = bmesh.new()
            _add_ring_mesh(bm_bez, r_in=0.20, r_out=0.265, h=0.07, segs=16, z0=0.0)
            bez = _new_mesh_obj(coll, f"SHRINE_Bezel_{realm}", bm_bez, mat=pal["gate_metal"], smooth=True)
            bez.location = center + fw * 0.16 + Vector((0, 0, crest_z))
            bez.rotation_euler = (math.radians(-90), 0, rot_z)

            bm_sig = bmesh.new()
            bmesh.ops.create_cone(bm_sig, cap_ends=True, segments=14, radius1=0.195, radius2=0.195, depth=0.055)
            sig = _new_mesh_obj(coll, f"SHRINE_Crest_{realm}", bm_sig, mat=glow, smooth=True)
            sig.location = center + fw * 0.18 + Vector((0, 0, crest_z))
            sig.rotation_euler = (math.radians(-90), 0, rot_z)


def make_sector_masonry(
    coll,
    sector_idx: int,
    a_start: float,
    a_end: float,
    r_in: float,
    r_out: float,
    z0: float,
    height: float,
    mat,
    pal: dict,
    edition: str,
):
    """Builds detailed mid-sector relief for BOTH editions:
    - Spuknacht: 2-tier coursed gothic flagstones + carved pointed-arch tracery rib + iron border inlay.
    - Blutnacht: recessed obsidian plates + anatomical fused vertebral spine + sweeping curved ribcage."""
    rng = random.Random(500 + sector_idx * 91)
    span = a_end - a_start

    if edition == "adult":
        # 2 concentric rings of 3 dark beveled chitin slabs (separated by blood channels!)
        r_mid = (r_in + r_out) * 0.5
        for ring_i, (ra, rb, n_blk) in enumerate([(r_in, r_mid - 0.10, 3), (r_mid + 0.10, r_out, 3)]):
            gap_edge = math.radians(2.2)
            sub_span = (span - 2 * gap_edge) / n_blk
            for b in range(n_blk):
                ba0 = a_start + gap_edge + b * sub_span
                ba1 = ba0 + sub_span
                bh = height + rng.uniform(-0.016, 0.022)
                make_sector_wedge(
                    coll, f"SECTOR_Block_{sector_idx}_{ring_i}_{b}",
                    ba0, ba1, ra, rb, z0, bh, mat, segs=4, gap_rad=math.radians(0.8), bevel_r=0.06,
                )

        # FUSED H.R. GIGER ANATOMICAL SPINE & RIBCAGE
        mid_ang = (a_start + a_end) * 0.5
        # 1. Central radial vertebral spine anchored into biomechanical sockets at both ends
        spine_pts = []
        for s in range(20):
            t = s / 19.0
            r = (r_in + 0.16) + t * ((r_out - r_in) - 0.32)
            zz = z0 + height + 0.10 + 0.11 * math.sin(t * math.pi)
            sx, sy = _xy(r, mid_ang)
            spine_pts.append((sx, sy, zz))
        make_corrugated_tube(
            coll, f"GIGER_SpineCore_{sector_idx}", spine_pts,
            base_radius=0.175, rib_amp=0.052, rib_freq=9.0, mat=pal["giger_bone"], ring_segs=10, taper_ends=0.68,
        )
        # Flared bone-socket anchor collars at inner & outer spine roots
        for end_i, r_sock in enumerate((r_in + 0.22, r_out - 0.22)):
            sx, sy = _xy(r_sock, mid_ang)
            bm_sk = bmesh.new()
            bmesh.ops.create_cone(bm_sk, cap_ends=True, segments=10, radius1=0.30, radius2=0.20, depth=0.18, matrix=Matrix.Translation((0, 0, 0.09)))
            sk = _new_mesh_obj(coll, f"GIGER_SpineSocket_{sector_idx}_{end_i}", bm_sk, mat=pal["giger_tube"], smooth=True)
            sk.location = (sx, sy, z0 + height - 0.01)

        # 2. 5 pairs of sweeping curved organic ribs branching bilaterally off the central spine!
        for k in range(5):
            t = (k + 0.65) / 5.3
            r_root = (r_in + 0.25) + t * ((r_out - r_in) - 0.55)
            z_root = z0 + height + 0.14 + 0.08 * math.sin(t * math.pi)
            for side in (-1.0, 1.0):
                # Rib sweeps outward & forward in a smooth biomechanical curve down into the outer blood-fissure
                a_mid = mid_ang + side * math.radians(10.5 + k * 1.1)
                a_tip = mid_ang + side * math.radians(21.5 + k * 0.9)
                r_mid_rib = r_root + 0.22
                r_tip_rib = min(r_out - 0.12, r_root + 0.42)
                p0 = Vector((*_xy(r_root, mid_ang), z_root))
                p1 = Vector((*_xy(r_mid_rib, a_mid), z_root + 0.22))
                p2 = Vector((*_xy(r_tip_rib, a_tip), z0 + height - 0.01))
                make_giger_rib_arch(
                    coll, f"GIGER_SectorRib_{sector_idx}_{k}_{int(side)}",
                    p0, p1, p2, r_base=0.105, r_tip=0.036, mat=pal["giger_bone"], steps=12, pulse_amp=0.16,
                )

        # 3. Low recessed twin biomechanical conduit manifolds hugging the inner & outer stone margins
        for r_arc, tube_r, freq in [(r_in + 0.32, 0.10, 20.0), (r_out - 0.30, 0.11, 24.0)]:
            pts = []
            for k in range(24):
                t = k / 23.0
                ang = (a_start + math.radians(5.0)) + t * (span - math.radians(10.0))
                zz = z0 + height + 0.025 + 0.035 * math.sin(t * math.pi)
                pts.append((*_xy(r_arc, ang), zz))
            make_corrugated_tube(
                coll, f"GIGER_Manifold_{sector_idx}_{r_arc:.1f}", pts,
                tube_r, tube_r * 0.24, freq, pal["giger_tube"], ring_segs=8, taper_ends=0.65,
            )

    else:
        # SPUKNACHT (12+ · GOTHIC CRYPT): Coursed masonry + carved gothic lancet-arch tracery + iron bands!
        # 1. Two staggered courses of weathered beveled gothic flagstones
        r_mid = (r_in + r_out) * 0.51
        for ring_i, (ra, rb, n_blk) in enumerate([(r_in, r_mid - 0.08, 3), (r_mid + 0.08, r_out, 5)]):
            gap_edge = math.radians(2.1)
            sub_span = (span - 2 * gap_edge) / n_blk
            for b in range(n_blk):
                ba0 = a_start + gap_edge + b * sub_span
                ba1 = ba0 + sub_span
                bh = height + rng.uniform(-0.015, 0.020)
                make_sector_wedge(
                    coll, f"SECTOR_Block_{sector_idx}_{ring_i}_{b}",
                    ba0, ba1, ra, rb, z0, bh, mat, segs=3, gap_rad=math.radians(0.65), bevel_r=0.055,
                )

        # 2. Flush-embedded carved gothic stone lancet-arch moldings (smooth architectural Bezier ribs, zero floating kink!)
        mid_ang = (a_start + a_end) * 0.5
        p_apex = Vector((*_xy(r_in + 0.34, mid_ang), z0 + height + 0.045))
        for side in (-1.0, 1.0):
            p_base = Vector((*_xy(r_out - 0.20, mid_ang + side * math.radians(21.5)), z0 + height + 0.032))
            p_ctrl = Vector((*_xy(r_mid + 0.15, mid_ang + side * math.radians(17.5)), z0 + height + 0.052))
            pts = []
            for s in range(20):
                t = s / 19.0
                p = (1 - t) ** 2 * p_base + 2 * (1 - t) * t * p_ctrl + t ** 2 * p_apex
                pts.append((p.x, p.y, p.z))
            # Build clean flat-seated chamfered stone molding along the arch curve
            bm_arch = bmesh.new()
            rings = []
            for idx, pt in enumerate(pts):
                pv = Vector(pt)
                tang = (Vector(pts[min(len(pts) - 1, idx + 1)]) - Vector(pts[max(0, idx - 1)])).normalized()
                perp = Vector((-tang.y, tang.x, 0.0)).normalized()
                w_bot, w_top, mh = 0.095, 0.058, 0.075
                rings.append([
                    bm_arch.verts.new(pv - perp * w_bot + Vector((0, 0, -0.02))),
                    bm_arch.verts.new(pv + perp * w_bot + Vector((0, 0, -0.02))),
                    bm_arch.verts.new(pv + perp * w_top + Vector((0, 0, mh))),
                    bm_arch.verts.new(pv - perp * w_top + Vector((0, 0, mh))),
                ])
            for i in range(len(rings) - 1):
                r0, r1 = rings[i], rings[i + 1]
                for k in range(4):
                    kn = (k + 1) % 4
                    bm_arch.faces.new((r0[k], r0[kn], r1[kn], r1[k]))
            bm_arch.faces.new(list(reversed(rings[0])))
            bm_arch.faces.new(rings[-1])
            _new_mesh_obj(coll, f"GOTHIC_ArchRib_{sector_idx}_{int(side)}", bm_arch, mat=pal["giger_bone"], smooth=False)

        # Carved apex keystone cap where the two lancet arches meet
        bm_ks = bmesh.new()
        bmesh.ops.create_cone(bm_ks, cap_ends=True, segments=6, radius1=0.16, radius2=0.11, depth=0.13, matrix=Matrix.Translation((0, 0, 0.065)))
        ks = _new_mesh_obj(coll, f"GOTHIC_ApexKeystone_{sector_idx}", bm_ks, mat=pal["gate_metal"], smooth=False)
        ks.location = (p_apex.x, p_apex.y, z0 + height + 0.01)

        # 3. Recessed dark wrought-iron arc band + central bronze gothic rose medallion
        arc_pts = []
        for k in range(20):
            t = k / 19.0
            ang = (a_start + math.radians(5.0)) + t * (span - math.radians(10.0))
            arc_pts.append((*_xy(r_mid, ang), z0 + height + 0.032))
        make_corrugated_tube(
            coll, f"GOTHIC_IronBand_{sector_idx}", arc_pts,
            base_radius=0.044, rib_amp=0.004, rib_freq=10.0, mat=pal["trim_metal"], ring_segs=8, taper_ends=0.75,
        )
        rx, ry = _xy(r_mid, mid_ang)
        bm_ros = bmesh.new()
        _add_ring_mesh(bm_ros, r_in=0.22, r_out=0.35, h=0.082, segs=12, z0=0.0)
        bmesh.ops.create_cone(bm_ros, cap_ends=True, segments=8, radius1=0.15, radius2=0.06, depth=0.11, matrix=Matrix.Translation((0, 0, 0.055)))
        ros = _new_mesh_obj(coll, f"GOTHIC_Rosette_{sector_idx}", bm_ros, mat=pal["gate_metal"], smooth=False)
        ros.location = (rx, ry, z0 + height + 0.015)


def make_central_gate(coll, base_z: float, pal: dict, edition: str):
    """Builds the hero centerpiece at (0, 0) + perimeter frame:
    - Clean clearance around Gate Threshold stone (r_out=1.90 so tile 85 at r=2.35 sits cleanly outside!)
    - Non-overlapping radial seal wheel (`GATE_SealSpoke` starts at hub boss r=0.26 — ZERO z-fighting!)
    - Spuknacht: Ornate carved bronze/iron gothic gate pillars with connecting pointed arches + masonry parapet rim.
    - Blutnacht: Monumental Giger rib-dome iris + braided conduits + biomechanical outer claws."""
    # 1. Deep glowing abyssal portal floor (kept as dedicated node `PORTAL_Floor` for Three.js Host portal!)
    bm_disc = bmesh.new()
    bmesh.ops.create_cone(bm_disc, cap_ends=True, segments=48, radius1=1.58, radius2=1.58, depth=0.05,
                          matrix=Matrix.Translation((0, 0, base_z + 0.025)))
    _new_mesh_obj(coll, "PORTAL_Floor", bm_disc, mat=pal["portal_glow"], smooth=True)

    # 2. Carved occult seal wheel inside the portal well (non-overlapping central hub + 6 distinct radial spokes!)
    bm_hub = bmesh.new()
    bmesh.ops.create_cone(bm_hub, cap_ends=True, segments=24, radius1=0.34, radius2=0.28, depth=0.14,
                          matrix=Matrix.Translation((0, 0, base_z + 0.11)))
    _new_mesh_obj(coll, "GATE_SealHub", bm_hub, mat=pal["gate_metal"], smooth=True)

    for k in range(6):
        a = (k / 6.0) * math.tau
        bm_sp = bmesh.new()
        # Start cleanly outside hub (r=0.30..1.38) -> zero overlapping geometry at origin!
        bmesh.ops.create_cube(
            bm_sp, size=1.0,
            matrix=Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((0.84, 0, base_z + 0.125)) @ Matrix.Diagonal((1.06, 0.13, 0.075, 1.0)),
        )
        _new_mesh_obj(coll, f"GATE_SealSpoke_{k}", bm_sp, mat=pal["giger_bone"] if edition == "adult" else pal["gate_metal"], smooth=(edition == "adult"))

    pts_seal = [(0.92 * math.cos(i / 48 * math.tau), 0.92 * math.sin(i / 48 * math.tau), base_z + 0.155) for i in range(49)]
    make_corrugated_tube(
        coll, "GATE_SealRing", pts_seal,
        0.078, 0.022 if edition == "adult" else 0.008, 24.0,
        pal["giger_bone"] if edition == "adult" else pal["gate_metal"], ring_segs=10,
    )

    # 3. Stepped circular well rim (r_in=1.55, r_out=1.92 -> clears Gate Threshold stone at r=2.35!)
    bm_rim = bmesh.new()
    h = 0.44 if edition == "adult" else 0.36
    _add_ring_mesh(bm_rim, r_in=1.55, r_out=1.91, h=h, segs=48, z0=base_z)
    _add_ring_mesh(bm_rim, r_in=1.92, r_out=2.03, h=0.14, segs=48, z0=base_z)
    _new_mesh_obj(coll, "GATE_WellRim", bm_rim, mat=pal["gate_metal"], smooth=True)

    if edition == "adult":
        # H.R. GIGER BIOMECHANICAL CENTERPIECE
        for ring_r, ring_z, tube_r, freq in [(1.88, base_z + 0.48, 0.13, 36.0), (1.58, base_z + 0.46, 0.10, 42.0)]:
            pts = [(ring_r * math.cos(i / 64 * math.tau), ring_r * math.sin(i / 64 * math.tau),
                    ring_z + 0.035 * math.sin(i / 64 * 12.0 * math.tau)) for i in range(65)]
            make_corrugated_tube(coll, f"GATE_GigerCollar_{ring_r:.2f}", pts, tube_r, tube_r * 0.26, freq, pal["giger_tube"], ring_segs=10)

        # 11 monumental interlocking skeletal rib-buttresses (open entrance at 12 o'clock / +90 deg!)
        for k in range(12):
            a = (k / 12.0) * math.tau
            if abs(((a - math.pi * 0.5 + math.pi) % math.tau) - math.pi) < 0.28:
                continue
            p0 = Vector((2.24 * math.cos(a), 2.24 * math.sin(a), base_z + 0.08))
            p1 = Vector((1.95 * math.cos(a), 1.95 * math.sin(a), base_z + 1.52))
            p2 = Vector((1.18 * math.cos(a + 0.14), 1.18 * math.sin(a + 0.14), base_z + 1.32))
            make_giger_rib_arch(coll, f"GATE_GigerRib_{k}", p0, p1, p2, 0.15, 0.042, pal["giger_bone"], steps=16)

        # 6 sweeping biomechanical spoke-rails flanking the 6 spokes
        for sp in range(6):
            ang = math.radians(-120.0 + sp * 60.0)
            for side in (-1.0, 1.0):
                perp = Vector((math.sin(ang), math.cos(ang), 0.0)) * (side * 0.56)
                pts = []
                for s in range(24):
                    t = s / 23.0
                    r = 4.25 + t * 3.65
                    z = base_z + 0.16 + 0.06 * math.sin(t * math.pi)
                    pts.append((r * math.cos(ang) + perp.x, -r * math.sin(ang) + perp.y, z))
                make_corrugated_tube(coll, f"GIGER_SpokeSpine_{sp}_{int(side)}", pts, 0.10, 0.026, 16.0, pal["giger_tube"], ring_segs=8, taper_ends=0.72)

        # Outer corrugated biomechanical perimeter frame + 24 curved rib-claws
        outer_pts = [(10.35 * math.cos(i / 96 * math.tau), 10.35 * math.sin(i / 96 * math.tau),
                      base_z + 0.36 + 0.05 * math.sin(i / 96 * 24.0 * math.tau)) for i in range(97)]
        make_corrugated_tube(coll, "GIGER_OuterConduit", outer_pts, 0.24, 0.055, 64.0, pal["giger_tube"], ring_segs=10)
        for k in range(24):
            a = (k / 24.0) * math.tau
            p0 = Vector((10.85 * math.cos(a), 10.85 * math.sin(a), base_z - 0.10))
            p1 = Vector((10.55 * math.cos(a), 10.55 * math.sin(a), base_z + 0.80))
            p2 = Vector((9.88 * math.cos(a), 9.88 * math.sin(a), base_z + 0.35))
            make_giger_rib_arch(coll, f"GIGER_OuterRib_{k}", p0, p1, p2, 0.135, 0.038, pal["giger_bone"], steps=10)

    else:
        # SPUKNACHT GOTHIC CENTERPIECE: 11 beveled gothic lantern pillars + connecting iron pointed arches!
        pillar_angles = []
        for k in range(12):
            a = (k / 12.0) * math.tau
            if abs(((a - math.pi * 0.5 + math.pi) % math.tau) - math.pi) < 0.28:
                continue
            pillar_angles.append(a)
            bm_p = bmesh.new()
            # Stepped octagonal plinth, fluted shaft, capital collar, spire finial
            bmesh.ops.create_cone(bm_p, cap_ends=True, segments=8, radius1=0.19, radius2=0.16, depth=0.16, matrix=Matrix.Translation((0, 0, 0.08)))
            bmesh.ops.create_cone(bm_p, cap_ends=True, segments=8, radius1=0.13, radius2=0.115, depth=0.66, matrix=Matrix.Translation((0, 0, 0.49)))
            bmesh.ops.create_cone(bm_p, cap_ends=True, segments=8, radius1=0.17, radius2=0.15, depth=0.12, matrix=Matrix.Translation((0, 0, 0.88)))
            bmesh.ops.create_cone(bm_p, cap_ends=True, segments=6, radius1=0.14, radius2=0.018, depth=0.34, matrix=Matrix.Translation((0, 0, 1.11)))
            p_obj = _new_mesh_obj(coll, f"GATE_GothicPillar_{k}", bm_p, mat=pal["gate_metal"], smooth=False)
            p_obj.location = (1.76 * math.cos(a), 1.76 * math.sin(a), base_z + 0.36)

        # Wrought-iron gothic arch railings connecting adjacent pillars (skipping the 12:00 doorway!)
        for i in range(len(pillar_angles)):
            a0 = pillar_angles[i]
            a1 = pillar_angles[(i + 1) % len(pillar_angles)]
            diff = (a1 - a0) % math.tau
            if diff > 0.75:  # skip the open 12 o'clock entrance gap!
                continue
            am = a0 + diff * 0.5
            p0 = Vector((1.76 * math.cos(a0), 1.76 * math.sin(a0), base_z + 0.92))
            p1 = Vector((1.76 * math.cos(am), 1.76 * math.sin(am), base_z + 1.24))
            p2 = Vector((1.76 * math.cos(a1), 1.76 * math.sin(a1), base_z + 0.92))
            make_giger_rib_arch(coll, f"GATE_GothicArch_{i}", p0, p1, p2, 0.045, 0.045, pal["trim_metal"], steps=10, pulse_amp=0.0)

        # 6 forged iron spoke curb rails flanking the 6 spoke channels
        for sp in range(6):
            ang = math.radians(-120.0 + sp * 60.0)
            for side in (-1.0, 1.0):
                perp = Vector((math.sin(ang), math.cos(ang), 0.0)) * (side * 0.54)
                pts = []
                for s in range(16):
                    t = s / 15.0
                    r = 4.25 + t * 3.55
                    z = base_z + 0.145
                    pts.append((r * math.cos(ang) + perp.x, -r * math.sin(ang) + perp.y, z))
                make_corrugated_tube(coll, f"GOTHIC_SpokeRail_{sp}_{int(side)}", pts, 0.055, 0.004, 8.0, pal["trim_metal"], ring_segs=8, taper_ends=0.82)

        # Carved 36-block stone parapet outer rim + 12 forged bronze/iron perimeter clasps (replaces smooth tube!)
        n_parapet = 36
        step_ang = math.tau / n_parapet
        for k in range(n_parapet):
            a0 = k * step_ang
            a1 = (k + 1) * step_ang
            make_sector_wedge(
                coll, f"GOTHIC_Parapet_{k:02d}",
                a0, a1, 10.02, 10.62, base_z - 0.06, 0.52,
                pal["giger_bone"], segs=2, gap_rad=math.radians(0.45), bevel_r=0.06,
            )
        for k in range(12):
            a = math.radians(-120.0 + k * 30.0)
            cx, cy = _xy(10.34, a)
            bm_c = bmesh.new()
            bmesh.ops.create_cube(bm_c, size=1.0, matrix=Matrix.Translation((0, 0, 0.28)) @ Matrix.Diagonal((0.70, 0.24, 0.56, 1.0)))
            bmesh.ops.create_uvsphere(bm_c, u_segments=10, v_segments=8, radius=0.09, matrix=Matrix.Translation((0, 0, 0.58)))
            c_obj = _new_mesh_obj(coll, f"GOTHIC_RimClasp_{k:02d}", bm_c, mat=pal["gate_metal"] if k % 2 == 0 else pal["trim_metal"])
            c_obj.location = (cx, cy, base_z - 0.02)
            c_obj.rotation_euler = (0, 0, -a)
