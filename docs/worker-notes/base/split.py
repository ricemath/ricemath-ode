import re, sys
p = sys.argv[1]
out = []
for line in open(p).read().split("\n"):
    if len(line) <= 100:
        out.append(line); continue
    m = re.match(r'^(\s*)((?:"[^"]*": )?)(f?)"((?:[^"\\]|\\.)*)"(,?)$', line)
    if not m:
        print("SKIP", line[:60]); out.append(line); continue
    ind, key, f, body, comma = m.groups()
    prefix = ind + key
    first = True
    while True:
        cur = (prefix if first else ind + ("    " if key else "")) 
        avail = 100 - len(cur) - len(f) - 3
        if len(body) <= avail:
            out.append(f'{cur}{f}"{body}"{comma}'); break
        cut = body.rfind(" ", 0, avail) + 1
        out.append(f'{cur}{f}"{body[:cut]}"'); body = body[cut:]; first = False
open(p, "w").write("\n".join(out))
