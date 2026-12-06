"""Generates assets/icon.ico and assets/icon.png. Dependency-free: `python3 tools/make_icon.py`.

The icon is Fortnite's 3x3 edit grid with a staircase edit selected. Each size is rasterised
natively with signed-distance anti-aliasing (rather than downscaled) so 16px and 32px stay crisp.
"""

import math
import struct
import zlib
from pathlib import Path

ASSETS = Path(__file__).resolve().parent.parent / "assets"
ICO_SIZES = [16, 24, 32, 48, 64, 128, 256]

BG_TOP = (124, 58, 237)
BG_BOTTOM = (37, 99, 235)
SELECTED = (103, 232, 249)
# (row, col) cells of the staircase edit.
SELECTED_CELLS = {(0, 2), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)}


def rounded_rect_sdf(px, py, x0, y0, x1, y1, r):
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    qx = abs(px - cx) - ((x1 - x0) / 2 - r)
    qy = abs(py - cy) - ((y1 - y0) / 2 - r)
    outside = math.hypot(max(qx, 0.0), max(qy, 0.0))
    return outside + min(max(qx, qy), 0.0) - r


def over(dst, rgb, alpha):
    """Straight-alpha 'over' compositing of rgb@alpha onto dst=(r,g,b,a)."""
    r, g, b, a = dst
    out_a = alpha + a * (1 - alpha)
    if out_a <= 0:
        return (0.0, 0.0, 0.0, 0.0)
    mix = lambda s, d: (s * alpha + d * a * (1 - alpha)) / out_a
    return (mix(rgb[0], r), mix(rgb[1], g), mix(rgb[2], b), out_a)


def render(size):
    small = size <= 32
    # Layout in a 256-unit design space; small sizes use bigger tiles and gaps so the grid stays legible.
    margin, bg_radius = (0, 48) if small else (8, 56)
    tile, gap = (64, 16) if small else (50, 11)
    tile_radius = 10 if small else 9
    idle_alpha = 0.38 if small else 0.22
    grid = 3 * tile + 2 * gap
    origin = (256 - grid) / 2

    tiles = []
    for row in range(3):
        for col in range(3):
            x0 = origin + col * (tile + gap)
            y0 = origin + row * (tile + gap)
            tiles.append((x0, y0, x0 + tile, y0 + tile, (row, col) in SELECTED_CELLS))

    scale = size / 256
    pixels = bytearray()
    for y in range(size):
        for x in range(size):
            px, py = (x + 0.5) / scale, (y + 0.5) / scale
            color = (0.0, 0.0, 0.0, 0.0)

            d = rounded_rect_sdf(px, py, margin, margin, 256 - margin, 256 - margin, bg_radius) * scale
            coverage = min(max(0.5 - d, 0.0), 1.0)
            if coverage > 0:
                t = py / 256
                bg = tuple(BG_TOP[i] + (BG_BOTTOM[i] - BG_TOP[i]) * t for i in range(3))
                color = over(color, bg, coverage)

                for x0, y0, x1, y1, selected in tiles:
                    d_units = rounded_rect_sdf(px, py, x0, y0, x1, y1, tile_radius)
                    if selected and not small and d_units > 0:
                        glow = 0.45 * max(0.0, 1 - d_units / 14) ** 2
                        color = over(color, SELECTED, glow * coverage)
                    tile_cov = min(max(0.5 - d_units * scale, 0.0), 1.0)
                    if tile_cov > 0:
                        rgb, alpha = (SELECTED, 1.0) if selected else ((255, 255, 255), idle_alpha)
                        color = over(color, rgb, alpha * tile_cov * coverage)

            pixels += bytes(round(min(max(c, 0), 255)) for c in color[:3])
            pixels.append(round(color[3] * 255))
    return bytes(pixels)


def png(size, rgba):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    stride = size * 4
    raw = b"".join(b"\x00" + rgba[y * stride:(y + 1) * stride] for y in range(size))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


def dib(size, rgba):
    """Classic 32bpp BMP icon entry (bottom-up BGRA + empty AND mask) for maximum tool compatibility."""
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    stride = size * 4
    rows = []
    for y in reversed(range(size)):
        row = rgba[y * stride:(y + 1) * stride]
        rows.append(b"".join(bytes((row[i + 2], row[i + 1], row[i], row[i + 3])) for i in range(0, stride, 4)))
    mask_stride = ((size + 31) // 32) * 4
    return header + b"".join(rows) + b"\x00" * (mask_stride * size)


def ico(images):
    entries, blobs = b"", b""
    offset = 6 + 16 * len(images)
    for size, data in images:
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset)
        blobs += data
        offset += len(data)
    return struct.pack("<HHH", 0, 1, len(images)) + entries + blobs


def main():
    rendered = {size: render(size) for size in ICO_SIZES}
    images = [(s, png(s, rendered[s]) if s >= 256 else dib(s, rendered[s])) for s in ICO_SIZES]
    (ASSETS / "icon.ico").write_bytes(ico(images))
    (ASSETS / "icon.png").write_bytes(png(256, rendered[256]))
    print(f"wrote {ASSETS / 'icon.ico'} and {ASSETS / 'icon.png'}")


if __name__ == "__main__":
    main()
