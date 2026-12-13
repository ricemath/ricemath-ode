import json
import re
import subprocess
import sys

sys.path.insert(0, "docs/worker-notes")
from gen_examples import EX, QS_ERROR, QS_RESULT

ALL = {"quick_result": QS_RESULT, "quick_error": QS_ERROR, **EX}
src = "//! temporary\n"
for name, body in ALL.items():
    ind = "".join("    " + line + "\n" for line in body.splitlines())
    src += f'#[test]\nfn ex_{name}() {{\n    println!("@@{name}");\n{ind}}}\n'
open("tests/tmp_gen.rs", "w").write(src)
p = subprocess.run(
    ["cargo", "test", "--test", "tmp_gen", "--", "--nocapture", "--test-threads=1"],
    capture_output=True,
    text=True,
)
if p.returncode:
    print(p.stderr[-7000:])
    print(p.stdout[-2000:])
    sys.exit(1)
parts = re.split(r"@@(\w+)\n", p.stdout)
res = {}
for i in range(1, len(parts), 2):
    lines = []
    for line in parts[i + 1].splitlines():
        if line.startswith(("test ", "running")):
            break
        lines.append(line)
    res[parts[i]] = "\n".join(lines).rstrip("\n") + "\n"
json.dump(res, open("docs/worker-notes/outputs.json", "w"), indent=1)
print(len(res), "outputs")
