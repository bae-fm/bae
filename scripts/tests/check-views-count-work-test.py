#!/usr/bin/env python3
"""Exercise the views-count-work check against the real sources and a planted
workspace holding each shape of View struct it reads."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
MODULE_PATH = ROOT / "scripts" / "check-views-count-work.py"
sys.path.insert(0, str(MODULE_PATH.parent))
SPEC = importlib.util.spec_from_file_location("check_views_count_work", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

VIEWS = "bae-macos/bae/bae/Views/Row.swift"
GRID = "bae-macos/bae/bae/Views/Components/MacFactsGrid.swift"

COUNTED = """/// A row.
struct Row: View {
    @CountsBody(Row.self) private var countsBody

    var body: some View {
        Text("")
            .countsLayout(countsBody)
    }
}
"""


class ViewsCountWorkTests(unittest.TestCase):
    def violations(self, files: dict[str, str]) -> list[str]:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            for relative, text in files.items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            return CHECK.check(root, list(files))

    def test_production_tree_passes(self) -> None:
        self.assertEqual(CHECK.check(ROOT), [])

    def test_a_counted_view_passes(self) -> None:
        self.assertEqual(self.violations({VIEWS: COUNTED}), [])

    def test_a_baekit_view_without_the_property_fails(self) -> None:
        kit = "BaeKit/Sources/BaeKit/Views/Row.swift"
        found = self.violations(
            {kit: COUNTED.replace("    @CountsBody(Row.self) private var countsBody\n", "")}
        )
        self.assertEqual(len(found), 1)
        self.assertIn(f"{kit}:2: Row lacks", found[0])

    def test_an_ios_view_without_the_property_fails(self) -> None:
        ios = "bae-ios/bae/bae/Components/Row.swift"
        found = self.violations(
            {ios: COUNTED.replace("    @CountsBody(Row.self) private var countsBody\n", "")}
        )
        self.assertEqual(len(found), 1)
        self.assertIn(f"{ios}:2: Row lacks", found[0])

    def test_a_view_without_the_property_fails(self) -> None:
        found = self.violations(
            {VIEWS: COUNTED.replace("    @CountsBody(Row.self) private var countsBody\n", "")}
        )
        self.assertEqual(len(found), 1)
        self.assertIn(
            f"{VIEWS}:2: Row lacks `@CountsBody(Row.self) private var countsBody`",
            found[0],
        )

    def test_a_property_that_names_another_view_fails(self) -> None:
        found = self.violations({VIEWS: COUNTED.replace("CountsBody(Row", "CountsBody(Tile")})
        self.assertEqual(len(found), 1)
        self.assertIn("Row lacks", found[0])

    def test_a_body_that_does_not_count_its_layout_fails(self) -> None:
        found = self.violations(
            {VIEWS: COUNTED.replace("            .countsLayout(countsBody)\n", "")}
        )
        self.assertEqual(len(found), 2)
        self.assertIn("Row's body reads `countsBody` 0 times", found[0])
        self.assertIn(
            "Row's body does not end with `.countsLayout(countsBody)`", found[1]
        )

    def test_a_generic_view_over_lines_is_read(self) -> None:
        found = self.violations(
            {
                VIEWS: "private struct Row<\n    Content: View\n>: Equatable, View\n"
                "where Content: Equatable {\n"
                "    @CountsBody(Row.self)\n    private var countsBody\n"
                "    var body: some View {\n        Group {\n"
                "            if true { Text(\"\") }\n        }\n"
                "        .countsLayout(countsBody)\n    }\n}\n"
            }
        )
        self.assertEqual(found, [])

    BODY_ONLY_VIEW = (
        "struct MacFact<Value: View>: View {\n"
        "    @CountsBody(MacFact.self) private var countsBody\n"
        "    var body: some View {\n"
        "        // swiftlint:disable:next redundant_discardable_let\n"
        "        let _ = countsBody\n"
        "        GridRow {}\n    }\n}\n"
    )

    def test_a_body_only_view_reads_the_property_and_skips_the_layout_count(
        self,
    ) -> None:
        self.assertEqual(self.violations({GRID: self.BODY_ONLY_VIEW}), [])

    def test_a_body_only_view_that_counts_its_layout_fails(self) -> None:
        found = self.violations(
            {
                GRID: self.BODY_ONLY_VIEW.replace(
                    "        let _ = countsBody\n", ""
                ).replace("GridRow {}", "GridRow {}.countsLayout(countsBody)")
            }
        )
        self.assertEqual(len(found), 1)
        self.assertIn("MacFact counts its body runs only", found[0])

    def test_a_body_that_reads_the_property_twice_fails(self) -> None:
        found = self.violations(
            {
                VIEWS: COUNTED.replace(
                    "        Text(\"\")\n",
                    "        let _ = countsBody\n        Text(\"\")\n",
                )
            }
        )
        self.assertEqual(len(found), 1)
        self.assertIn("Row's body reads `countsBody` 2 times", found[0])

    def test_a_body_only_entry_without_its_view_fails(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            found = CHECK.check(root)
        self.assertEqual(len(found), len(CHECK.BODY_ONLY))
        self.assertIn(
            "scripts/check-views-count-work.py: BODY_ONLY names "
            f"{GRID}:MacFact, which is no view",
            found,
        )

    def test_a_struct_that_is_no_view_passes(self) -> None:
        self.assertEqual(
            self.violations(
                {
                    VIEWS: "struct Model: Equatable {\n}\n"
                    "struct Box<Content: View> {\n}\n"
                    "struct Tile: ViewModifier {\n}\n"
                }
            ),
            [],
        )

    def test_a_view_outside_the_app_passes(self) -> None:
        self.assertEqual(
            self.violations(
                {"bae-macos/bae/baeAppTests/Host.swift": "struct Host: View {\n}\n"}
            ),
            [],
        )


if __name__ == "__main__":
    unittest.main()
