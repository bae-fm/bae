#!/usr/bin/env python3
"""Check the GPUI render counter rule."""

import runpy
import unittest
from pathlib import Path

problems = runpy.run_path(
    str(Path(__file__).absolute().parents[1] / "check-gpui-renders-count-work.py")
)["problems"]

MARKER = "crate::ViewWorkCounter::render(window, cx);"


class GpuiRenderTests(unittest.TestCase):
    def check(self, body: str):
        return problems(
            "impl<T> gpui::Render for Row<T> where T: Copy, {"
            "fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) "
            f"-> impl IntoElement {{ {body} div() }} }}"
        )

    def test_accepts_counter_at_entry(self):
        self.assertEqual(self.check(MARKER), [])

    def test_rejects_a_missing_counter(self):
        self.assertIn("must call", self.check("// ViewWorkCounter::render(window, cx);\n")[0][1])

    def test_rejects_a_duplicate_counter(self):
        self.assertIn("must call", self.check(f"{MARKER} {MARKER}")[0][1])

    def test_rejects_a_late_counter(self):
        self.assertIn("Start render", self.check(f"if dirty {{ {MARKER} }}")[0][1])

    def test_rejects_a_counter_under_a_cfg(self):
        self.assertIn("Start render", self.check(f"#[cfg(debug_assertions)] {MARKER}")[0][1])


if __name__ == "__main__":
    unittest.main()
