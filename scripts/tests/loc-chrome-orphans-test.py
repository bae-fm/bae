import contextlib
import io
from pathlib import Path
import runpy
import sys
import tempfile
import unittest
from unittest.mock import patch


class SharedKeys(unittest.TestCase):
    def test_last_caller(self):
        checker = runpy.run_path(str(Path(__file__).parents[1] / "loc-chrome-orphans.py"))
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)

            def write(name, source):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(source)
                return name

            keys = [
                "ui.shared", "ui.shared.more", "ui.gpui", "ui.ios",
                "ui.android-label", "ui.android-menu", "ui.orphan",
            ]
            write(
                "bae-bridge/loc/catalog.toml",
                "\n".join(f'[messages."{key}"]\nvalue = "Label"' for key in keys),
            )
            mac = "apps/bae-macos/bae/Modules/Library/Library.swift"
            swift = 'let other = "ui.shared.more"\n// let former = "ui.shared"\n'
            write(mac, swift + 'let label = "ui.shared"\n')
            files = [
                [
                    mac,
                    write(
                        "apps/bae-macos/bae/TestModules/LibraryTests.swift",
                        'let label = "ui.shared"',
                    ),
                ],
                [
                    write(
                        "apps/BaeKit/Sources/BaeKit/Generated/Table.swift",
                        'let label = "ui.shared"',
                    ),
                ],
                [
                    write(
                        "apps/bae-gpui/src/main.rs",
                        'const LABEL: &str = r#"ui.gpui"#;\n'
                        '#[cfg(test)] const FIXTURE: &str = "ui.shared";',
                    ),
                ],
                [
                    write(
                        "apps/bae-ios/bae/Modules/IosLibrary/Library.swift",
                        'let label = #"ui.ios"#',
                    ),
                ],
                [
                    write(
                        "apps/bae-android/app/src/main/res/layout/queue.xml",
                        '<!-- <View label="@string/ui_shared"/> -->\n'
                        '<View label="@string/ui_android_label"/>',
                    ),
                    write(
                        "apps/bae-android/app/src/main/res/values/strings.xml",
                        '<resources><string name="ui_shared">ui.shared</string></resources>',
                    ),
                ],
                [
                    write(
                        "apps/bae-android/app/src/main/java/fm/bae/app/Queue.kt",
                        'val label = R.string.ui_android_menu\n'
                        'val preview = "R.string.ui_shared"',
                    ),
                    write(
                        "apps/bae-android/app/src/main/java/fm/bae/app/PreviewData.kt",
                        'val label = "ui.shared"',
                    ),
                ],
            ]

            def run_checker(*args):
                with patch.object(sys, "argv", ["checker", f"--root={root}", *args]):
                    return checker["main"]()

            def orphans():
                refs = []
                for index, sources in enumerate(files):
                    path = root / f"refs-{index}.json"
                    self.assertEqual(run_checker(f"--write-shared-refs={path}", *sources), 0)
                    refs.append(f"--shared-refs={path}")
                with contextlib.redirect_stdout(io.StringIO()) as output, contextlib.redirect_stderr(io.StringIO()):
                    self.assertEqual(run_checker("--platform=shared", *refs), 1)
                return {line.strip() for line in output.getvalue().splitlines() if line.startswith("  ")}

            self.assertEqual(orphans(), {"'ui.orphan'"})
            write(mac, swift)
            self.assertEqual(orphans(), {"'ui.orphan'", "'ui.shared'"})


if __name__ == "__main__":
    unittest.main()
