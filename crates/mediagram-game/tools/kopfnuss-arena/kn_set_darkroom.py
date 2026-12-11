"""Im Bilde's stage in the studio arena: one giant developing tray tipped towards the house, a sheet of paper
glowing in its bath, under a red safelight hung from the dark. The picture that rises is the round's card; the
sheet in the tray is blank."""
import math

from mathutils import Vector

import kn_studio
from kn_common import box, tube
from kn_beat import beat, merge
from kn_dressing import open_box
from kn_lighting import light

WORLD = kn_studio.WORLD
W, D, H, TIP = 6.4, 4.4, .6, .5                # the tray, and how far its back is lifted (radians)
FRONT = kn_studio.RISER + Vector((0, -2.0, 0))  # its front edge rests on the riser: the hinge it is rocked on
LAMP = kn_studio.RISER + Vector((0, 1.2, 7.0))


def _tray(root, geo, M):
    bottom = FRONT + Vector((0, D / 2, 0))
    parts = open_box("Tray", bottom, (W, D, H), .12, M["trayWhite"], geo, root)
    parts += [box("TrayBath", bottom + Vector((0, 0, .27)), (W - .24, D - .24, .3), M["developer"], geo, root, 0),
              box("TrayPrint", bottom + Vector((0, 0, .435)), (4.2, 3.0, .03), M["printGlow"], geo, root, 0)]
    tray = merge("DarkroomBeatTray", parts, geo, root, FRONT)
    tray.rotation_euler.x = TIP
    # the beat: the tray is rocked, as a print is, so the developer washes over it
    beat("Darkroom", tray, "rotation_euler", [(0, (TIP, 0, 0)), (.3, (TIP + .06, 0, 0)), (.65, (TIP - .05, 0, 0)),
                                              (1.0, (TIP + .025, 0, 0)), (1.3, (TIP, 0, 0))])
    back = FRONT + Vector((0, math.cos(TIP) * D, math.sin(TIP) * D))
    for x in (-2.6, 2.6):  # two props under its lifted back
        box("TrayProp", (x, back.y - .3, (.5 + back.z) / 2), (.3, .3, back.z - .5 + .1), M["steel"], geo, root, 0)
    tube("Tongs", [FRONT + Vector((3.6, -.9, 0)), FRONT + Vector((2.2, 1.6, 1.3))], .09, M["wicker"], geo, root, sides=8)


def _safelight(root, geo, M):
    box("SafelightBox", LAMP, (3.4, 1.1, 1.8), M["ink"], geo, root, .08)
    box("SafelightPane", LAMP + Vector((0, -.56, 0)), (3.0, .06, 1.4), M["safelight"], geo, root, 0)
    for x in (-1.3, 1.3):
        tube("SafelightCable", [LAMP + Vector((x, 0, .85)), LAMP + Vector((x, 0, 12))], .03, M["ink"], geo, root, sides=6)


def build(root, geo, fxc, lights, M):
    kn_studio.arena("Darkroom", root, geo, lights, M, "ringSafe", radius=5.4, key="#ff7a5a")
    _tray(root, geo, M)
    _safelight(root, geo, M)
    kn_studio.rim("Darkroom", lights, "#ff2a10", 4000)
    light("LGT_Darkroom_Safe", lights, LAMP + Vector((0, -.9, -.2)), "#ff2a10", 3200, 1.6, kn_studio.RISER + Vector((0, 0, 1)))
