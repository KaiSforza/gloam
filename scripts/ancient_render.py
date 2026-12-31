"""Draw an ancient's coloured picture to a PNG from a dump of its cells.

    python3 scripts/ancient_render.py FONT.otf DUMP.txt OUT.png

DUMP.txt has one cell a line, `x y glyph r g b`, as the (temporary) `zz_dump_pictures` test in
view/ancient_look/tests.rs writes it when GLOAM_DUMP is set.
"""

import sys
from PIL import Image, ImageDraw, ImageFont

font_path, dump, out = sys.argv[1:4]
cw, ch = 11, 22
font = ImageFont.truetype(font_path, 18)
cells = []
for line in open(dump, encoding="utf-8"):
    x, y, g, r, gr, b = line.rstrip("\n").split(" ")
    cells.append((int(x), int(y), g, (int(r), int(gr), int(b))))
w = max(c[0] for c in cells) + 2
h = max(c[1] for c in cells) + 2
img = Image.new("RGB", (w * cw, h * ch), (18, 18, 26))
d = ImageDraw.Draw(img)
for x, y, g, col in cells:
    d.text((x * cw, y * ch), g, font=font, fill=col)
img.save(out)
