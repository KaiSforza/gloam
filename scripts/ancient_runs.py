"""Print, for every row of an ancient's big picture, the runs of cells (split at 2+ spaces).

    python3 scripts/ancient_runs.py LAMPLIGHTER|GRAVEWARDEN|ASHWEATHER

Each run is shown as x0-x1, to read off the boxes of view/ancient_look.rs by number.
"""

import re
import sys

name = sys.argv[1].upper()
src = open("crates/tui/src/art/ancients.rs", encoding="utf-8").read()
m = re.search(r"const %s_ART: \[&str; \d+\] = \[\n(.*?)\n\];" % name, src, re.S)
rows = [r.strip()[1:-2] for r in m.group(1).splitlines()]
for y, r in enumerate(rows):
    runs = [(g.start(), g.end() - 1) for g in re.finditer(r"\S(?:\s?\S)*", r)]
    print(f"{y:2} " + "  ".join(f"{a}-{b}" for a, b in runs))
