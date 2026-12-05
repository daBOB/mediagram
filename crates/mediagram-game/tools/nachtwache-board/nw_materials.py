"""Procedural PBR materials for Nachtwache's two 3D board editions:
- Spuknacht (12+ · Gothic Crypt): Deep moonlit weathered limestone, dark mossy mortar,
  forged wrought iron, patinated antique bronze, atmospheric realm-stained stone.
- Blutnacht (18+ · H.R. Giger Biomechanical): Wet obsidian-chitin plates with organic
  cellular micro-relief (no repeating corduroy wave stripes on stones!), skeletal bone-chrome
  ribs, corrugated dark-steel conduits, glossy arterial crimson fissure pools.
"""

import bpy
from board_data import REALM_COLORS_HEX, hex_to_linear_rgba


def _clear_and_principled(name: str):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat, nt, bsdf, out


def _obj_coord(nt):
    tc = nt.nodes.new("ShaderNodeTexCoord")
    return tc.outputs["Object"]


def make_table_mat(edition: str):
    mat, nt, bsdf, _ = _clear_and_principled(f"MAT_Table_{edition}")
    coord = _obj_coord(nt)
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 3.0
    noise.inputs["Detail"].default_value = 8.0
    nt.links.new(coord, noise.inputs["Vector"])

    ramp = nt.nodes.new("ShaderNodeValToRGB")
    if edition == "adult":
        ramp.color_ramp.elements[0].color = (0.005, 0.004, 0.006, 1.0)
        ramp.color_ramp.elements[1].color = (0.015, 0.010, 0.012, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.78
    else:
        ramp.color_ramp.elements[0].color = (0.010, 0.011, 0.015, 1.0)
        ramp.color_ramp.elements[1].color = (0.024, 0.022, 0.026, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.80
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.10
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_giger_chitin_mat(
    name: str,
    bone_tint=(0.24, 0.23, 0.21, 1.0),
    crevice_tint=(0.010, 0.005, 0.007, 1.0),
    metallic=0.38,
    rough=0.28,
    coat=0.68,
    bump_strength=0.34,
    cell_scale=6.5,
    striated=False,
):
    """H.R. Giger obsidian-chitin & skeletal chrome shader.
    - When `striated=False` (stones & slabs): organic distorted Voronoi + multi-octave fBM
      noise + AO edge-wear produces authentic wet biomechanical carapace with ZERO repetitive
      diagonal corduroy stripes.
    - When `striated=True` (ribs, spine & corrugated conduits): blends subtle anatomical wave
      striations into the bump & AO wear."""
    mat, nt, bsdf, _ = _clear_and_principled(name)
    coord = _obj_coord(nt)

    ao = nt.nodes.new("ShaderNodeAmbientOcclusion")
    ao.samples = 16
    ao.inputs["Distance"].default_value = 0.65

    # Low-frequency macro blotch so adjacent stones never look uniform
    macro = nt.nodes.new("ShaderNodeTexNoise")
    macro.inputs["Scale"].default_value = 1.6
    macro.inputs["Detail"].default_value = 5.0
    macro.inputs["Roughness"].default_value = 0.55
    nt.links.new(coord, macro.inputs["Vector"])

    # Fine organic chitin grain
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = cell_scale * 1.4
    noise.inputs["Detail"].default_value = 11.0
    noise.inputs["Roughness"].default_value = 0.68
    noise.inputs["Distortion"].default_value = 0.45
    nt.links.new(coord, noise.inputs["Vector"])

    # Cellular biomechanical fracture lines
    vor = nt.nodes.new("ShaderNodeTexVoronoi")
    vor.feature = "DISTANCE_TO_EDGE"
    vor.inputs["Scale"].default_value = cell_scale
    nt.links.new(coord, vor.inputs["Vector"])

    # Blend AO with macro + fine variation for bone-highlight on ridges and blood-black in crevices
    m_var = nt.nodes.new("ShaderNodeMath")
    m_var.operation = "MULTIPLY"
    nt.links.new(macro.outputs["Fac"], m_var.inputs[0])
    nt.links.new(noise.outputs["Fac"], m_var.inputs[1])

    m_ao = nt.nodes.new("ShaderNodeMath")
    m_ao.operation = "MULTIPLY"
    nt.links.new(ao.outputs["AO"], m_ao.inputs[0])
    nt.links.new(m_var.outputs["Value"], m_ao.inputs[1])

    # Lift range cleanly so raised bone ridges catch specular light
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.08
    ramp.color_ramp.elements[0].color = crevice_tint
    el_mid = ramp.color_ramp.elements.new(0.32)
    el_mid.color = (
        crevice_tint[0] * 0.45 + bone_tint[0] * 0.55,
        crevice_tint[1] * 0.45 + bone_tint[1] * 0.55,
        crevice_tint[2] * 0.45 + bone_tint[2] * 0.55,
        1.0,
    )
    ramp.color_ramp.elements[2].position = 0.68
    ramp.color_ramp.elements[2].color = bone_tint
    nt.links.new(m_ao.outputs["Value"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])

    bsdf.inputs["Metallic"].default_value = metallic
    r_map = nt.nodes.new("ShaderNodeMapRange")
    r_map.inputs["To Min"].default_value = max(0.08, rough - 0.10)
    r_map.inputs["To Max"].default_value = min(0.75, rough + 0.22)
    nt.links.new(noise.outputs["Fac"], r_map.inputs["Value"])
    nt.links.new(r_map.outputs["Result"], bsdf.inputs["Roughness"])

    bsdf.inputs["Coat Weight"].default_value = coat
    bsdf.inputs["Coat Roughness"].default_value = 0.11

    # Bump height: organic Voronoi pores + fine grain (plus subtle ribs only for striated parts)
    vor_clamp = nt.nodes.new("ShaderNodeMapRange")
    vor_clamp.inputs["From Min"].default_value = 0.0
    vor_clamp.inputs["From Max"].default_value = 0.28
    vor_clamp.inputs["To Min"].default_value = 0.0
    vor_clamp.inputs["To Max"].default_value = 1.0
    nt.links.new(vor.outputs["Distance"], vor_clamp.inputs["Value"])

    m1 = nt.nodes.new("ShaderNodeMath")
    m1.operation = "MULTIPLY"
    nt.links.new(vor_clamp.outputs["Result"], m1.inputs[0])
    nt.links.new(noise.outputs["Fac"], m1.inputs[1])

    height_out = m1.outputs["Value"]
    if striated:
        wave = nt.nodes.new("ShaderNodeTexWave")
        wave.wave_type = "RINGS"
        wave.rings_direction = "SPHERICAL"
        wave.inputs["Scale"].default_value = cell_scale * 0.55
        wave.inputs["Distortion"].default_value = 6.5
        wave.inputs["Detail"].default_value = 5.0
        nt.links.new(coord, wave.inputs["Vector"])

        m2 = nt.nodes.new("ShaderNodeMix")
        m2.data_type = "FLOAT"
        m2.inputs["Factor"].default_value = 0.35
        nt.links.new(m1.outputs["Value"], m2.inputs["A"])
        nt.links.new(wave.outputs["Fac"], m2.inputs["B"])
        height_out = m2.outputs["Result"]

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = bump_strength
    bump.inputs["Distance"].default_value = 0.05
    nt.links.new(height_out, bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_gothic_stone_mat(name: str, tint_rgba, moss_factor=0.26, rough=0.78, bump_strength=0.42, scale=4.2):
    """Deep moonlit weathered gothic limestone with carved grain, dark mortar crevices & moss."""
    mat, nt, bsdf, _ = _clear_and_principled(name)
    coord = _obj_coord(nt)

    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = scale
    noise.inputs["Detail"].default_value = 11.0
    noise.inputs["Roughness"].default_value = 0.68
    noise.inputs["Distortion"].default_value = 0.25
    nt.links.new(coord, noise.inputs["Vector"])

    fine = nt.nodes.new("ShaderNodeTexNoise")
    fine.inputs["Scale"].default_value = scale * 4.2
    fine.inputs["Detail"].default_value = 8.0
    fine.inputs["Roughness"].default_value = 0.72
    nt.links.new(coord, fine.inputs["Vector"])

    vor = nt.nodes.new("ShaderNodeTexVoronoi")
    vor.feature = "DISTANCE_TO_EDGE"
    vor.inputs["Scale"].default_value = scale * 0.65
    nt.links.new(coord, vor.inputs["Vector"])

    ao = nt.nodes.new("ShaderNodeAmbientOcclusion")
    ao.samples = 16
    ao.inputs["Distance"].default_value = 0.75

    # Rich dark-to-weathered stone gradient (no washed-out pastel highlights)
    dark = (tint_rgba[0] * 0.16, tint_rgba[1] * 0.16, tint_rgba[2] * 0.18, 1.0)
    light = (
        min(0.85, tint_rgba[0] * 0.85 + 0.025),
        min(0.85, tint_rgba[1] * 0.85 + 0.025),
        min(0.88, tint_rgba[2] * 0.85 + 0.032),
        1.0,
    )
    mix_col = nt.nodes.new("ShaderNodeMix")
    mix_col.data_type = "RGBA"
    mix_col.inputs["A"].default_value = dark
    mix_col.inputs["B"].default_value = light
    nt.links.new(noise.outputs["Fac"], mix_col.inputs["Factor"])

    # Darken Voronoi hairline cracks subtly
    crack_ramp = nt.nodes.new("ShaderNodeValToRGB")
    crack_ramp.color_ramp.elements[0].position = 0.0
    crack_ramp.color_ramp.elements[0].color = (0.35, 0.35, 0.38, 1.0)
    crack_ramp.color_ramp.elements[1].position = 0.09
    crack_ramp.color_ramp.elements[1].color = (1.0, 1.0, 1.0, 1.0)
    nt.links.new(vor.outputs["Distance"], crack_ramp.inputs["Fac"])

    crack_mix = nt.nodes.new("ShaderNodeMix")
    crack_mix.data_type = "RGBA"
    crack_mix.blend_type = "MULTIPLY"
    crack_mix.inputs["Factor"].default_value = 0.65
    nt.links.new(mix_col.outputs["Result"], crack_mix.inputs["A"])
    nt.links.new(crack_ramp.outputs["Color"], crack_mix.inputs["B"])

    # Strong AO darkening inside recessed moldings and stone joints
    ao_mix = nt.nodes.new("ShaderNodeMix")
    ao_mix.data_type = "RGBA"
    ao_mix.blend_type = "MULTIPLY"
    ao_mix.inputs["Factor"].default_value = 0.80
    nt.links.new(crack_mix.outputs["Result"], ao_mix.inputs["A"])
    nt.links.new(ao.outputs["Color"], ao_mix.inputs["B"])

    if moss_factor > 0:
        moss_noise = nt.nodes.new("ShaderNodeTexNoise")
        moss_noise.inputs["Scale"].default_value = 5.5
        moss_noise.inputs["Detail"].default_value = 7.0
        nt.links.new(coord, moss_noise.inputs["Vector"])

        # Concentrate moss slightly into AO crevices
        inv_ao = nt.nodes.new("ShaderNodeMath")
        inv_ao.operation = "SUBTRACT"
        inv_ao.inputs[0].default_value = 1.15
        nt.links.new(ao.outputs["AO"], inv_ao.inputs[1])

        m_mul = nt.nodes.new("ShaderNodeMath")
        m_mul.operation = "MULTIPLY"
        nt.links.new(moss_noise.outputs["Fac"], m_mul.inputs[0])
        nt.links.new(inv_ao.outputs["Value"], m_mul.inputs[1])

        m_ramp = nt.nodes.new("ShaderNodeValToRGB")
        m_ramp.color_ramp.elements[0].position = 0.48
        m_ramp.color_ramp.elements[0].color = (0, 0, 0, 1)
        m_ramp.color_ramp.elements[1].position = 0.72
        m_ramp.color_ramp.elements[1].color = (moss_factor, moss_factor, moss_factor, 1)
        nt.links.new(m_mul.outputs["Value"], m_ramp.inputs["Fac"])

        moss_mix = nt.nodes.new("ShaderNodeMix")
        moss_mix.data_type = "RGBA"
        moss_mix.inputs["B"].default_value = (0.025, 0.068, 0.028, 1.0)
        nt.links.new(m_ramp.outputs["Color"], moss_mix.inputs["Factor"])
        nt.links.new(ao_mix.outputs["Result"], moss_mix.inputs["A"])
        nt.links.new(moss_mix.outputs["Result"], bsdf.inputs["Base Color"])
    else:
        nt.links.new(ao_mix.outputs["Result"], bsdf.inputs["Base Color"])

    # Vary roughness across damp/dry patches
    r_map = nt.nodes.new("ShaderNodeMapRange")
    r_map.inputs["To Min"].default_value = max(0.35, rough - 0.16)
    r_map.inputs["To Max"].default_value = min(0.95, rough + 0.12)
    nt.links.new(noise.outputs["Fac"], r_map.inputs["Value"])
    nt.links.new(r_map.outputs["Result"], bsdf.inputs["Roughness"])

    # Multi-scale stone bump (macro pitting + fine grit + Voronoi cracks)
    m_b = nt.nodes.new("ShaderNodeMath")
    m_b.operation = "MULTIPLY"
    nt.links.new(noise.outputs["Fac"], m_b.inputs[0])
    nt.links.new(fine.outputs["Fac"], m_b.inputs[1])

    m_c = nt.nodes.new("ShaderNodeMix")
    m_c.data_type = "FLOAT"
    m_c.inputs["Factor"].default_value = 0.35
    nt.links.new(m_b.outputs["Value"], m_c.inputs["A"])
    nt.links.new(crack_ramp.outputs["Color"], m_c.inputs["B"])

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = bump_strength
    bump.inputs["Distance"].default_value = 0.055
    nt.links.new(m_c.outputs["Result"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_forged_metal_mat(name: str, base_rgba, patina_rgba, metallic=0.86, rough=0.34, bump_strength=0.22):
    """Patinated antique bronze or hammered wrought iron for gothic crypt trim & gate."""
    mat, nt, bsdf, _ = _clear_and_principled(name)
    coord = _obj_coord(nt)

    ao = nt.nodes.new("ShaderNodeAmbientOcclusion")
    ao.samples = 16
    ao.inputs["Distance"].default_value = 0.5

    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 10.0
    noise.inputs["Detail"].default_value = 9.0
    noise.inputs["Roughness"].default_value = 0.6
    nt.links.new(coord, noise.inputs["Vector"])

    # Crevices collect dark patina / verdigris
    mix_col = nt.nodes.new("ShaderNodeMix")
    mix_col.data_type = "RGBA"
    mix_col.inputs["A"].default_value = patina_rgba
    mix_col.inputs["B"].default_value = base_rgba
    nt.links.new(ao.outputs["AO"], mix_col.inputs["Factor"])
    nt.links.new(mix_col.outputs["Result"], bsdf.inputs["Base Color"])

    bsdf.inputs["Metallic"].default_value = metallic
    r_map = nt.nodes.new("ShaderNodeMapRange")
    r_map.inputs["To Min"].default_value = max(0.14, rough - 0.12)
    r_map.inputs["To Max"].default_value = min(0.85, rough + 0.20)
    nt.links.new(noise.outputs["Fac"], r_map.inputs["Value"])
    nt.links.new(r_map.outputs["Result"], bsdf.inputs["Roughness"])

    bump = nt.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = bump_strength
    bump.inputs["Distance"].default_value = 0.03
    nt.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    nt.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return mat


def make_blood_pool_mat():
    """Glossy deep arterial crimson fluid pooling in the Giger fissures."""
    mat, nt, bsdf, _ = _clear_and_principled("MAT_BloodPool")
    coord = _obj_coord(nt)
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 2.6
    noise.inputs["Detail"].default_value = 6.0
    nt.links.new(coord, noise.inputs["Vector"])

    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.025, 0.001, 0.002, 1.0)
    ramp.color_ramp.elements[1].color = (0.16, 0.007, 0.009, 1.0)
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])

    bsdf.inputs["Roughness"].default_value = 0.05
    bsdf.inputs["Coat Weight"].default_value = 1.0
    bsdf.inputs["Coat Roughness"].default_value = 0.02
    bsdf.inputs["Emission Color"].default_value = (0.28, 0.010, 0.014, 1.0)
    bsdf.inputs["Emission Strength"].default_value = 0.42
    return mat


def make_emissive_mat(name: str, hex_col: str, strength: float = 2.2, metallic: float = 0.35, rough: float = 0.26):
    mat, nt, bsdf, _ = _clear_and_principled(name)
    col = hex_to_linear_rgba(hex_col)
    bsdf.inputs["Base Color"].default_value = col
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Emission Color"].default_value = col
    bsdf.inputs["Emission Strength"].default_value = strength
    return mat


def make_palette(edition: str) -> dict:
    """Builds the complete material dictionary for 'teen' (Spuknacht) or 'adult' (Blutnacht H.R. Giger)."""
    pal = {}
    pal["table"] = make_table_mat(edition)

    if edition == "adult":
        pal["base_slab"] = make_giger_chitin_mat(
            "MAT_Giger_Base",
            bone_tint=(0.13, 0.12, 0.13, 1.0),
            crevice_tint=(0.008, 0.003, 0.005, 1.0),
            metallic=0.42, rough=0.28, coat=0.68, bump_strength=0.38, cell_scale=5.5, striated=False,
        )
        pal["giger_bone"] = make_giger_chitin_mat(
            "MAT_Giger_Bone",
            bone_tint=(0.35, 0.31, 0.27, 1.0),
            crevice_tint=(0.022, 0.008, 0.010, 1.0),
            metallic=0.34, rough=0.24, coat=0.78, bump_strength=0.45, cell_scale=9.5, striated=True,
        )
        pal["giger_tube"] = make_giger_chitin_mat(
            "MAT_Giger_Tube",
            bone_tint=(0.18, 0.19, 0.22, 1.0),
            crevice_tint=(0.010, 0.010, 0.014, 1.0),
            metallic=0.72, rough=0.22, coat=0.82, bump_strength=0.48, cell_scale=13.0, striated=True,
        )
        pal["fissure"] = make_blood_pool_mat()
        pal["neutral_stone"] = make_giger_chitin_mat(
            "MAT_Giger_InnerStone",
            bone_tint=(0.24, 0.22, 0.21, 1.0),
            crevice_tint=(0.018, 0.009, 0.011, 1.0),
            metallic=0.26, rough=0.30, coat=0.62, bump_strength=0.30, cell_scale=7.0, striated=False,
        )
        pal["inner_ring_stone"] = make_giger_chitin_mat(
            "MAT_Giger_InnerRingStone",
            bone_tint=(0.28, 0.25, 0.23, 1.0),
            crevice_tint=(0.032, 0.008, 0.010, 1.0),
            metallic=0.34, rough=0.26, coat=0.70, bump_strength=0.32, cell_scale=7.5, striated=False,
        )
        pal["gate_metal"] = make_giger_chitin_mat(
            "MAT_Giger_GateChrome",
            bone_tint=(0.29, 0.27, 0.25, 1.0),
            crevice_tint=(0.030, 0.005, 0.007, 1.0),
            metallic=0.76, rough=0.19, coat=0.88, bump_strength=0.42, cell_scale=11.0, striated=True,
        )
        pal["trim_metal"] = make_forged_metal_mat(
            "MAT_Adult_DarkIron",
            base_rgba=(0.14, 0.13, 0.14, 1.0),
            patina_rgba=(0.025, 0.006, 0.008, 1.0),
            metallic=0.82, rough=0.30, bump_strength=0.28,
        )
        pal["portal_glow"] = make_emissive_mat("MAT_PortalGlow_Adult", "#991b1b", strength=1.55, metallic=0.1, rough=0.18)
        pal["black_key_stone"] = make_giger_chitin_mat(
            "MAT_BlackKeyStone_Adult",
            bone_tint=(0.045, 0.045, 0.055, 1.0),
            crevice_tint=(0.004, 0.002, 0.003, 1.0),
            metallic=0.58, rough=0.20, coat=0.92, bump_strength=0.30, cell_scale=8.5, striated=False,
        )
        pal["black_hole_void"] = make_emissive_mat("MAT_BlackHole_Adult", "#1e0205", strength=0.35, metallic=0.0, rough=0.05)
        pal["black_hole_throat"] = make_emissive_mat("MAT_BlackHoleThroat_Adult", "#dc2626", strength=1.8, metallic=0.0, rough=0.15)
        pal["gate_threshold"] = make_emissive_mat("MAT_GateThreshold_Adult", "#ea580c", strength=0.85, metallic=0.62, rough=0.24)
        pal["emblem_gold"] = make_emissive_mat("MAT_Emblem_Adult", "#f87171", strength=1.35, metallic=0.50, rough=0.22)
        pal["spoke_rune"] = make_emissive_mat("MAT_SpokeRune_Adult", "#ef4444", strength=0.68, metallic=0.45, rough=0.30)
        pal["socket_dark"] = make_giger_chitin_mat(
            "MAT_SocketDark_Adult",
            bone_tint=(0.025, 0.010, 0.012, 1.0),
            crevice_tint=(0.004, 0.002, 0.003, 1.0),
            metallic=0.20, rough=0.55, coat=0.20, bump_strength=0.15, cell_scale=10.0, striated=False,
        )
    else:
        pal["base_slab"] = make_gothic_stone_mat("MAT_Gothic_Base", (0.048, 0.056, 0.076, 1.0), moss_factor=0.34, rough=0.82, bump_strength=0.45)
        pal["giger_bone"] = make_gothic_stone_mat("MAT_Gothic_Trim", (0.115, 0.125, 0.155, 1.0), moss_factor=0.22, rough=0.74, bump_strength=0.42)
        pal["giger_tube"] = make_forged_metal_mat(
            "MAT_Gothic_WroughtIron",
            base_rgba=(0.085, 0.090, 0.105, 1.0),
            patina_rgba=(0.020, 0.025, 0.030, 1.0),
            metallic=0.82, rough=0.44, bump_strength=0.28,
        )
        pal["fissure"] = make_gothic_stone_mat("MAT_Gothic_Fissure", (0.009, 0.012, 0.018, 1.0), moss_factor=0.38, rough=0.92, bump_strength=0.38)
        pal["neutral_stone"] = make_gothic_stone_mat("MAT_Gothic_InnerStone", (0.175, 0.180, 0.195, 1.0), moss_factor=0.16, rough=0.76, bump_strength=0.36)
        pal["inner_ring_stone"] = make_gothic_stone_mat("MAT_Gothic_InnerRingStone", (0.215, 0.210, 0.225, 1.0), moss_factor=0.12, rough=0.70, bump_strength=0.36)
        pal["gate_metal"] = make_forged_metal_mat(
            "MAT_Gothic_Bronze",
            base_rgba=(0.44, 0.30, 0.11, 1.0),
            patina_rgba=(0.055, 0.095, 0.078, 1.0),  # authentic oxidized bronze verdigris in crevices!
            metallic=0.86, rough=0.32, bump_strength=0.24,
        )
        pal["trim_metal"] = pal["giger_tube"]
        pal["portal_glow"] = make_emissive_mat("MAT_PortalGlow_Teen", "#6d28d9", strength=1.45, metallic=0.1, rough=0.20)
        pal["black_key_stone"] = make_gothic_stone_mat("MAT_BlackKeyStone_Teen", (0.024, 0.025, 0.034, 1.0), moss_factor=0.0, rough=0.40, bump_strength=0.32)
        pal["black_hole_void"] = make_emissive_mat("MAT_BlackHole_Teen", "#1b073d", strength=0.55, metallic=0.0, rough=0.12)
        pal["black_hole_throat"] = make_emissive_mat("MAT_BlackHoleThroat_Teen", "#a855f7", strength=1.8, metallic=0.0, rough=0.15)
        pal["gate_threshold"] = make_emissive_mat("MAT_GateThreshold_Teen", "#d97706", strength=0.85, metallic=0.55, rough=0.28)
        pal["emblem_gold"] = make_emissive_mat("MAT_Emblem_Teen", "#fbbf24", strength=0.95, metallic=0.45, rough=0.26)
        pal["spoke_rune"] = make_emissive_mat("MAT_SpokeRune_Teen", "#c4b5fd", strength=0.62, metallic=0.35, rough=0.34)
        pal["socket_dark"] = make_gothic_stone_mat("MAT_SocketDark_Teen", (0.015, 0.016, 0.022, 1.0), moss_factor=0.0, rough=0.82, bump_strength=0.20)

    pal["realm_wedge"] = []
    pal["realm_stone"] = []
    pal["realm_glow"] = []
    for idx, hx in enumerate(REALM_COLORS_HEX):
        lin = hex_to_linear_rgba(hx)
        if edition == "adult":
            wedge_tint = (0.030 + lin[0] * 0.095, 0.026 + lin[1] * 0.095, 0.032 + lin[2] * 0.095, 1.0)
            stone_tint = (0.055 + lin[0] * 0.24, 0.048 + lin[1] * 0.24, 0.054 + lin[2] * 0.24, 1.0)
            pal["realm_wedge"].append(
                make_giger_chitin_mat(
                    f"MAT_Adult_Wedge_{idx}",
                    bone_tint=wedge_tint,
                    crevice_tint=(0.008, 0.003, 0.005, 1.0),
                    metallic=0.46, rough=0.26, coat=0.76, bump_strength=0.42, cell_scale=6.0, striated=False,
                )
            )
            pal["realm_stone"].append(
                make_giger_chitin_mat(
                    f"MAT_Adult_Stone_{idx}",
                    bone_tint=stone_tint,
                    crevice_tint=(0.014, 0.006, 0.008, 1.0),
                    metallic=0.32, rough=0.26, coat=0.70, bump_strength=0.30, cell_scale=8.0, striated=False,
                )
            )
            pal["realm_glow"].append(make_emissive_mat(f"MAT_Adult_Glow_{idx}", hx, strength=1.85, metallic=0.35, rough=0.22))
        else:
            # Deep, moody moonlit limestone stained richly with realm hue (never pastel!)
            wedge_tint = (0.038 + lin[0] * 0.145, 0.040 + lin[1] * 0.145, 0.052 + lin[2] * 0.145, 1.0)
            stone_tint = (0.068 + lin[0] * 0.30, 0.066 + lin[1] * 0.30, 0.078 + lin[2] * 0.30, 1.0)
            pal["realm_wedge"].append(make_gothic_stone_mat(f"MAT_Teen_Wedge_{idx}", wedge_tint, moss_factor=0.28, rough=0.80, bump_strength=0.44))
            pal["realm_stone"].append(make_gothic_stone_mat(f"MAT_Teen_Stone_{idx}", stone_tint, moss_factor=0.14, rough=0.68, bump_strength=0.38))
            pal["realm_glow"].append(make_emissive_mat(f"MAT_Teen_Glow_{idx}", hx, strength=1.65, metallic=0.30, rough=0.24))

    return pal
