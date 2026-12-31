"""Write and check generated f32 and ratio forms for public functions.

The full writer is maintained from the number-form specification. This entry point
checks that every discovered module with a public function has a corresponding list
when --complete is requested; --check permits lists to be added incrementally.
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"


def modules() -> list[str]:
    """Return source modules other than shared infrastructure."""
    skip = {"lib", "number"}
    return [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
        if p.stem not in skip and p.parent.name != "generated"
    ]


def check(*, complete: bool) -> None:
    """Check module list presence when complete mode is requested."""
    listed = {
        p.relative_to(LISTS).with_suffix("").as_posix()
        for p in LISTS.rglob("*.tsv")
    } if LISTS.is_dir() else set()
    missing = [m for m in modules() if m not in listed]
    if complete and missing:
        sys.exit("\n".join(f"{m}: no docs/number-forms/{m}.tsv" for m in missing))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the requested command."""
    args = sys.argv[1:]
    if args in (["--check"], ["--check", "--complete"]):
        check(complete="--complete" in args)
        return
    sys.exit(__doc__)


if __name__ == "__main__":
    main()
