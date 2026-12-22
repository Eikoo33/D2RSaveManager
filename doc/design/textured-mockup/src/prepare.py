"""Writes the texture tiles of img/ from the files downloaded from their sources.

Usage: python3 -I prepare.py <folder of the downloaded files> [<folder of Pillow and numpy>]
Needs Pillow and numpy. The page build (build.py) does not need them.
The downloaded files are data: this script only reads their pixels.
"""
import os
import sys

if len(sys.argv) > 2:
    sys.path.insert(0, sys.argv[2])
import numpy as np  # noqa: E402
from PIL import Image  # noqa: E402

SRC = sys.argv[1]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'img')


def load_wrapped(name, size, pad=96, strip=False):
    """The whole tile reduced to `size` px of width. The edges are wrapped before the reduction, so the seam stays clean.
    `strip`: only the left and right edges must join, the height may lose a few rows."""
    a = np.asarray(Image.open(os.path.join(SRC, name)).convert('RGB'))
    h, w = a.shape[:2]
    if strip:
        h -= h % (w // size)
        a = a[:h]
    assert (pad * size) % w == 0 and (h * size) % w == 0, (w, h, size)
    a = np.pad(a, ((pad, pad), (pad, pad), (0, 0)), mode='wrap')
    im = Image.fromarray(a).resize(((w + 2 * pad) * size // w, (h + 2 * pad) * size // w), Image.LANCZOS)
    p = pad * size // w
    return np.asarray(im, dtype=float)[p:p + h * size // w, p:p + size]


def tone(a, low, high, tint, gamma=1.0):
    """Grey levels of the source spread between `low` and `high` (0-255), then tinted. Every pixel gets the same change."""
    lum = a @ np.array([0.299, 0.587, 0.114])
    p1, p99 = np.percentile(lum, 0.5), np.percentile(lum, 99.5)
    n = np.clip((lum - p1) / (p99 - p1), 0, 1) ** gamma
    g = low + n * (high - low)
    return np.clip(g[..., None] * np.array(tint), 0, 255).astype(np.uint8)


def save(a, name, quality=90):
    path = os.path.join(OUT, name)
    Image.fromarray(a).save(path, quality=quality, method=6)
    print(f'{name}: {a.shape[1]} x {a.shape[0]}, {os.path.getsize(path) // 1024} KB')


WARM = (1.0, 0.95, 0.88)      # the warm grey of the graphic base
COLD = (0.97, 0.98, 1.0)      # the neutral grey of the menus of the game
STEEL = (0.86, 0.95, 1.0)     # the cold grey of the worn metal, so that it does not read as stone
GOLD = (1.0, 0.80, 0.42)

# page background: dark stone, almost black
save(tone(load_wrapped('Rock035_2K-JPG_Color.jpg', 1024), 5, 30, WARM, 1.3), 'stone-page.webp')
# window background: dark stone with pale veins
save(tone(load_wrapped('Rock030_2K-JPG_Color.jpg', 1536), 13, 36, WARM, 1.15), 'stone-window.webp', 88)
# buttons: lighter stone
save(tone(load_wrapped('Marble012_2K-JPG_Color.jpg', 512), 34, 86, COLD), 'stone-button.webp')
# variant B: worn metal of the header, of the tabs and of the side panel
save(tone(load_wrapped('Metal013_2K-JPG_Color.jpg', 1024), 15, 42, STEEL), 'metal-worn.webp')
# variant B: gold of the dividers, one strip of the tile (full width, so it still tiles from left to right)
gold = tone(load_wrapped('Metal048C_2K-JPG_Color.jpg', 512), 120, 215, GOLD)
save(gold[:16], 'gold-trim.webp', 90)
# title band: one row of motifs of the embossed fabric (full width, so it still tiles from left to right)
band = tone(load_wrapped('floral_jacquard_diff_2k.jpg', 256, strip=True), 10, 60, WARM)
ROW = 34  # the row of the motifs kept for the band
save(band[ROW:ROW + 96], 'band-ornament.webp')
# grid cell: the slot of the pack, unchanged
slot = Image.open(os.path.join(SRC, 'BlankSlot.png')).convert('RGB')
slot.save(os.path.join(OUT, 'cell-slot.png'))
print('cell-slot.png:', slot.size)
