"""Crops a PNG (8-bit RGB or RGBA, not interlaced) without any library: crop.py in out x0 y0 x1 y1."""
import struct, sys, zlib
src, dst, x0, y0, x1, y1 = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:7])
d = open(src, 'rb').read()
p, chunks = 8, []
while p < len(d):
    n, t = struct.unpack('>I4s', d[p:p + 8]); chunks.append((t, d[p + 8:p + 8 + n])); p += 12 + n
w, h, depth, ct, _, _, il = struct.unpack('>IIBBBBB', chunks[0][1])
assert depth == 8 and ct in (2, 6) and il == 0
bpp = 3 if ct == 2 else 4
raw = zlib.decompress(b''.join(c for t, c in chunks if t == b'IDAT'))
stride, prev, rows = w * bpp, bytearray(w * bpp), []
for y in range(h):
    f = raw[y * (stride + 1)]; line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
    for i in range(stride):
        a = line[i - bpp] if i >= bpp else 0; b = prev[i]; c = prev[i - bpp] if i >= bpp else 0
        if f == 1: line[i] = (line[i] + a) & 255
        elif f == 2: line[i] = (line[i] + b) & 255
        elif f == 3: line[i] = (line[i] + (a + b) // 2) & 255
        elif f == 4:
            pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
            line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
    prev = line
    if y0 <= y < y1: rows.append(b'\0' + bytes(line[x0 * bpp:x1 * bpp]))
def chunk(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c))
open(dst, 'wb').write(d[:8] + chunk(b'IHDR', struct.pack('>IIBBBBB', x1 - x0, y1 - y0, 8, ct, 0, 0, 0))
                      + chunk(b'IDAT', zlib.compress(b''.join(rows), 9)) + chunk(b'IEND', b''))
print('cropped', dst, x1 - x0, y1 - y0)
