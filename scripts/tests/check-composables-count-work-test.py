#!/usr/bin/env python3
"""Exercise the composables-count-work check against the real sources and a
planted workspace holding each shape it accepts and refuses."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).absolute().parents[2]
MODULE_PATH = ROOT / "scripts" / "check-composables-count-work.py"
sys.path.insert(0, str(MODULE_PATH.parent))
SPEC = importlib.util.spec_from_file_location("check_composables_count_work", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

ROW = CHECK.SOURCES + "ui/Row.kt"


class ComposablesCountWorkTests(unittest.TestCase):
    def violations(self, text: str) -> list[str]:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            path = root / ROW
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            return CHECK.check(root, [ROW])

    def test_a_counted_composable_passes(self) -> None:
        text = (
            "@Composable\n"
            "fun Row(modifier: Modifier = Modifier) {\n"
            '    Box(modifier.padding(4.dp).countsLayout("Row"))\n'
            "}\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_an_uncounted_composable_fails(self) -> None:
        text = "@Composable\nfun Row() {\n    Box(Modifier.padding(4.dp))\n}\n"
        found = self.violations(text)
        self.assertEqual(len(found), 1)
        self.assertIn(f"{ROW}:2:", found[0])

    def test_a_count_under_another_name_fails(self) -> None:
        text = '@Composable\nfun Row() {\n    Box(Modifier.countsLayout("Cell"))\n}\n'
        self.assertEqual(len(self.violations(text)), 1)

    def test_a_count_before_the_end_of_the_chain_fails(self) -> None:
        text = (
            "@Composable\n"
            "fun Row() {\n"
            '    Box(Modifier.countsLayout("Row").padding(4.dp))\n'
            "}\n"
        )
        self.assertEqual(len(self.violations(text)), 1)

    def test_an_overload_that_passes_its_modifier_on_passes(self) -> None:
        text = (
            "@Composable\n"
            "fun Row(label: String, modifier: Modifier = Modifier) {\n"
            "    Row(listOf(label), modifier)\n"
            "}\n"
            "\n"
            "@Composable\n"
            "fun Row(labels: List<String>, modifier: Modifier = Modifier) {\n"
            '    Box(modifier.countsLayout("Row"))\n'
            "}\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_a_composition_only_overload_that_passes_its_arguments_on_passes(self) -> None:
        key = "ui/Row.kt:Row"
        CHECK.COMPOSITION_ONLY[key] = CHECK.CONTENT
        self.addCleanup(CHECK.COMPOSITION_ONLY.pop, key)
        text = (
            "@Composable\n"
            "fun Row(label: String) {\n"
            "    Row(listOf(label))\n"
            "}\n"
            "\n"
            "@Composable\n"
            "fun Row(labels: List<String>) {\n"
            "    labels.forEach { Text(it) }\n"
            "}\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_a_composable_that_returns_a_value_passes(self) -> None:
        text = (
            "@Composable\n"
            "fun rowColor(): Color {\n"
            "    return LocalContentColor.current\n"
            "}\n"
            "\n"
            "@Composable\n"
            "fun rowLabel() = stringResource(R.string.row)\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_an_expression_bodied_composable_that_emits_ui_fails(self) -> None:
        text = "@Composable\nfun Row() = Box(Modifier)\n"
        self.assertEqual(len(self.violations(text)), 1)

    def test_a_glance_file_passes(self) -> None:
        text = (
            "@Composable\n"
            "fun Row() {\n"
            "    Box(GlanceModifier.fillMaxSize())\n"
            "}\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_a_view_that_counts_passes(self) -> None:
        text = (
            "class RowView(context: Context) : View(context) {\n"
            "    override fun onMeasure(widthSpec: Int, heightSpec: Int) {\n"
            "        countsViewMeasure(this)\n"
            "        super.onMeasure(widthSpec, heightSpec)\n"
            "    }\n"
            "\n"
            "    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {\n"
            "        countsViewLayout(this)\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(self.violations(text), [])

    def test_a_view_that_does_not_count_fails(self) -> None:
        text = "class RowView(context: Context) : View(context) {\n}\n"
        found = self.violations(text)
        self.assertEqual(len(found), 2)
        self.assertIn("countsViewMeasure", found[0] + found[1])
        self.assertIn("countsViewLayout", found[0] + found[1])

    def test_a_bare_position_callback_fails(self) -> None:
        text = (
            "@Composable\n"
            "fun Row() {\n"
            '    Box(Modifier.onSizeChanged { }.countsLayout("Row"))\n'
            "}\n"
        )
        found = self.violations(text)
        self.assertEqual(len(found), 1)
        self.assertIn("onSizeChanged", found[0])

    def test_a_counted_position_callback_passes(self) -> None:
        text = (
            "@Composable\n"
            "fun Row() {\n"
            '    Box(Modifier.countsOnSizeChanged("Row") { }.countsLayout("Row"))\n'
            "}\n"
        )
        self.assertEqual(self.violations(text), [])


if __name__ == "__main__":
    unittest.main()
