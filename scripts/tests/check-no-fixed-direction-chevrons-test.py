#!/usr/bin/env python3
"""Check the rule against GPUI views that name a left or right chevron."""

import runpy
import unittest
from pathlib import Path

check = runpy.run_path(
    str(Path(__file__).absolute().parents[1] / "check-no-fixed-direction-chevrons.py")
)


class ChevronTests(unittest.TestCase):
    def test_rejects_a_left_chevron(self):
        self.assertEqual(check["problems"]('let icon =\n    "chevron_left.svg";'), [2])

    def test_rejects_a_right_chevron(self):
        self.assertEqual(check["problems"]('symbol("chevron_right.svg")'), [1])

    def test_accepts_a_chevron_of_the_reading_direction(self):
        self.assertEqual(check["problems"]("symbol(direction.forward_symbol())"), [])

    def test_accepts_a_chevron_that_points_down(self):
        self.assertEqual(check["problems"]('symbol("chevron_down.svg")'), [])

    def test_checks_the_app_rust(self):
        self.assertTrue(check["checked"]("apps/bae-gpui/album-page/src/page.rs"))

    def test_leaves_the_file_that_picks_by_direction(self):
        self.assertFalse(check["checked"]("apps/bae-gpui/bae-kit/src/text_direction.rs"))

    def test_leaves_the_list_of_pictures(self):
        self.assertFalse(check["checked"]("apps/bae-gpui/bae-kit/src/assets.rs"))

    def test_leaves_a_test_beside_its_code(self):
        self.assertFalse(check["checked"]("apps/bae-gpui/bae-kit/src/words_tests.rs"))

    def test_leaves_a_test_folder(self):
        self.assertFalse(check["checked"]("apps/bae-gpui/app-host/tests/storage/main.rs"))


if __name__ == "__main__":
    unittest.main()
