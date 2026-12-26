#!/usr/bin/env python3
"""Makes letters.png from Noto Sans (SIL OFL 1.1): the letters that the game's font lacks for
the cards of notifications. Prints the widths that windows/scripts/fruitbridge.luau needs.
    letters.py NotoSans[wght].ttf"""
import os, sys
from PIL import Image, ImageDraw, ImageFont
RANGES = [(33,126),(161,383),(0x218,0x21B),(0x386,0x3CE),(0x401,0x45F),(0x490,0x491),(0x1EA0,0x1EF9),(0x2013,0x2026),(0x20AC,0x20AC),(0x2116,0x2116),(0x2122,0x2122)]
W, H, COLUMNS, SIZE = 50, 54, 34, 34
codes = [c for a, b in RANGES for c in range(a, b + 1)]
rows = -(-len(codes) // COLUMNS)
sheet = Image.new("L", (W * COLUMNS, H * rows * 2))
draw = ImageDraw.Draw(sheet)
for face, weight in enumerate((440, 640)):
    font = ImageFont.truetype(sys.argv[1], SIZE)
    font.set_variation_by_axes([weight])
    widths = ""
    for i, code in enumerate(codes):
        width = min(round(font.getlength(chr(code))), W - 8)
        widths += chr(40 + width)
        draw.text((i % COLUMNS * W + 5, (i // COLUMNS + face * rows) * H + 41), chr(code), 255, font, anchor="ls")
    print(widths)
# Nothing may touch the edge of its cell: it would show beside the next letter.
for x in range(W * COLUMNS):
    for y in range(H * rows * 2):
        if (x % W in (0, W - 1) or y % H in (0, H - 1)) and sheet.getpixel((x, y)):
            sys.exit(f"{chr(codes[(y // H % rows) * COLUMNS + x // W])} is too large")
picture = Image.merge("RGBA", [Image.new("L", sheet.size, 255)] * 3 + [sheet])
picture.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), "letters.png"), optimize=True)
print(picture.size, len(codes), rows, file=sys.stderr)
