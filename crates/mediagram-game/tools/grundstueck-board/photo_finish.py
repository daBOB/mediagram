"""Corrections to the Grundstück board photo after its tiles are joined, and to each plot's cell.

The image model sometimes paves, wears or drops parts of a street and tints pale surfaces lavender; these put
the render's streets back, graded to the photo, and turn the lavender to grey.
"""
import numpy as np
from PIL import Image, ImageFilter

from photo_mosaic import blur


def streets(board, render, mask):
    """The street loop's surfaces taken from the render, each graded to the photo's median colour of that
    surface: the model may pave, wear, tint or drop parts of a street, the render never does, and its shadows
    lie where the light puts them. `mask` holds a surface value per pixel (build_town --streets), 0 elsewhere."""
    gain = np.ones_like(render, dtype=np.float32)
    for v in np.unique(mask[mask > 0]):
        core = np.asarray(Image.fromarray((mask == v).astype(np.uint8) * 255).filter(ImageFilter.MinFilter(5))) > 127
        if core.sum() > 200:
            gain[mask == v] = np.median(board[core], axis=0) / np.maximum(np.median(render[core], axis=0), 1.0)
    soft = np.clip(blur((mask > 0).astype(np.float32), 1), 0, 1)[..., None] * (mask > 0)[..., None]
    return np.clip(board * (1 - soft) + render * gain * soft, 0, 255).astype(np.float32)


def unpurple(board):
    """Pale surfaces the model tinted lavender (green the lowest channel, red and blue both above it, little
    colour overall) turned to a warm grey of the same brightness. Saturated colours, flowers too, stay."""
    r, g, b = board[..., 0], board[..., 1], board[..., 2]
    hi, lo = board.max(axis=2), board.min(axis=2)
    tint = np.clip(np.minimum(r - g, b - g) / 10.0, 0, 1) * (hi > 105) * (hi - lo < .3 * hi)
    lum = board @ np.array([.299, .587, .114], np.float32)
    grey = g[..., None] * np.array([1.03, 1.0, .95], np.float32)
    grey *= (lum / np.maximum(grey @ np.array([.299, .587, .114], np.float32), 1.0))[..., None]
    w = np.clip(blur(tint, 1), 0, 1)[..., None]
    return np.clip(board * (1 - w) + grey * w, 0, 255).astype(np.float32)
