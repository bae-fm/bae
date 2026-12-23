import base64
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest


class BundleTest(unittest.TestCase):
    def test_fonts_are_embedded(self):
        design = Path(__file__).parent
        with tempfile.TemporaryDirectory(dir=os.environ.get("TEST_TMPDIR")) as directory:
            bundle = Path(directory)
            components = bundle / "components"
            shutil.copytree(design / "components", components)
            shutil.copytree(design / "assets", bundle / "assets")
            shutil.copyfile(design / "groups.json", bundle / "groups.json")
            subprocess.run(
                [sys.executable, design / "build-bundle.py", components],
                check=True,
            )
            css = (components / "bundle.css").read_text(encoding="utf-8")

        # Android's monospaced face, and the faces the Windows and Linux app draws its text in.
        for family, italic, file in [
            ("Droid Sans Mono", False, "DroidSansMono.ttf"),
            ("Inter Variable", False, "InterVariable.ttf"),
            ("Inter Variable", True, "InterVariable-Italic.ttf"),
        ]:
            with self.subTest(family=family, italic=italic):
                faces = [
                    face
                    for face in re.findall(r"@font-face\s*\{([^}]+)\}", css)
                    if re.search(r"""font-family:\s*['"]""" + family + r"""['"]\s*;""", face)
                    and ("font-style: italic;" in face) == italic
                ]
                self.assertEqual(len(faces), 1, f"Expected one {family} font face")
                sources = re.findall(
                    r"""\bsrc:\s*url\((['"]?)data:font/ttf;base64,([A-Za-z0-9+/=]+)\1\)"""
                    r"""\s+format\(['"]truetype['"]\)\s*;""",
                    faces[0],
                )
                self.assertEqual(len(sources), 1, f"Expected one embedded {family} TrueType source")
                _, encoded_font = sources[0]
                font = (design / "assets/Fonts" / file).read_bytes()
                self.assertEqual(base64.b64decode(encoded_font, validate=True), font)

if __name__ == "__main__":
    unittest.main()
