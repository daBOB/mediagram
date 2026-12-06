"""The Lebensberg's ground, rock, snow, street and stream bed. All mapped in world space (boulders in their own),
so one scan covers every size of piece and nothing here needs UVs, but for the street's paint.

`band` is the snow line as (lowest drift, closed cover) in metres of height. The mountain itself is snowed by the
height of each point; a thing standing on it (`standing`) by the height of the ground under it, or a tall tree
on a green ledge would wear a white cap.
"""
from lw_shader import Board

SNOW = "#dfe7f3"


def snow_layer(s):
    """Fresh snow: soft drifts, and single crystals that flash when the sun hits them."""
    colour, rough, height = s.scan("snow_02", s.scaled(s.pos, 1 / 1.6), relief=True)
    _, crystal = s.cells(420.0)
    glint = s.step(s.axis(crystal, "X"), .965, .99)  # a few cells in a hundred
    drifts = s.math("MULTIPLY", s.noise(.9, 4.0), 1.5)
    return (s.mix(SNOW, colour, .25), s.fade(s.fade(.45, .7, rough), .04, glint),
            s.math("ADD", s.math("MULTIPLY", height, .5), drifts))


def snow_mask(s, band, standing):
    """Where snow lies: above a snow line that wanders with a world-space noise, and only on what faces up."""
    low, high = band
    climb = s.math("DIVIDE", s.math("SUBTRACT", s.footing() if standing else s.axis(s.pos, "Z"), low), high - low)
    wander = s.math("MULTIPLY", s.math("SUBTRACT", s.noise(1.4, 3.0), .5), 1.1)
    lying = s.step(s.math("ADD", climb, wander), .42, .58)
    if standing:  # on a tree or a roof snow stays in patches on the flattest parts, so its own colour still shows
        return s.math("MULTIPLY", s.math("MULTIPLY", lying, s.facing_up(.5, .85)), s.step(s.noise(5.0, 2.0), .3, .55))
    return s.math("MULTIPLY", lying, s.facing_up(.25, .6))


def snowed(s, layer, band, relief, distance, standing=False, normal=None):
    """Finish a layer with snow over it. Snow lets light in a little way: that is its soft blue shadow side."""
    mask = snow_mask(s, band, standing) if band else 1.0
    s.set(Subsurface_Radius=(.5, .7, 1.0), Subsurface_Scale=.05)
    s.bsdf.subsurface_method = "BURLEY"  # the ledges are an open shell; a random walk would leak through it
    s.feed(s.bsdf, Subsurface_Weight=s.math("MULTIPLY", mask, .7))
    return s.finish(s.blend(layer, snow_layer(s), mask) if band else snow_layer(s), relief, distance, normal)


def ground(band):
    """Turf: a fine and a wide grass scan so neither repeats, tinted per life stage by the vertex colour, leaf
    litter in patches and bare earth at the cliffs' feet."""
    s = Board("Ground")
    stage = s.node("ShaderNodeVertexColor", layer_name="Color").outputs["Color"]
    fine = s.scan("forrest_ground_01", s.scaled(s.pos, 1 / .9))
    wide = s.scan("aerial_grass_rock", s.scaled(s.pos, 1 / 5.3))
    turf = s.blend(fine, wide, s.step(s.noise(.35, 2.0), .35, .75))
    turf = (s.tone(s.mix(turf[0], stage, 1.0, "MULTIPLY"), 1.05, .9), turf[1], turf[2])
    litter = s.scan("leafy_grass", s.scaled(s.pos, 1 / 1.7))
    worn = s.feed(s.node("ShaderNodeAmbientOcclusion", samples=4), Distance=.7).outputs["AO"]
    turf = s.blend(turf, litter, s.math("MAXIMUM", s.step(s.noise(.55, 4.0), .64, .78), s.step(worn, .75, .4)))
    flock = s.math("MULTIPLY", s.noise(160.0, 2.0), .6)  # the grain of scattered turf, at the model's own scale
    return snowed(s, (turf[0], turf[1], s.math("ADD", turf[2], flock)), band, .6, .03)


def summit():
    return snowed(Board("SummitSnow"), None, None, 1.0, .06)


def _rock(s, vector_of, band, standing):
    """Rock with moss on what faces up and snow over that above the snow line."""
    stone = s.blend(s.scan("rock_face_03", vector_of(1.5), relief=True), s.scan("cliff_side", vector_of(1.1), relief=True),
                    s.step(s.noise(.4, 2.0), .35, .65))
    beds = s.step(s.noise(1.0, 3.0, s.scaled(s.pos, (.18, .18, 3.4))), .3, .7)  # strata: thin in height, long along the wall
    colour = s.mix(s.tone(stone[0], .6, 1.15), s.mix("#75685a", "#f6ead8", beds), 1.0, "MULTIPLY")  # mountain rock: warm grey, not red sandstone
    crevice = s.feed(s.node("ShaderNodeAmbientOcclusion", samples=6), Distance=.35).outputs["AO"]
    colour = s.mix(colour, "#120d0a", s.math("MULTIPLY", s.math("SUBTRACT", 1.0, crevice), .75))
    moss = s.scan("mossy_rock", vector_of(1.9))
    grown = s.math("MULTIPLY", s.facing_up(.3, .75), s.step(s.noise(2.2, 3.0), .3, .6))
    layer = s.blend((colour, stone[1], stone[2]), (s.mix(moss[0], "#5d7a2e", .5), moss[1], moss[2]), grown)
    return snowed(s, layer, band, 1.0, .08, standing)


def cliff(band):
    s = Board("Cliff")
    return _rock(s, lambda tile: s.scaled(s.pos, 1 / tile), band, False)


def boulder(band):
    s = Board("Boulder")  # in its own space, and finer: each boulder is a scaled copy of one of five
    return _rock(s, lambda tile: s.scaled(s.local, 3 / tile), band, True)


def street(half):
    """The players' street, `half` its half width: fine asphalt, paler where the wheels run and dusty at its edges, a
    white line along each edge and a dash between every two fields. The street's UV map is (metres from its middle,
    dashes passed); `lw_marks` takes the paint off where two streets run into each other."""
    s = Board("Street")
    colour, rough, height = s.scan("clean_asphalt", s.scaled(s.pos, 1 / .5), relief=True)
    off, passed = s.math("ABSOLUTE", s.axis(s.uv, "X")), s.axis(s.uv, "Y")

    def band(value, centre, width):
        """1 within `width` around `centre`, soft over 3 mm."""
        away = s.math("ABSOLUTE", s.math("SUBTRACT", value, centre))
        return s.step(away, width / 2 + .0015, width / 2 - .0015)

    asphalt = s.tone(colour, .5, s.fade(1.7, 2.3, s.noise(.9, 4.0)))  # laid in patches, none quite the next one's grey
    asphalt = s.mix(asphalt, "#a39c90", s.math("MULTIPLY", s.step(s.math("ABSOLUTE", s.math("SUBTRACT", off, half * .45)), .12, .02), .22))
    clear = s.node("ShaderNodeAttribute", attribute_type="GEOMETRY", attribute_name="lw_marks").outputs[2]
    dust = s.math("MULTIPLY", s.step(off, half - .1, half), s.step(s.noise(6.0), .3, .7))
    asphalt = s.mix(asphalt, "#8a7a62", s.math("MULTIPLY", s.math("MULTIPLY", dust, clear), .7))  # no verge inside a fork's mouth
    lines = s.math("MAXIMUM", band(off, half - .04, .022), s.math("MULTIPLY", band(off, 0.0, .024), band(s.math("FRACT", passed), .5, .3)))
    paint = s.math("MULTIPLY", s.math("MULTIPLY", lines, clear), s.step(s.noise(45.0, 2.0), .28, .45))  # chipped
    return s.finish((s.mix(asphalt, "#ebe8df", paint), s.fade(rough, .45, paint), height), .6, .004)


def stream_bed():
    """Pebbles under the water: dark and wet."""
    s = Board("StreamBed")
    colour, rough, height = s.scan("gray_rocks", s.scaled(s.pos, 1 / .5), relief=True)
    return s.finish((s.mix(colour, "#6e6253", 1.0, "MULTIPLY"), s.fade(.15, .4, rough), height), .6, .02)
