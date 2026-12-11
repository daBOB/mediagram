"""The Hot Seat's stage in the studio arena: one deep red armchair alone on the riser, in a spot from straight
above, and in front of it the place where the player on the seat stands, in that light."""
import math

from mathutils import Vector

import kn_studio
from kn_common import ball, box, cylinder, empty
from kn_beat import merge
from kn_lighting import light

WORLD = kn_studio.WORLD
CHAIR = kn_studio.RISER + Vector((0, .9, 0))
TURN = math.radians(-14)                         # turned a little, so its arm and side show
PLACE = kn_studio.RISER + Vector((0, -2.1, 0))   # before the chair, at the riser's front: where the seat stands


def _chair(root, geo, M):
    """A club chair: low and wide, buttoned velvet in a brass frame. Unbevelled, so it merges into one piece."""
    parts = [box("SeatCushion", CHAIR + Vector((0, -.1, 1.25)), (2.5, 2.3, .6), M["velvetRed"], geo, root, 0),
             box("SeatBase", CHAIR + Vector((0, 0, .75)), (2.9, 2.6, .5), M["velvetRed"], geo, root, 0),
             box("SeatBack", CHAIR + Vector((0, 1.05, 2.35)), (2.9, .6, 2.7), M["velvetRed"], geo, root, 0),
             box("SeatCrest", CHAIR + Vector((0, 1.05, 3.78)), (3.1, .7, .18), M["brass"], geo, root, 0)]
    for side in (-1, 1):
        parts += [box("SeatArm", CHAIR + Vector((side * 1.55, .1, 1.75)), (.55, 2.5, 1.5), M["velvetRed"], geo, root, 0),
                  box("SeatArmCap", CHAIR + Vector((side * 1.55, .1, 2.55)), (.62, 2.56, .12), M["brass"], geo, root, 0)]
        for y in (-1.0, 1.0):  # four short brass feet
            parts.append(cylinder("SeatFoot", CHAIR + Vector((side * 1.2, y, .25)), .16, .5, M["brass"], geo, root, 16))
    for x in (-.8, 0, .8):  # buttons in the back's velvet
        for z in (1.9, 2.6, 3.3):
            parts.append(ball("SeatButton", CHAIR + Vector((x, .73, z)), (.1, .05, .1), M["brass"], geo, root, segments=10))
    chair = merge("HotSeatChair", parts, geo, root, CHAIR)
    chair.rotation_euler.z = TURN


def build(root, geo, fxc, lights, M):
    kn_studio.arena("HotSeat", root, geo, lights, M, "ringAmber", radius=4.4)
    _chair(root, geo, M)
    empty("HotSeatPlace", geo, root, at=PLACE)
    # a pale plate under that place: the riser is black and takes no light, and a spot has to land on something
    cylinder("HotSeatPlate", PLACE + Vector((0, 0, .02)), 1.25, .04, M["studioFloor"], geo, root, 48, tex=.3)
    # the one light the round is named for: straight down on the seat's place, narrow and hard
    light("LGT_HotSeat_Spot", lights, PLACE + Vector((0, -.5, 13)), "#fff4dc", 14000, .12, PLACE + Vector((0, 0, 1.2)), "SPOT", 24)
    kn_studio.rim("HotSeat", lights, "#ff7a3c", 4600)
