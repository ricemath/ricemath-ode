"""The installed Python package carries the same assistant catalogue as the documentation."""

import copy
import importlib.resources
import json
import runpy
import unittest
from pathlib import Path

import pyrmathode


class AssistantResourceTests(unittest.TestCase):
    """Check the resource through the same API available to an installed consumer."""

    def test_package_resource_matches_documentation(self) -> None:
        """Given the package, reading its resource gives the documentation bytes."""
        resource = importlib.resources.files("pyrmathode").joinpath("assistant.json")
        document = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
        assert resource.read_bytes() == document.read_bytes()
        assert json.loads(resource.read_text(encoding="utf-8"))["library"] == "pyrmathode"

    def test_checker_rejects_missing_entries_and_wrong_outputs(self) -> None:
        """Given missing entries or altered outputs, the checker names each fault."""
        root = Path(__file__).resolve().parents[2]
        checker = runpy.run_path(str(root / "tools/check_assistant.py"))
        data = json.loads((root / "docs/assistant/functions.json").read_text(encoding="utf-8"))
        questions = [
            line.split("\t")
            for line in (root / "docs/assistant/questions.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
        ]
        functions = checker["public"](pyrmathode)
        assert set(functions) == {entry["function"] for entry in data["functions"]}
        assert not checker["check"](data, questions, functions)
        for index, entry in enumerate(data["functions"]):
            missing = copy.deepcopy(data)
            del missing["functions"][index]
            assert f"{entry['function']}: no entry" in checker["check"](
                missing, questions, functions
            )
            wrong = copy.deepcopy(data)
            wrong["functions"][index]["example"]["result"] = "incorrect"
            assert any(
                message.startswith(f"{entry['function']}: the example gives")
                for message in checker["check"](wrong, questions, functions)
            )
        assert not checker["self_test"](data, questions, functions)

    def test_nonfinite_record_fields_have_valid_json_forms(self) -> None:
        """Given non-finite option fields, catalogue serialization remains strict JSON."""
        root = Path(__file__).resolve().parents[2]
        checker = runpy.run_path(str(root / "tools/check_assistant.py"))
        values = [float("inf"), float("-inf"), float("nan")]
        result = checker["simple"](values)
        assert result == ["inf", "-inf", "nan"]
        assert json.loads(json.dumps(result, allow_nan=False)) == result

    def test_examples_leave_catalogue_arguments_unchanged(self) -> None:
        """Given examples with mutable inputs, repeated checks preserve their arguments."""
        root = Path(__file__).resolve().parents[2]
        checker = runpy.run_path(str(root / "tools/check_assistant.py"))
        data = json.loads((root / "docs/assistant/functions.json").read_text(encoding="utf-8"))
        before = copy.deepcopy(data)
        functions = checker["public"](pyrmathode)
        for entry in data["functions"]:
            assert checker["same"](
                checker["run"](functions[entry["function"]], entry), entry["example"]["result"]
            )
        assert data == before


if __name__ == "__main__":
    unittest.main()
