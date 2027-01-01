"""Tests of tools/bibliography.py on small samples. Run: python3 -I tests/bibliography/run.py."""

import importlib.util
import pathlib
import sys
import tempfile

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools/bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
assert SPEC is not None
assert SPEC.loader is not None
bib = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bib)

WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'
ALGO = FUNCS.replace("definition", "algorithm")
REF = 'refs = [{ work = "w1", locator = "missing", read = "none", role = "formula" }]\n'
FILES = {
    "src/m.rs": "pub fn alpha() {}\npub fn beta() {}\n",
    "docs/bibliography/works.toml": WORKS,
    "docs/bibliography/functions.toml": FUNCS,
    "docs/bibliography/first-gaps.txt": "beta\n",
    "docs/missing-citations.txt": "beta\tnext part\n",
    "docs/methods/m.md": "# M\n\n## alpha\n\n**Definition** of alpha.\n",
    "spec/s.yaml": "",
}
BOTH = {
    "docs/missing-citations.txt": "alpha\tx\nbeta\tn\n",
    "docs/bibliography/first-gaps.txt": "alpha\nbeta\n",
}


def faults(over: dict[str, str] | None = None) -> str:
    """Build a small repository with the given files changed and return the faults."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        for rel, text in {**FILES, **(over or {})}.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        return "\n".join(bib.check(bib.Register(root)))


def test_good_sample() -> None:
    """The good sample has no fault."""
    assert faults() == ""


def test_function_without_entry_is_named() -> None:
    """A public function with no entry and no gap line is named."""
    assert "beta: no entry" in faults({"docs/missing-citations.txt": ""})


def test_number_forms_inherit_plain_function_citations() -> None:
    """Generated forms need no separate entry, including in nested modules."""
    assert faults({
        "src/generated/m.rs": "pub fn alpha_f32() {}\npub fn alpha_ratio() {}\n",
        "src/generated/nested/m.rs": "pub fn beta_ratio() {}\n",
    }) == ""


def test_handwritten_number_forms_still_need_citations() -> None:
    """A suffix alone does not exempt handwritten code from the register."""
    out = faults({"src/m.rs": FILES["src/m.rs"] + "pub fn alpha_ratio() {}\n"})
    assert "alpha_ratio: no entry" in out


def test_complete_function_in_gap_list() -> None:
    """A complete function in the gap list fails."""
    assert "alpha: complete but still" in faults(BOTH)


def test_gap_not_in_first_gaps() -> None:
    """A gap name that is not in first-gaps.txt fails."""
    assert "beta: gap name is not in" in faults(
        {"docs/bibliography/first-gaps.txt": ""}
    )


def test_name_not_in_src() -> None:
    """An entry for a name that is not in src/ fails."""
    out = faults(
        {"docs/bibliography/functions.toml": FUNCS + '["ghost"]\nkind = "definition"\n'}
    )
    assert "ghost: this name does not exist" in out


def test_ref_names_no_work() -> None:
    """A ref that names no work fails."""
    ref = REF.replace("w1", "nope")
    assert "not in works.toml" in faults(
        BOTH | {"docs/bibliography/functions.toml": ALGO + ref}
    )


def test_via_and_locator() -> None:
    """A via ref with no via key and no locator fails twice."""
    ref = REF.replace("none", "via")
    out = faults(BOTH | {"docs/bibliography/functions.toml": ALGO + ref})
    assert "write `via`" in out
    assert "needs a locator" in out


def test_heading_missing() -> None:
    """A method pointer with no heading fails."""
    assert "method heading missing" in faults({"docs/methods/m.md": "# M\n"})


def test_incomplete_function_not_in_gap_list() -> None:
    """An incomplete function that is not in the gap list fails."""
    assert "alpha: not complete" in faults(
        {"docs/bibliography/functions.toml": ALGO + REF}
    )


def test_spec_claims_more_than_register() -> None:
    """A spec citation may not say more than the register."""
    spec = 'citations:\n  - source: "x"\n    work: w1\n    locator: "p. 1"\n    read: direct\n'
    assert "more than the register" in faults({"spec/s.yaml": spec})


def test_generated_file_differs() -> None:
    """The made files are in the output of --write; --check does not compare them."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        for rel, text in (FILES | {"README.md": "x\n"}).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        assert "docs/pages/bibliography.md" in bib.outputs(bib.Register(root))


def main() -> int:
    """Run every test function and report."""
    names = [n for n in globals() if n.startswith("test_")]
    for name in names:
        globals()[name]()
    sys.stdout.write(f"bibliography tests: {len(names)} passed\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
