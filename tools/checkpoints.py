"""The 19 grove checkpoints and the 40 px swatches used to compare them."""
import numpy as np
from PIL import Image

FRAMES = (0, 24, 48, 72, 96, 120, 132, 144, 156, 168, 180, 192, 216, 240, 264, 288, 312, 336, 359)


def swatches(path):
    """Average sRGB color of each block."""
    with Image.open(path) as image:
        assert image.size == (720, 1280), image.size
        rgb = np.asarray(image.convert('RGB'))
    return rgb.reshape(32, 40, 18, 40, 3).mean(axis=(1, 3)) / 255.


def filmed(frame):
    """Blocks with a counterpart in the source movie. A hand covers the lower right for a while."""
    mask = np.ones((32, 18), dtype=bool)
    if 174 <= frame <= 309:
        mask[17:, 4:] = False
    return mask
