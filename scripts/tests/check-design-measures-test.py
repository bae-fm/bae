#!/usr/bin/env python3
"""Run the design measures check on component CSS and JavaScript that take
their type, spacing and radii from tokens, on CSS and JavaScript that write
them as literals, and on text that leaves its line height to the browser."""

from __future__ import annotations

import json
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).absolute().parents[2]
CHECK = ROOT / "scripts" / "check-design-measures.py"
SOURCE = "design/system/components/src/10-a.css"
SCRIPT = "design/system/components/src/10-a.js"
# Type styles as tokens.json writes them: body and detail have a line height,
# android-fine has none.
TOKENS = {
    "type": {
        "groups": [
            {"styles": [{"name": "body", "lineHeight": "16px"}, {"name": "detail", "lineHeight": "15px"}]},
            {"styles": [{"name": "android-fine"}]},
        ]
    }
}


class DesignMeasuresTests(unittest.TestCase):
    def run_check(self, css: str, path: str = SOURCE) -> subprocess.CompletedProcess[str]:
        with tempfile.TemporaryDirectory() as directory:
            file = Path(directory) / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(css)
            tokens = Path(directory) / "design/system/tokens.json"
            tokens.parent.mkdir(parents=True, exist_ok=True)
            tokens.write_text(json.dumps(TOKENS))
            return subprocess.run(
                ["python3", str(CHECK), path], cwd=directory, capture_output=True, text=True
            )

    def test_type_from_token_variables_passes(self) -> None:
        found = self.run_check(
            ".a { font: var(--type-body-weight) var(--type-body-size)/var(--type-body-line-height) var(--font-sans); }\n"
            ".b { font-size: var(--type-detail-size); line-height: var(--type-detail-line-height); }\n"
            ".c { font: inherit; line-height: normal; height: 20px; }\n"
            ".d { font: var(--type-body-weight) var(--type-body-size)/var(--h, var(--size-control)) var(--font-sans); }\n"
        )
        self.assertEqual((found.returncode, found.stderr), (0, ""))

    def test_each_literal_measure_fails_at_its_line(self) -> None:
        found = self.run_check(
            "/* 13px in a comment is no measure */\n"
            ".a { font: 400 13px var(--font-sans); }\n"
            ".b { color: red; font-size: 11px; }\n"
            ".c { font-weight: bold; }\n"
            ".d {\n  line-height: 1.2;\n}\n"
        )
        self.assertEqual(found.returncode, 1)
        lines = [line.split(": ")[0] for line in found.stderr.splitlines()]
        self.assertEqual(lines, [f"{SOURCE}:2", f"{SOURCE}:3", f"{SOURCE}:4", f"{SOURCE}:6"])

    def test_spacing_and_radii_from_tokens_pass(self) -> None:
        found = self.run_check(
            ".a { padding: 0 var(--space-edge); margin: calc(-1 * var(--space-group)) auto; }\n"
            ".b { gap: var(--space-related); margin: calc((1lh - var(--size-control)) / 2) 0; }\n"
            ".c { border-radius: var(--radius-card) var(--radius-card) 0 0; }\n"
            ".d { border-radius: 999px; border-top-left-radius: 0; width: 300px; }\n"
        )
        self.assertEqual((found.returncode, found.stderr), (0, ""))

    def test_each_literal_spacing_or_radius_fails_at_its_line(self) -> None:
        found = self.run_check(
            ".a { padding: 0 16px; }\n"
            ".b { margin-left: calc(var(--space-edge) - 12px); }\n"
            ".c { gap: 0.5em; }\n"
            ".d { border-radius: 8px; }\n"
            ".e { border-bottom-right-radius: 4px; }\n"
            ".f { margin-top: -4px; }\n"
        )
        self.assertEqual(found.returncode, 1)
        lines = [line.split(": ")[0] for line in found.stderr.splitlines()]
        self.assertEqual(lines, [f"{SOURCE}:{n}" for n in range(1, 7)])

    def test_a_drawing_named_in_the_check_keeps_its_measure(self) -> None:
        found = self.run_check(
            ".bae-a-key-mod { font-size: 13px; }\n.bae-m-titlebar { padding: 0 var(--space-edge) 0 80px; }\n"
        )
        self.assertEqual((found.returncode, found.stderr), (0, ""))

    def test_import_before_a_rule_keeps_its_selector(self) -> None:
        found = self.run_check(
            '@import url("../tokens.css");\n'
            ".bae-a-key-mod { font-size: 13px; }\n"
            ".other { font-size: 13px; }\n"
        )
        self.assertEqual(found.returncode, 1)
        [problem] = found.stderr.splitlines()
        self.assertIn(f"{SOURCE}:3: `.other` sets font-size: 13px", problem)

    def test_script_measures_from_tokens_or_other_measures_pass(self) -> None:
        found = self.run_check(
            "// fontSize: 11 in a comment is no measure\n"
            "h('span', { style: { fontSize: 'var(--type-detail-size)', lineHeight: 'var(--type-detail-line-height)', fontWeight: \"var(--type-chip-weight)\" } });\n"
            "h('div', { style: { padding: '0 var(--space-related)', gap: 0, marginTop: 'calc(-1 * var(--space-line))' } });\n"
            "h(Artwork, { radius: 'radius-artwork', size: 56 });\n"
            "h('div', { style: { fontSize: s * 0.4, paddingLeft: 'calc(var(--space-related) + ' + hang + 'px)', borderRadius: 999 } });\n",
            path=SCRIPT,
        )
        self.assertEqual((found.returncode, found.stderr), (0, ""))

    def test_each_literal_script_measure_fails_at_its_line(self) -> None:
        found = self.run_check(
            "h('span', { style: { fontSize: 11.5 } });\n"
            "h('span', { style: { font: '700 22px var(--font-sans)' } });\n"
            "h('div', { style: { padding: '8px 12px' } });\n"
            "h('div', { style: { marginLeft: -4 } });\n"
            "h(Artwork, { radius: 6 });\n"
            "h('div', { style: { borderTopLeftRadius: '4px' } });\n",
            path=SCRIPT,
        )
        self.assertEqual(found.returncode, 1)
        lines = [line.split(": ")[0] for line in found.stderr.splitlines()]
        self.assertEqual(lines, [f"{SCRIPT}:{n}" for n in range(1, 7)])

    def test_text_that_leaves_its_line_height_to_the_browser_fails_at_its_rule(self) -> None:
        found = self.run_check(
            ".a { font: var(--type-body-weight) var(--type-body-size) var(--font-sans); }\n"
            ".b { font: var(--type-detail-weight) var(--type-detail-size)/normal var(--font-sans); }\n"
            ".c { font-size: var(--type-body-size); line-height: normal; }\n"
            ".d { font-size: var(--type-detail-size); }\n"
        )
        self.assertEqual(found.returncode, 1)
        lines = [line.split(": ")[0] for line in found.stderr.splitlines()]
        self.assertEqual(lines, [f"{SOURCE}:{n}" for n in range(1, 5)])

    def test_a_style_with_no_line_height_or_a_line_from_another_rule_passes(self) -> None:
        found = self.run_check(
            ".a { font: var(--type-android-fine-weight) var(--type-android-fine-size) var(--font-android); }\n"
            ".bae-m-btn-small { font-size: var(--type-detail-size); }\n"
        )
        self.assertEqual((found.returncode, found.stderr), (0, ""))

    def test_a_script_style_that_leaves_its_line_height_to_the_browser_fails(self) -> None:
        found = self.run_check(
            "h('div', { style: { font: 'var(--type-body-weight) var(--type-body-size) var(--font-sans)' } });\n"
            "h('div', { style: { fontSize: 'var(--type-detail-size)' } });\n"
            "h('div', { style: { font: 'var(--type-body-weight) var(--type-body-size)/var(--type-body-line-height) var(--font-sans)' } });\n",
            path=SCRIPT,
        )
        self.assertEqual(found.returncode, 1)
        lines = [line.split(": ")[0] for line in found.stderr.splitlines()]
        self.assertEqual(lines, [f"{SCRIPT}:1", f"{SCRIPT}:2"])

    def test_files_outside_the_component_sources_are_not_read(self) -> None:
        found = self.run_check(".a { font-size: 11px; }\n", path="design/mocks/a.css")
        self.assertEqual((found.returncode, found.stderr), (0, ""))


if __name__ == "__main__":
    unittest.main()
