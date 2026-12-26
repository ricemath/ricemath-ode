"""Move the text that follows the footer of a user page above the footer.

Run: python3 -I docs/worker-notes/move_footer.py <page> [<page> ...]
The footer block is the line '---' before the justanyone.com line, through the
user-page comment. Text after it moves before '## Technical notes' when that
section exists before the footer, else just before the footer. No words change.
"""

import sys
from pathlib import Path

MARK = "<!-- user-page -->"
TECH = "## Technical notes"


def move(text: str) -> str:
    lines = text.split("\n")
    start = max(i for i, line in enumerate(lines) if line == "---")
    mark = next(i for i in range(start, len(lines)) if lines[i] == MARK)
    footer = lines[start : mark + 1]
    pre = lines[:start]
    post = lines[mark + 1 :]
    while post and post[0] == "":
        post.pop(0)
    while post and post[-1] == "":
        post.pop()
    if not post:
        return text
    body = "\n".join(pre).rstrip("\n").split("\n")
    tech = [i for i, line in enumerate(body) if line == TECH]
    if tech:
        at = tech[0]
        new = body[:at] + post + [""] + body[at:]
    else:
        new = body + [""] + post
    out = new + [""] + footer
    return "\n".join(out) + "\n"


def main() -> int:
    for name in sys.argv[1:]:
        path = Path(name)
        original = path.read_text()
        path.write_text(move(original))
        print(name, "moved" if move(original) != original else "unchanged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
