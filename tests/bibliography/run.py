"""Tests of tools/bibliography.py on small samples. Run: python3 -I tests/bibliography/run.py."""

import importlib.util
import pathlib
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    "bibliography", HERE.parent.parent / "tools/bibliography.py"
)
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = "pub fn alpha() {}\npub fn beta() {}\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHOD = "# M\n\n## alpha\n\n**Definition** of alpha.\n"
FUNCS = '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n'


def sample(
    src=SRC,
    works=WORKS,
    funcs=FUNCS,
    method=METHOD,
    first="beta\n",
    gaps="beta\tnext part\n",
):
    """Build a small repository and return the faults of the check."""
    tmp = tempfile.TemporaryDirectory()
    root = pathlib.Path(tmp.name)
    for rel, text in {
        "src/m.rs": src,
        "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": funcs,
        "docs/bibliography/first-gaps.txt": first,
        "docs/missing-citations.txt": gaps,
        "docs/methods/m.md": method,
    }.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text)
    (root / "spec").mkdir()
    return tmp, bib.check(bib.Register(root))


class Check(unittest.TestCase):
    """Each rule of --check fails on a small sample and the good sample passes."""

    def faults(self, **kw):
        tmp, errs = sample(**kw)
        tmp.cleanup()
        return "\n".join(errs)

    def test_good_sample(self):
        self.assertEqual(self.faults(), "")

    def test_function_without_entry_is_named(self):
        self.assertIn("beta: no entry", self.faults(gaps="", first="beta\n"))

    def test_complete_function_in_gap_list(self):
        self.assertIn(
            "alpha: complete but still",
            self.faults(gaps="alpha\tx\nbeta\tnext part\n", first="alpha\nbeta\n"),
        )

    def test_gap_not_in_first_gaps(self):
        self.assertIn("beta: gap name is not in", self.faults(first=""))

    def test_name_not_in_src(self):
        self.assertIn(
            "ghost: this name does not exist",
            self.faults(funcs=FUNCS + '["ghost"]\nkind = "definition"\n'),
        )

    def test_ref_names_no_work(self):
        f = (
            FUNCS.replace("definition", "algorithm")
            + 'refs = [{ work = "nope", locator = "missing", read = "none", role = "formula" }]\n'
        )
        self.assertIn(
            "not in works.toml",
            self.faults(funcs=f, gaps="alpha\tx\nbeta\tn\n", first="alpha\nbeta\n"),
        )

    def test_via_and_locator(self):
        ref = 'refs = [{ work = "w1", locator = "missing", read = "via", role = "formula" }]\n'
        out = self.faults(
            funcs=FUNCS + ref, gaps="alpha\tx\nbeta\tn\n", first="alpha\nbeta\n"
        )
        self.assertIn("write `via`", out)
        self.assertIn("needs a locator", out)

    def test_heading_missing(self):
        self.assertIn("method heading missing", self.faults(method="# M\n"))

    def test_incomplete_function_not_in_gap_list(self):
        f = (
            FUNCS.replace("definition", "algorithm")
            + 'refs = [{ work = "w1", locator = "missing", read = "none", role = "formula" }]\n'
        )
        self.assertIn("alpha: not complete", self.faults(funcs=f))

    def test_spec_claims_more_than_register(self):
        tmp, _ = sample()
        root = pathlib.Path(tmp.name)
        (root / "spec/s.yaml").write_text(
            'citations:\n  - source: "x"\n    work: w1\n    locator: "p. 1"\n    read: direct\n'
        )
        errs = bib.check(bib.Register(root))
        tmp.cleanup()
        self.assertTrue(any("more than the register" in e for e in errs))

    def test_generated_file_differs(self):
        tmp, _ = sample()
        root = pathlib.Path(tmp.name)
        (root / "README.md").write_text("x\n")
        out = bib.outputs(bib.Register(root))
        tmp.cleanup()
        self.assertIn("docs/pages/bibliography.md", out)


if __name__ == "__main__":
    unittest.main()
