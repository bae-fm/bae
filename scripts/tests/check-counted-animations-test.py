#!/usr/bin/env python3
"""Exercise the counted-animations check against the real sources and a
planted workspace holding each shape of animation call it reads."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).absolute().parents[2]
MODULE_PATH = ROOT / "scripts" / "check-counted-animations.py"
sys.path.insert(0, str(MODULE_PATH.parent))
SPEC = importlib.util.spec_from_file_location("check_counted_animations", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

VIEW = "apps/bae-macos/bae/Modules/Views/Row.swift"


class CountedAnimationsTests(unittest.TestCase):
    def violations(self, text: str, relative: str = VIEW) -> list[str]:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            path = root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            return CHECK.check(root, [relative])

    def test_refuses_with_animation(self) -> None:
        found = self.violations(
            "func open() {\n    withAnimation(.easeIn) { shown = true }\n}\n"
        )
        self.assertEqual(len(found), 1)
        self.assertIn(f"{VIEW}:2:", found[0])
        self.assertIn("withCountedAnimation", found[0])

    def test_refuses_with_animation_in_the_ios_app(self) -> None:
        found = self.violations(
            "func open() {\n    withAnimation(.easeIn) { shown = true }\n}\n",
            "apps/bae-ios/bae/Modules/IosComponents/Row.swift",
        )
        self.assertEqual(len(found), 1)
        self.assertIn("withCountedAnimation", found[0])

    def test_refuses_an_animation_modifier_with_a_value(self) -> None:
        found = self.violations(
            "let row = Text(\"\")\n"
            "    .animation(\n        .easeInOut(duration: 0.2),\n"
            "        value: active\n    )\n"
        )
        self.assertEqual(len(found), 1)
        self.assertIn(f"{VIEW}:2:", found[0])
        self.assertIn("countedAnimation", found[0])

    def test_allows_the_modifier_that_turns_animation_off(self) -> None:
        self.assertEqual(
            self.violations("let row = Text(\"\").animation(nil, value: tab)\n"),
            [],
        )

    def test_allows_the_counted_helpers(self) -> None:
        self.assertEqual(
            self.violations(
                "func open() {\n"
                "    withCountedAnimation(.easeIn) { shown = true }\n"
                "}\n"
                "let row = Text(\"\").countedAnimation(.easeIn, value: shown)\n"
            ),
            [],
        )

    def test_allows_a_core_animation_call_with_labeled_arguments(self) -> None:
        self.assertEqual(
            self.violations(
                "let run = motion.animation(keyPath: \"bounds\", value: width)\n"
            ),
            [],
        )

    def test_refuses_a_bare_transaction_completion(self) -> None:
        found = self.violations(
            "func slide() {\n    CATransaction.begin()\n"
            "    CATransaction.setCompletionBlock { ended() }\n"
            "    CATransaction.commit()\n}\n"
        )
        self.assertEqual(len(found), 1)
        self.assertIn(f"{VIEW}:3:", found[0])
        self.assertIn("commitCountedTransaction", found[0])

    def test_allows_the_completion_of_the_counted_transaction(self) -> None:
        self.assertEqual(
            self.violations(
                "func commit() {\n"
                "    CATransaction.setCompletionBlock { ended() }\n}\n",
                CHECK.COUNTED_TRANSACTION,
            ),
            [],
        )

    def test_reads_no_comment_or_string(self) -> None:
        self.assertEqual(
            self.violations(
                "/// Unlike `withAnimation(.easeIn)`, counts.\n"
                "let words = \"withAnimation(.easeIn)\"\n"
            ),
            [],
        )


if __name__ == "__main__":
    unittest.main()
