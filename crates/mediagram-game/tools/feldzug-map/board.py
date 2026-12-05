"""The board the map is drawn on: 1600 x 900 mm, rasterised at 3072 x 1728 pixels (the board scripts' ids.png).

Every map module reads the size through this module (board.W, board.H, board.PX) at call time, so the tuner can
work on a smaller raster with set_scale() and go back to full size.
"""
BOARD = (1600.0, 900.0)  # mm
FULL = (3072, 1728)
W, H = FULL
PX = W / BOARD[0]  # pixels per mm


def set_scale(factor):
    """Rasterise at `factor` of the full size from now on (1 = full size)."""
    global W, H, PX
    W, H = int(FULL[0] * factor), int(FULL[1] * factor)
    PX = W / BOARD[0]


def to_study(p):
    """mm on the board (y down) to the look study's metres (2.4 x 1.35 m, centred, y up)."""
    return [round((p[0] / BOARD[0] - 0.5) * 2.4, 4), round((0.5 - p[1] / BOARD[1]) * 1.35, 4)]
