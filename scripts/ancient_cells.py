"""Print the cells of one row range of an ancient's picture as x:glyph pairs.

    python3 scripts/ancient_cells.py ASHWEATHER Y0 Y1 X0 X1

Used to read exact columns when placing the colour boxes of view/ancient_look.rs.
"""

import re
import sys

name = sys.argv[1].upper()
y0, y1, x0, x1 = (int(a) for a in sys.argv[2:6])
src = open("crates/tui/src/art/ancients.rs", encoding="utf-8").read()
m = re.search(r"const %s_ART: \[&str; \d+\] = \[\n(.*?)\n\];" % name, src, re.S)
rows = [r.strip()[1:-2] for r in m.group(1).splitlines()]
for y in range(y0, y1 + 1):
    cells = [f"{x}:{c}" for x, c in enumerate(rows[y]) if x0 <= x <= x1 and c != " "]
    print(f"{y:2} " + " ".join(cells))
