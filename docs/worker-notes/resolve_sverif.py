"""Resolve tests/sverif.rs: keep the HEAD block, then the dev-002 block, in one region."""

import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().split("\n")
first = next(i for i, l in enumerate(lines) if l.startswith("<<<<<<< "))
last = max(i for i, l in enumerate(lines) if l.startswith(">>>>>>> "))
ours, theirs, side = [], [], None
for l in lines[first : last + 1]:
    if l.startswith("<<<<<<< "):
        side = "ours"
    elif l == "=======":
        side = "theirs"
    elif l.startswith(">>>>>>> "):
        side = None
    elif side == "ours":
        ours.append(l)
    elif side == "theirs":
        theirs.append(l)
    else:
        ours.append(l)
        theirs.append(l)
out = lines[:first] + ours + [""] + theirs + lines[last + 1 :]
open(path, "w", encoding="utf-8").write("\n".join(out))
