#!/usr/bin/env python3
"""Renders frontend/public/favicon.svg into d2r-save-manager.ico, written twice: installer/windows/ (icon of
the setup) and backend/crates/d2r-server/icons/ (embedded in the executables), identical (build.sh checks it).

Run again (from WSL, `python3 installer/windows/make_icon.py`) whenever the favicon changes.
Standard library only: headless Edge (Windows) draws the SVG at each size on a transparent
background, in a single screenshot; the script decodes that PNG, crops each size and writes
a multi-size .ico (BMP entries up to 64 px, a PNG entry at 256 px, as Windows expects).
The work files go into installer/build/icon/ (ignored by git), on the Windows disk, where
Edge can read and write them.
"""
import struct
import subprocess
import sys
import zlib
from pathlib import Path

SIZES = [16, 24, 32, 48, 64, 256]
GAP = 8
EDGE = Path("/mnt/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe")
ROOT = Path(__file__).resolve().parents[2]
SVG = ROOT / "frontend/public/favicon.svg"
WORK = ROOT / "installer/build/icon"
OUTPUTS = [ROOT / "installer/windows/d2r-save-manager.ico",
           ROOT / "backend/crates/d2r-server/icons/d2r-save-manager.ico"]


def winpath(path: Path) -> str:
    return subprocess.run(["wslpath", "-w", str(path)], check=True, capture_output=True,
                          text=True).stdout.strip()


def render() -> Path:
    """Screenshot of every size side by side, from the left, top-aligned."""
    WORK.mkdir(parents=True, exist_ok=True)
    (WORK / "favicon.svg").write_bytes(SVG.read_bytes())
    images = "".join(
        f'<img src="favicon.svg" width="{s}" height="{s}" '
        f'style="position:absolute;left:{x}px;top:0">'
        for s, x in zip(SIZES, offsets()))
    page = WORK / "icon.html"
    page.write_text("<!doctype html><html><body style=\"margin:0;background:transparent\">"
                    + images + "</body></html>", encoding="utf-8")
    shot = WORK / "icon.png"
    shot.unlink(missing_ok=True)
    width = offsets()[-1] + SIZES[-1] + GAP
    subprocess.run([str(EDGE), "--headless=new", "--disable-gpu", "--hide-scrollbars",
                    "--force-device-scale-factor=1", "--default-background-color=00000000",
                    f"--window-size={width},{SIZES[-1] + GAP}",
                    f"--screenshot={winpath(shot)}", "--virtual-time-budget=2000",
                    "file:///" + winpath(page).replace("\\", "/")],
                   check=True, capture_output=True)
    if not shot.exists():
        sys.exit("Edge did not write the screenshot")
    return shot


def offsets() -> list[int]:
    result, x = [], 0
    for size in SIZES:
        result.append(x)
        x += size + GAP
    return result


def decode_png(data: bytes) -> tuple[int, int, list[bytearray]]:
    """Width, height and RGBA rows of an 8-bit RGBA or RGB, non-interlaced PNG."""
    pos, idat = 8, b""
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            if depth != 8 or color not in (2, 6) or interlace:
                sys.exit(f"unexpected PNG format: depth {depth}, color {color}")
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    channels = 4 if color == 6 else 3
    raw = zlib.decompress(idat)
    stride = width * channels
    rows, previous = [], bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        kind, row = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        for i in range(stride):
            a = row[i - channels] if i >= channels else 0
            b = previous[i]
            c = previous[i - channels] if i >= channels else 0
            if kind == 1:
                row[i] = (row[i] + a) & 255
            elif kind == 2:
                row[i] = (row[i] + b) & 255
            elif kind == 3:
                row[i] = (row[i] + (a + b) // 2) & 255
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                row[i] = (row[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        previous = row
        if channels == 3:
            row = bytearray(b for j in range(width) for b in (*row[3 * j:3 * j + 3], 255))
        rows.append(row)
    return width, height, rows


def crop(rows: list[bytearray], x: int, size: int) -> list[bytes]:
    return [bytes(rows[y][4 * x:4 * (x + size)]) for y in range(size)]


def encode_png(size: int, pixels: list[bytes]) -> bytes:
    def chunk(kind: bytes, body: bytes) -> bytes:
        return (struct.pack(">I", len(body)) + kind + body
                + struct.pack(">I", zlib.crc32(kind + body)))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    body = zlib.compress(b"".join(b"\0" + row for row in pixels), 9)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", body)
            + chunk(b"IEND", b""))


def encode_bmp(size: int, pixels: list[bytes]) -> bytes:
    """32-bit BGRA DIB, bottom-up, double height (colour then AND mask), as in an .ico."""
    header = struct.pack("<IiiHHIIiiII", 40, size, 2 * size, 1, 32, 0, 0, 0, 0, 0, 0)
    colour = b"".join(
        bytes(b for j in range(size) for b in (row[4 * j + 2], row[4 * j + 1], row[4 * j],
                                                 row[4 * j + 3]))
        for row in reversed(pixels))
    mask_stride = ((size + 31) // 32) * 4
    return header + colour + bytes(mask_stride * size)


def main() -> None:
    _, _, rows = decode_png(render().read_bytes())
    images = []
    for size, x in zip(SIZES, offsets()):
        pixels = crop(rows, x, size)
        images.append((size, encode_png(size, pixels) if size >= 256 else encode_bmp(size, pixels)))
    out = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for size, data in images:
        out += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    for output in OUTPUTS:
        output.write_bytes(out + b"".join(data for _, data in images))
        print(f"{output.relative_to(ROOT)}: {', '.join(str(s) for s in SIZES)} px")


if __name__ == "__main__":
    main()
