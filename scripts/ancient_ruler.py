"""Print an ancient's big picture from crates/tui/src/art/ancients.rs with a column ruler.

    python3 scripts/ancient_ruler.py LAMPLIGHTER|GRAVEWARDEN|ASHWEATHER [X0 X1]

The colour boxes in view/ancient_look.rs are in these coordinates (x = column, y = row). With
X0 and X1 only those columns are shown (and the ruler says which).
"""

import re
import sys

name = sys.argv[1].upper()
src = open("crates/tui/src/art/ancients.rs", encoding="utf-8").read()
m = re.search(r"const %s_ART: \[&str; \d+\] = \[\n(.*?)\n\];" % name, src, re.S)
rows = [r.strip()[1:-2] for r in m.group(1).splitlines()]
width = max(len(r) for r in rows)
x0, x1 = (int(sys.argv[2]), int(sys.argv[3]) + 1) if len(sys.argv) > 3 else (0, width)
print("    " + "".join(str(i // 100 % 10) if i % 10 == 0 else " " for i in range(x0, x1)))
print("    " + "".join(str(i // 10 % 10) if i % 10 == 0 else " " for i in range(x0, x1)))
print("    " + "".join(str(i % 10) for i in range(x0, x1)))
for y, r in enumerate(rows):
    print(f"{y:3} {r[x0:x1]}")
