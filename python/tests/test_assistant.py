"""The installed Python package carries the same assistant catalogue as the documentation."""

import importlib.resources
import json
import unittest
from pathlib import Path


class AssistantResourceTests(unittest.TestCase):
    """Check the resource through the same API available to an installed consumer."""

    def test_package_resource_matches_documentation(self) -> None:
        """Given the package, reading its resource gives the documentation bytes."""
        resource = importlib.resources.files("pyrmathode").joinpath("assistant.json")
        document = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
        self.assertEqual(resource.read_bytes(), document.read_bytes())
        self.assertEqual(json.loads(resource.read_text(encoding="utf-8"))["library"], "pyrmathode")


if __name__ == "__main__":
    unittest.main()
