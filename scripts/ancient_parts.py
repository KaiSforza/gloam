"""List the separate objects (8-connected non-space cells) in an ancient's big picture.

    python3 scripts/ancient_parts.py LAMPLIGHTER|GRAVEWARDEN|ASHWEATHER

Prints each object's bounding box as the Box4(x0, x1, y0, y1) of view/ancient_look.rs, its cell
count, and for each row the first and last column it occupies (to see where boxes overlap).
"""

import re
import sys

name = sys.argv[1].upper()
src = open("crates/tui/src/art/ancients.rs", encoding="utf-8").read()
m = re.search(r"const %s_ART: \[&str; \d+\] = \[\n(.*?)\n\];" % name, src, re.S)
rows = [r.strip()[1:-2] for r in m.group(1).splitlines()]
cells = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c != " "}
seen = set()
objs = []
for start in sorted(cells, key=lambda p: (p[1], p[0])):
    if start in seen:
        continue
    stack, comp = [start], []
    seen.add(start)
    while stack:
        x, y = stack.pop()
        comp.append((x, y))
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                n = (x + dx, y + dy)
                if n in cells and n not in seen:
                    seen.add(n)
                    stack.append(n)
    objs.append(comp)
for comp in sorted(objs, key=lambda c: -len(c)):
    xs = [p[0] for p in comp]
    ys = [p[1] for p in comp]
    if len(comp) < 6:
        continue
    print(f"Box4({min(xs)}, {max(xs)}, {min(ys)}, {max(ys)})  cells={len(comp)}")
    if len(sys.argv) > 2:
        for y in range(min(ys), max(ys) + 1):
            row = [p[0] for p in comp if p[1] == y]
            print(f"   y={y}: {min(row)}..{max(row)}")
