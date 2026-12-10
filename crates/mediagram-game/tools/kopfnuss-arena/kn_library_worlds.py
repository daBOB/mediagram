"""The materials of the guest rounds' worlds, added to the stage library by name."""
import bpy

from kn_common import rgba
from kn_materials import ANSWERS, Shader, flat, lacquer, metal, neon, scan, sky


def glass(name, tint, clear=(.1, .8)):
    """Clear panes that mirror at a glancing angle. No refraction: what stands behind them stays sharp."""
    mat = bpy.data.materials.new("KN_" + name)
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    nodes.clear()
    out, through, mirror = (nodes.new(kind) for kind in
                            ("ShaderNodeOutputMaterial", "ShaderNodeBsdfTransparent", "ShaderNodeBsdfPrincipled"))
    through.inputs["Color"].default_value = rgba(tint)
    mirror.inputs["Metallic"].default_value = 1.0
    mirror.inputs["Roughness"].default_value = .05
    facing, amount, mix = (nodes.new(kind) for kind in ("ShaderNodeLayerWeight", "ShaderNodeMapRange", "ShaderNodeMixShader"))
    facing.inputs["Blend"].default_value = .12
    amount.inputs["To Min"].default_value, amount.inputs["To Max"].default_value = clear
    links.new(facing.outputs["Fresnel"], amount.inputs["Value"])
    links.new(amount.outputs["Result"], mix.inputs["Factor"])
    links.new(through.outputs["BSDF"], mix.inputs[1])
    links.new(mirror.outputs["BSDF"], mix.inputs[2])
    links.new(mix.outputs["Shader"], out.inputs["Surface"])
    return mat


def pattern(name, a, b, scale, flat_axis=None, **values):
    """Two colours in a checker or in upright stripes (`flat_axis` "z" stretches the checker into stripes)."""
    s = Shader(name).set(**values)
    mapping = s.node("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (scale, scale, .0001 if flat_axis == "z" else scale)
    s.link(s.pos, mapping.inputs["Vector"])
    tex = s.node("ShaderNodeTexChecker")
    tex.inputs["Scale"].default_value = 1.0
    tex.inputs["Color1"].default_value, tex.inputs["Color2"].default_value = rgba(a), rgba(b)
    s.link(mapping.outputs["Vector"], tex.inputs["Vector"])
    s.link(tex.outputs["Color"], "Base Color")
    return s.mat


def glow_card(name, color, strength):
    """A flat card that gives off a little light of its own, so it reads in a dim room."""
    return flat(name, color, Roughness=.5, Emission_Color=rgba(color), Emission_Strength=strength)


def add(M):
    M.update(
        # Chamber
        copper=metal("Copper", "#cf7a4c", .24), iron=metal("Iron", "#3a444a", .45),
        petrol=lacquer("Petrol", "#0f3d45", .3, .7), signalRed=lacquer("SignalRed", "#e0344b", .3, .8),
        chamberFloor=lacquer("ChamberFloor", "#0a242a", .1, 1.0),
        chamberWall=sky("ChamberWall", ((0, "#0d3a42"), (.45, "#12525b"), (1, "#061a1f")), low=0.0, high=17.0),
        glass=glass("Glass", "#d9f7f0"), paperCard=glow_card("PaperCard", "#fff6e2", .5),
        # the studio arena of the guest rounds
        studioFloor=lacquer("StudioFloor", "#6c6c78", .35, .4), footlight=neon("Footlight", "#ffe9c4", 10),
        ringRed=neon("RingRed", "#ff5a36", 7), ringAmber=neon("RingAmber", "#ffb030", 7), ringSafe=neon("RingSafe", "#ff2a10", 7),
        ringMint=neon("RingMint", "#56e3cf", 7), ringGreen=neon("RingGreen", "#7ed957", 7), ringBlue=neon("RingBlue", "#52a8ff", 7),
        ringGold=neon("RingGold", "#ffd34e", 7), ringPink=neon("RingPink", "#ff4e9a", 7),
        printGlow=glow_card("PrintGlow", "#fff4e0", 1.6),
        # Evening
        marqueeBoard=glow_card("MarqueeBoard", "#fff1c9", .62), marqueeBulb=neon("MarqueeBulb", "#ffcf7a", 6),
        # Desk
        paper=flat("DrawingPaper", "#fbf7ec", Roughness=.9), graphite=flat("Graphite", "#34343c", Roughness=.45),
        pencilWood=flat("PencilWood", "#e8c08a", Roughness=.7), pencilPaint=lacquer("PencilPaint", "#ffc21f", .25, .8),
        ferrule=metal("Ferrule", "#c9ccd6", .3), eraser=flat("Eraser", "#ff8fa8", Roughness=.85),
        lampPaint=lacquer("LampPaint", "#e2504a", .25, .8), bulb=neon("Bulb", "#fff0cc", 14),
        roomSky=sky("RoomSky", ((0, "#4a2e1c"), (.4, "#2a1a12"), (1, "#0e0907")), low=0.0, high=34.0),
        # Orchard
        terracotta=scan("Terracotta", "terracotta_floor_tiles", 2.2, rough=(.4, .9)),
        soil=scan("Soil", "farm_soil", 2.0, rough=(.7, 1.0)),
        whiteIron=lacquer("WhiteIron", "#f1f0e8", .35, .5), leaf=lacquer("Leaf", "#3f8a3a", .5, .25),
        leafDeep=lacquer("LeafDeep", "#2a6a33", .55, .2), bark=lacquer("Bark", "#6a4a32", .8, .0),
        pear=lacquer("Pear", "#d2c63f", .35, .55), tag=flat("FruitTag", "#fff6e0", Roughness=.8),
        wicker=lacquer("Wicker", "#b98a4e", .7, .0), potClay=lacquer("PotClay", "#c0643a", .8, .0),
        daySky=sky("DaySky", ((0, "#fff3dc"), (.4, "#cfe8f4"), (1, "#8cc3e8")), low=0.0, high=16.0),
        # Billboard
        brick=scan("Brick", "brick_wall_02", 2.4, rough=(.5, 1.0)),
        asphalt=scan("Asphalt", "asphalt_02", 3.0, tint="#7a7f8c", rough=(.04, .45), Coat_Weight=.5, Coat_Roughness=.05),
        steel=metal("Steel", "#8d949c", .35), pastePaper=flat("PastePaper", "#efe6d0", Roughness=.75),
        streetLamp=neon("StreetLamp", "#ffcf7a", 22), signYellow=lacquer("SignYellow", "#f2c230", .35, .6),
        # Border
        boothWall=lacquer("BoothWall", "#dfe6e2", .5, .2), boothRoof=lacquer("BoothRoof", "#2f5f4f", .45, .4),
        pine=lacquer("Pine", "#1f4a37", .7, .0), roadPaint=flat("RoadPaint", "#f4f0e0", Roughness=.6),
        meadow=lacquer("Meadow", "#5e8a46", .8, .0), boomStripes=pattern("BoomStripes", "#e0344b", "#f4f1ea", 1.0, "z", Roughness=.35), countryGreen=lacquer("CountryGreen", "#2f7d57", .4, .5),
        windowGlow=glow_card("WindowGlow", "#ffe2a8", 2.5),
        duskSky=sky("DuskSky", ((0, "#f6b36b"), (.3, "#e08f86"), (.6, "#8a6aa8"), (1, "#2b3466")), low=0.0, high=26.0),
        # Council
        greenLeather=lacquer("GreenLeather", "#1f5a40", .5, .3), bankerGlow=neon("BankerGlow", "#5ad69a", 6),
        councilCarpet=scan("CouncilCarpet", "velour_velvet", 1.4, tint="#6aa888", rough=(.8, 1.0)),
        # Depot
        concrete=scan("Concrete", "concrete_floor_worn_001", 3.0, rough=(.35, .9)),
        corrugated=scan("Corrugated", "corrugated_iron_02", 2.5, tint="#9fb3c4", rough=(.3, .8)),
        cardboard=lacquer("Cardboard", "#b8875a", .85, .0), tape=lacquer("Tape", "#c9a46a", .3, .4),
        rackOrange=lacquer("RackOrange", "#e06a2a", .4, .4), rackBlue=lacquer("RackBlue", "#2f5fa8", .4, .4),
        hazard=pattern("Hazard", "#f2c230", "#1b1b1b", 2.5, "z", Roughness=.5),
        sodium=neon("Sodium", "#ffb45a", 16),
        # Mirrors
        mirror=metal("Mirror", "#eef3f6", .02), checkerFloor=pattern("CheckerFloor", "#efe2c8", "#1b2440", .5,
                                                                    Roughness=.35, Coat_Weight=.3),
        circusWall=pattern("CircusWall", "#9e2338", "#e6d4b4", .9, "z", Roughness=.7),
        mirrorSheen=neon("MirrorSheen", "#b9c8ff", .9), frameGold=lacquer("FrameGold", "#e8b23a", .3, .7),  # paint, not leaf: gold leaf mirrors the dark and comes out black
        owlFeather=lacquer("OwlFeather", "#8a6440", .8, .0), owlBelly=lacquer("OwlBelly", "#e8d6b0", .8, .0),
        owlEye=neon("OwlEye", "#ffb020", 3),
        # Darkroom
        darkWall=lacquer("DarkroomWall", "#2a2222", .8, .0), trayWhite=lacquer("TrayWhite", "#e8e4dc", .3, .6),
        developer=lacquer("Developer", "#2e2418", .04, 1.0), safelight=neon("Safelight", "#ff2a10", 24),
        printPaper=flat("PrintPaper", "#e9e6e0", Roughness=.4), printGrey=flat("PrintGrey", "#8a8680", Roughness=.4), bottle=lacquer("BottleBrown", "#5a2f12", .1, 1.0),
    )
    for i, color in enumerate(ANSWERS):
        M[f"answer{i}Card"] = glow_card(f"AnswerCard_{i}", color, .7)
        M[f"poster{i}"] = lacquer(f"PosterInk_{i}", color, .6, .1)
    return M
