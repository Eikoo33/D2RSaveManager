"""Measures the contrast of the text colours against each texture tile, as the page draws it.

Usage: python3 -I tiles.py [<folder of Pillow and numpy>]
A tile is read from img/, darkened by the lightest veil the style layer lays over it where a text stands,
laid 3 x 3 so that its seams are inside, and smoothed over 3 x 3 px. The WCAG ratio of each text colour is
computed against the lightest and the darkest point. contrast.py measures the same thing on the pages themselves.
"""
import os
import sys

if len(sys.argv) > 1:
    sys.path.insert(0, sys.argv[1])
import numpy as np  # noqa: E402
from PIL import Image, ImageFilter  # noqa: E402

IMG = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'img')
TEXT, ASH, GOLD, PALE = '#e9dcc0', '#bcb09a', '#c9a45c', '#e3c98a'
CLASSES = ['#ff4d4d', '#6fa8ff', '#d9b04e', '#9bd17a', '#f3e7c4']  # the names of the characters, by class
# tile, where it is drawn, the share of light its lightest veil keeps, the text colours over it
CASES = [
    ('stone-window.webp', 'window', 1.0, [TEXT, ASH, GOLD] + CLASSES),
    ('metal-worn.webp', 'window of the left, variant B', 0.88, [TEXT, ASH, GOLD] + CLASSES),
    ('metal-worn.webp', 'header, variant B', 0.9, [PALE, ASH, '#c9b48c']),
    ('metal-worn.webp', 'closed tab, variant B', 0.75, ['#c9b48c', ASH]),
    ('band-ornament.webp', 'title band', 1.0, [PALE, '#c8b07a', GOLD, ASH]),
    ('stone-button.webp', 'button', 1.0, ['#f3e8cf', '#f6ecd4']),
    ('stone-button.webp', 'open tab, variant B', 0.9, ['#f0d48a', PALE]),
    ('stone-page.webp', 'floating card, variant B', 0.75, [TEXT, ASH, '#ff4d4d', '#9a9aff', '#c8b07a']),
]


def linear(c):
    c = np.asarray(c, dtype=float) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def luminance(rgb):
    lin = linear(rgb)
    return lin[..., 0] * 0.2126 + lin[..., 1] * 0.7152 + lin[..., 2] * 0.0722


def ratio(a, b):
    return (max(a, b) + 0.05) / (min(a, b) + 0.05)


worst = 99.0
for name, where, keep, colours in CASES:
    tile = Image.open(os.path.join(IMG, name)).convert('RGB')
    w, h = tile.size
    laid = Image.new('RGB', (w * 3, h * 3))
    for i in range(3):
        for j in range(3):
            laid.paste(tile, (i * w, j * h))
    smooth = np.asarray(laid.filter(ImageFilter.BoxBlur(1)), dtype=float)[h:2 * h, w:2 * w] * keep
    lum = luminance(smooth)
    grey = smooth @ np.array([0.299, 0.587, 0.114])
    cells = []
    for c in colours:
        t = float(luminance([int(c[i:i + 2], 16) for i in (1, 3, 5)]))
        light, dark = ratio(t, lum.max()), ratio(t, lum.min())
        worst = min(worst, light, dark)
        cells.append(f'{c} {light:.2f} / {dark:.2f}')
    print(f'{name} | {where} | grey {grey.min():.0f}-{grey.max():.0f} | ' + ' | '.join(cells))
print(f'lowest ratio: {worst:.2f}')
