"""What stands on the Lebensberg: buildings, trees, painted things, and the table under it all."""
from lw_shader import Board, rgba
from lw_terrain import snowed


def built(asset, tint, rough, band):
    """A building scan on the prototype's own UVs (metres per tile), so courses and planks keep their direction.
    Corners and joints gather a little dirt; roofs above the snow line carry snow."""
    s = Board(f"{asset}_{tint}")
    colour = s.mix(s.picture(asset, "Diffuse", s.uv, boxed=False), tint, 1.0, "MULTIPLY")
    corner = s.feed(s.node("ShaderNodeAmbientOcclusion", samples=4), Distance=.12).outputs["AO"]
    colour = s.mix(colour, "#1c1612", s.math("MULTIPLY", s.math("SUBTRACT", 1.0, corner), .45))
    gloss = s.math("MULTIPLY", s.picture(asset, "Rough", s.uv, boxed=False, data=True), rough, clamp=True)
    relief = s.feed(s.node("ShaderNodeNormalMap"), Strength=1.2, Color=s.picture(asset, "nor_gl", s.uv, boxed=False, data=True))
    return snowed(s, (colour, gloss, 0.0), band, .5, .02, True, relief.outputs["Normal"])


def paint(tint, rough, metal, coat, opacity, glow, glow_tint):
    """Enamel, lacquer, chrome, rubber: the prototype's flat paints, with the uneven gloss of a handled model.
    Anything see-through is glass; lamp heads, headlights and the campfire give off their own light."""
    s = Board(f"Paint_{tint}_{rough}_{metal}_{coat}_{opacity}_{glow}").set(
        Base_Color=rgba(tint), Metallic=metal, Coat_Weight=coat, Coat_Roughness=.05,
        Emission_Color=rgba(glow_tint), Emission_Strength=glow * 1.5)  # 1.5: as bright beside sunlit white as in the prototype
    s.link(s.ranged(s.noise(40.0), rough * .75, min(1.0, rough * 1.3)), "Roughness")
    if opacity < 1:
        s.set(Transmission_Weight=1.0, IOR=1.45)
    return s.mat


def foliage(tint, band, flocked):
    """A model tree's crown: the grain and soft sheen of flock, clumped, with snow on top above the snow line."""
    s = Board("Flock_" + tint).set(Sheen_Weight=.1, Sheen_Roughness=.5)
    shade = s.node("ShaderNodeVertexColor", layer_name="Color").outputs["Color"] if flocked else "#ffffff"
    grain = s.noise(140.0, 2.0)
    colour = s.mix(s.tone(s.mix(shade, tint, 1.0, "MULTIPLY"), 1.2), "#000000", s.math("MULTIPLY", grain, .3))
    clumps, _ = s.cells(9.0)
    return snowed(s, (colour, .9, s.math("ADD", grain, s.math("MULTIPLY", clumps, 1.5))), band, .8, .02, True)


def bark():
    s = Board("Bark")
    colour, rough, height = s.scan("bark_brown_02", s.scaled(s.local, 1 / .35))
    return s.finish((s.mix(colour, "#b8a089", 1.0, "MULTIPLY"), rough, height), .9, .01)


def table():
    """The oiled table the diorama stands on. One tile is 30 units: grain at the room's scale, not the model's."""
    s = Board("Table").set(Coat_Weight=.15, Coat_Roughness=.3)
    colour, rough, height = s.scan("fine_grained_wood", s.scaled(s.pos, 1 / 30))
    return s.finish((s.mix(colour, "#dcc7a8", 1.0, "MULTIPLY"), s.fade(.4, .7, rough), height), .15, .05)
