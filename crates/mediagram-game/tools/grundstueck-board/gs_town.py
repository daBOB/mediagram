"""The whole Grundstück town, laid out as the board: a square ring of streets with 40 fields, the 22 plots at given
building levels and the lots of the special fields outside it, a building on each corner, an open green in the
middle, the railway along the south and the town round about.

What is not a plot never changes, so every render of the town differs only on the plots that are built. Every
lot is built as if its street ran west-east with the lot to its north (gs_lots), then turned onto its field.
"""
import gs_amenity as a
import gs_civic as c
import gs_ground as g
import gs_materials as m
import gs_plants
import gs_scene
from gs_layout import CORNER, PLOT_FIELDS, SIDE, SPECIAL_FIELDS, STEP, spot, turn
from gs_lots import LOTS
from gs_mesh import Builder
from gs_outskirts import outskirts
from gs_plot import plot

KIOSKS = {2, 17, 33}                                   # the other Ereignis fields get an advertising column
CUTS = [CORNER / 2 + STEP * k for k in range(10)]      # field boundaries, from each side's lower end


def _lot(coll, field, build):
    """One lot: `build(sub, b, plants)` fills it in its own frame and returns (hedges, keep the back hedge);
    the lot then gets its side hedges and a street lamp and is turned onto its field."""
    sub = gs_scene.part(coll, f"lot_{field:02d}")
    b, plants = Builder(f"lot_ground_{field:02d}"), []
    hedges, back = build(sub, b, plants)
    hedges += [(-12.0, 6.3, -11.4, 35.4, 1.3), (11.4, 6.3, 12.0, 35.4, 1.3)] + [(-12.0, 35.4, 12.0, 36.0, 1.5)] * back
    plants.append(("street_lamp_01", -10.8, 4.3, None))
    b.object(sub)
    gs_plants.hedges(sub, hedges)
    gs_scene.stand_all(sub, plants)
    gs_scene.frame(sub, coll, *spot(field), turn(field))


def _plot(level, field):
    def build(sub, b, plants):
        hedges, more = plot(sub, b, -12.0, level, field)
        plants += more
        return hedges, True
    return build


def _special(field):
    kind = SPECIAL_FIELDS[field]
    name = ("ereignis_kiosk" if field in KIOSKS else "ereignis_litfass") if kind == "ereignis" else kind

    def build(sub, b, plants):
        b.box((-11.7, 6.3, -.1), (11.7, 35.7, .02), g.lawn(.03))
        return [], LOTS[name](sub, b, plants, f"f{field}")
    return build


def _corners(coll, b, plants):
    """The four corner lots, out from each crossing: Rathaus (the start), Baumarkt, Stadtpark, Notar."""
    e = SIDE + 6.2
    a.square(b, e, -40.0, e + 42.0, -6.2)                                           # Rathausplatz, south-east
    c.rathaus(coll, SIDE + 14.0, -10.0, facing=-90)
    park, line = m.scan("asphalt_04", 4.0, tint="#6f6f72", relief=.4), m.paint("#e9e7e1", .6)
    park["street"] = line["street"] = 6                                             # from the render, as the streets
    b.box((-48.0, -15.0, -.1), (-6.2, -6.2, .04), park)                             # Baumarkt, south-west
    for k in range(12):
        b.box((-46.0 + k * 3.2, -14.0, .04), (-45.88 + k * 3.2, -8.0, .05), line)
    c.baumarkt(coll, -44.0, -38.0)
    b.box((-48.0, e, -.1), (-6.2, e + 42.0, .02), g.lawn(.03))                      # Stadtpark, north-west
    gravel = m.scan("gravel_floor_02", 1.6, tint="#d6ccb6", relief=.6)
    b.box((-30.0, e, -.1), (-26.0, e + 42.0, .03), gravel)
    b.box((-48.0, e + 18.0, -.1), (-30.0, e + 21.0, .03), gravel)
    b.box((-26.0, e + 18.0, -.1), (-6.2, e + 21.0, .03), gravel)
    a.pond(coll, -16.0, e + 32.0, 6.5)
    a.pavilion(coll, -16.0, e + 9.5)
    a.bench(coll, -24.5, e + 12.0, facing=90)
    plants += [("tree_wide", -42.0, e + 8.0, 9.0), ("tree_round", -40.0, e + 34.0, 9.5), ("tree_tall", -9.0, e + 24.0, 10.0),
               ("shrub", -36.0, e + 28.0, 1.5)]
    b.box((e, e, -.1), (e + 42.0, e + 42.0, .02), g.lawn(.03))                      # Notar, north-east
    c.notar(coll, SIDE + 14.0, e + 34.0, facing=-90)
    plants += [("tree_round", e + 34.0, e + 8.0, 8.5), ("tree_wide", e + 32.0, e + 36.0, 9.0), ("shrub", e + 4.0, e + 4.0, 1.4)]


def _green(coll, b, plants):
    """The open middle of the board: a mown green, a square with a fountain, paths out to the four sides and
    trees round the edge, calm enough for the dice and cards drawn over it."""
    lo, hi, mid = 6.2, SIDE - 6.2, SIDE / 2
    b.box((lo, lo, -.1), (hi, hi, .02), g.lawn(.03))
    gravel = m.scan("gravel_floor_02", 1.6, tint="#d6ccb6", relief=.6)
    b.box((mid - 2.0, lo, -.1), (mid + 2.0, mid - 14.0, .03), gravel)
    b.box((mid - 2.0, mid + 14.0, -.1), (mid + 2.0, hi, .03), gravel)
    b.box((lo, mid - 2.0, -.1), (mid - 14.0, mid + 2.0, .03), gravel)
    b.box((mid + 14.0, mid - 2.0, -.1), (hi, mid + 2.0, .03), gravel)
    a.square(b, mid - 14.0, mid - 14.0, mid + 14.0, mid + 14.0)
    g.fountain(coll, mid, mid, "_green")
    for k, d in enumerate(range(30, int(SIDE) - 20, 22)):
        if abs(d - mid) < 14:
            continue
        for x, y in ((d, 16.0), (d, SIDE - 16.0), (16.0, d), (SIDE - 16.0, d)):
            plants.append((("tree_round", "tree_wide", "tree_tall")[k % 3], float(x), float(y), 8.0 + k % 3))
    for x, y, facing in ((mid - 9.0, mid + 15.0, 0.0), (mid + 7.0, mid - 15.5, 180.0)):
        a.bench(coll, x, y, facing=facing)


def town(coll, levels):
    """Build the town; `levels` maps a plot's field number to its building level (missing: unbuilt)."""
    b, plants = Builder("ground"), []
    b.box((-400, -400, -1), (SIDE + 400, SIDE + 400, 0), g.lawn())
    g.ring_road(b, 0.0, 0.0, SIDE, SIDE, CUTS)
    _corners(coll, b, plants)
    _green(coll, b, plants)
    b.object(coll)
    gs_scene.stand_all(coll, plants)
    for field in PLOT_FIELDS:
        _lot(coll, field, _plot(levels.get(field, 0), field))
    for field in SPECIAL_FIELDS:
        if field % 10:
            _lot(coll, field, _special(field))
    outskirts(coll)
