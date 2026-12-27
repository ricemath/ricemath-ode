"""Check that each wheel in FOLDER holds the licence files (standard library only).

Each .whl must have <name>.dist-info/licenses/<file> for LICENSE-MIT, LICENSE-APACHE and NOTICE,
and each file must equal the root file of the same name. Line ends are compared as LF, because
Windows can change them. Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
"""

import pathlib
import sys
import zipfile

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends made LF."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel: pathlib.Path, roots: dict[str, bytes]) -> list[str]:
    """Return the problems of one wheel, or an empty list."""
    try:
        archive = zipfile.ZipFile(wheel)
    except (OSError, zipfile.BadZipFile) as error:
        return [f"{wheel.name}: cannot open the wheel: {error}"]
    problems = []
    with archive:
        names = archive.namelist()
        for name in LICENCE_FILES:
            matches = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
            if not matches:
                problems.append(f"{wheel.name}: no *.dist-info/licenses/{name}")
                continue
            problems.extend(
                f"{wheel.name}: {member} differs from the root {name}"
                for member in matches
                if normal(archive.read(member)) != normal(roots[name])
            )
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return 0 when all pass."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    roots = {}
    for name in LICENCE_FILES:
        path = ROOT / name
        if not path.is_file():
            print(
                f"check_wheel_licences: ERROR: {name} is missing in the repository root",
                file=sys.stderr,
            )
            return 1
        roots[name] = path.read_bytes()
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl file in {folder}", file=sys.stderr)
        return 1
    problems = []
    for wheel in wheels:
        problems.extend(check_wheel(wheel, roots))
    if problems:
        for problem in problems:
            print(f"check_wheel_licences: ERROR: {problem}", file=sys.stderr)
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
