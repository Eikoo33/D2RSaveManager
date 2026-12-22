"""Measures the contrast of every text of a probe page against what is behind it.

Usage: python3 -I contrast.py <rects.json> <screenshot.png> [<folder of Pillow and numpy>]
The probe page (build.py --probe) records each text with its colour and its place, then hides the texts.
The screenshot of that page shows only the backgrounds. For each text, the background is read in its rectangle,
smoothed over 3 x 3 px,
less 15% of its height at the top and at the bottom, where no letter is drawn, and 1 px on each side, and the WCAG contrast ratio is computed against its lightest and its darkest point.
"""
import json
import re
import sys

if len(sys.argv) > 3:
    sys.path.insert(0, sys.argv[3])
import numpy as np  # noqa: E402
from PIL import Image, ImageFilter  # noqa: E402


def linear(c):
    c = c / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def luminance(rgb):
    lin = linear(np.asarray(rgb, dtype=float))
    return lin[..., 0] * 0.2126 + lin[..., 1] * 0.7152 + lin[..., 2] * 0.0722


def ratio(a, b):
    hi, lo = max(a, b), min(a, b)
    return (hi + 0.05) / (lo + 0.05)


rects = json.load(open(sys.argv[1], encoding='utf-8'))
shot = Image.open(sys.argv[2]).convert('RGB').filter(ImageFilter.BoxBlur(1))
back = luminance(np.asarray(shot))
rows = {}
for r in rects:
    m = re.match(r'rgba?\((\d+), (\d+), (\d+)(?:, ([\d.]+))?', r['color'])
    if not m or (m.group(4) is not None and float(m.group(4)) < 1) or r['disabled']:
        continue
    x0, y0 = max(int(r['x']) + 1, 0), max(int(r['y'] + 0.15 * r['h']), 0)
    x1, y1 = min(int(r['x'] + r['w']), back.shape[1]), min(int(r['y'] + 0.85 * r['h']) + 1, back.shape[0])
    if x1 <= x0 or y1 <= y0:
        continue
    area = back[y0:y1, x0:x1]
    text = luminance([int(m.group(i)) for i in (1, 2, 3)])
    colour = '#%02x%02x%02x' % tuple(int(m.group(i)) for i in (1, 2, 3))
    light, dark = ratio(text, area.max()), ratio(text, area.min())
    key = (r['surface'], colour)
    worst = rows.get(key)
    if worst is None or min(light, dark) < min(worst[0], worst[1]):
        rows[key] = (light, dark, r['text'], r['size'])
for (surface, colour), (light, dark, text, size) in sorted(rows.items(), key=lambda kv: min(kv[1][0], kv[1][1])):
    print(f'{min(light, dark):5.2f} | {surface} | {colour} | lightest {light:.2f} | darkest {dark:.2f} | {size:g}px | {text}')
