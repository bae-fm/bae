#!/usr/bin/env python3
"""Tests for bazel/deps/write_third_party_notices.py and the rows of
bazel/deps/third_party_texts.bzl."""

from pathlib import Path
import re
import runpy
import sys
import tempfile
import tomllib
import unittest
import zipfile

ROOT = Path(__file__).absolute().parents[2]
sys.path.insert(0, str(ROOT / "bazel/deps"))

import write_third_party_notices as writer_module  # noqa: E402

TABLE = runpy.run_path(str(ROOT / "bazel/deps/third_party_texts.bzl"))

MIT = "Copyright (c) Sample Holder\n\nPermission is hereby granted.\n"


class Packages:
    """Packages made in a temporary folder, as the build's manifest names them."""

    def __init__(self, directory):
        self.directory = Path(directory)
        self.crates = {}
        self.downloads = {
            "apache-2.0.txt": self.file("downloads/apache-2.0.txt", "Apache License text\n"),
            "spdx-mit.txt": self.file(
                "downloads/spdx-mit.txt", "Copyright (c) <year> <copyright holders>\nMIT text\n"),
        }

    def file(self, path, text):
        file = self.directory / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)
        return file

    def crate(self, name, licence, files=None, version="1.0.0", repository=None):
        """A crate with `files`, each path to its text, and its row of the
        crate lock."""
        lock = {"license": licence, "repository": repository or {
            "Http": {"url": f"https://static.crates.io/crates/{name}/{version}/download"}}}
        self.crates[f"{name} {version}"] = lock
        entries = [
            [path, str(self.file(f"{name}-{version}/{path}", text))]
            for path, text in (files or {}).items()
        ]
        return {"kind": "crate", "hub": "crates", "name": name, "version": version,
                "files": entries, "comments": {}}

    def downloaded_crate(self, name, licence, files=None, version="1.0.0"):
        """A crate that the build downloads, as its own Cargo.toml names it,
        with `files`, each path to its text."""
        manifest = f'[package]\nname = "{name}"\nversion = "{version}"\nlicense = "{licence}"\n'
        entries = [
            [path, str(self.file(f"downloaded/{name}-{version}/{path}", text))]
            for path, text in ({"Cargo.toml": manifest} | (files or {})).items()
        ]
        return {"kind": "downloaded_crate", "files": entries, "comments": {}}

    def writer(self, table=TABLE):
        return writer_module.Writer(table, self.downloads, {"crates": {"crates": self.crates}})

    def notices(self, entries):
        writer = self.writer()
        return writer_module.notices(writer.packages(entries))


class WriterTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.packages = Packages(directory.name)

    def test_a_package_with_no_text_fails(self):
        entry = self.packages.crate("textless", "Zlib", version="2.1.0")
        with self.assertRaises(SystemExit) as failure:
            self.packages.notices([entry])
        self.assertIn("textless 2.1.0 has no licence text for Zlib", str(failure.exception))

    def test_a_downloaded_crate_names_its_licence_address_and_text(self):
        entry = self.packages.downloaded_crate("updated", "MIT", {"LICENSE": MIT})
        notices = self.packages.notices([entry])
        self.assertIn(
            "updated 1.0.0\nLicence: MIT\n"
            "Source: https://static.crates.io/crates/updated/1.0.0/download\n\n", notices)
        self.assertIn("Permission is hereby granted.", notices)

    def test_a_downloaded_crate_with_no_text_fails(self):
        entry = self.packages.downloaded_crate("textless", "Zlib", version="2.1.0")
        with self.assertRaises(SystemExit) as failure:
            self.packages.notices([entry])
        self.assertIn("textless 2.1.0 has no licence text for Zlib", str(failure.exception))

    def test_a_crate_that_two_programs_link_has_one_entry(self):
        linked = self.packages.crate("shared", "MIT", {"LICENSE": MIT})
        downloaded = self.packages.downloaded_crate("shared", "MIT", {"LICENSE": MIT})
        notices = self.packages.notices([linked, downloaded])
        self.assertEqual(notices.count("shared 1.0.0\nLicence:"), 1)
        self.assertEqual(notices.count("Permission is hereby granted."), 1)

    def test_one_entry_says_bae_changed_the_copy_of_one_program(self):
        patched = self.packages.crate(
            "shared", "MIT", {"LICENSE": MIT}, repository={"Http": {
                "url": "https://static.crates.io/crates/shared/1.0.0/download",
                "patches": ["@@//bazel/patches:shared.patch"],
            }})
        downloaded = self.packages.downloaded_crate("shared", "MIT", {"LICENSE": MIT})
        for entries in [[patched, downloaded], [downloaded, patched]]:
            notices = self.packages.notices(entries)
            self.assertEqual(notices.count("shared 1.0.0\nLicence:"), 1)
            self.assertIn("bae changed this package.", notices)

    def test_a_package_of_no_graph_names_the_copyright_its_text_lacks(self):
        text = str(self.packages.file("font/UFL.txt", "Font licence text\n"))
        notices = self.packages.notices([{
            "kind": "entry",
            "name": "font",
            "version": "0.83",
            "licence": "Ubuntu-font-1.0",
            "source": "https://example.invalid/font",
            "copyright": "Copyright 2011 Sample Holder",
            "changed": False,
            "files": [["UFL.txt", text]],
            "comments": {},
        }])
        self.assertIn(
            "font 0.83\nLicence: Ubuntu-font-1.0\nCopyright 2011 Sample Holder\n"
            "Source: https://example.invalid/font", notices)

    def test_packages_with_one_text_share_it(self):
        entries = [self.packages.crate(name, "MIT", {"LICENSE": MIT}) for name in ["one", "two"]]
        notices = self.packages.notices(entries)
        self.assertEqual(notices.count("Permission is hereby granted."), 1)
        self.assertIn("one 1.0.0, two 1.0.0\n", notices)

    def test_an_apache_package_without_a_text_gets_the_standard_one(self):
        entry = self.packages.crate("dual", "MIT OR Apache-2.0")
        notices = self.packages.notices([entry])
        self.assertIn("Apache License text", notices)

    def test_an_mit_package_without_a_text_fails(self):
        for licence in ["MIT", "ISC AND (Apache-2.0 OR ISC) AND MIT"]:
            with self.subTest(licence=licence):
                entry = self.packages.crate("copyrighted", licence)
                with self.assertRaises(SystemExit) as failure:
                    self.packages.notices([entry])
                self.assertIn("copyrighted 1.0.0", str(failure.exception))

    def test_a_text_inside_an_aar_is_read(self):
        aar = self.packages.directory / "library-1.2.0.aar"
        inner = self.packages.directory / "classes.jar"
        with zipfile.ZipFile(inner, "w") as jar:
            jar.writestr("META-INF/LICENSE.txt", "The text inside the jar\n")
        with zipfile.ZipFile(aar, "w") as archive:
            archive.write(inner, "classes.jar")
        notices = self.packages.notices([{
            "kind": "maven",
            "coordinates": "androidx.sample:library:1.2.0",
            "source": "https://example.invalid/library.aar",
            "files": [["library-1.2.0.aar", str(aar)]],
            "comments": {},
        }])
        self.assertIn("The text inside the jar", notices)
        # Its own text is enough, so the standard one is not added.
        self.assertNotIn("Apache License text", notices)

    def test_a_row_for_another_version_fails(self):
        entry = self.packages.crate("seahash", "MIT", version="9.0.0")
        with self.assertRaises(SystemExit) as failure:
            self.packages.notices([entry])
        self.assertIn("is for the versions 4.1.0, not 9.0.0", str(failure.exception))

    def test_a_row_of_authors_names_them_above_the_mit_text(self):
        entry = self.packages.crate(
            "seahash", "MIT", {"Cargo.toml": '[package]\nauthors = ["A <a@b.invalid>", "B"]\n'},
            version="4.1.0")
        notices = self.packages.notices([entry])
        self.assertIn("Copyright (c) A <a@b.invalid>, B\nMIT text", notices)

    def test_a_crate_names_its_source(self):
        download = self.packages.crate("downloaded", "MIT", {"LICENSE": MIT})
        git = self.packages.crate(
            "forked", "MIT", {"LICENSE": MIT}, repository={"Git": {
                "remote": "https://github.com/bae-fm/forked",
                "commitish": {"Rev": "abc123"},
            }})
        patched = self.packages.crate(
            "patched", "MIT", {"LICENSE": MIT}, repository={"Http": {
                "url": "https://static.crates.io/crates/patched/1.0.0/download",
                "patches": ["@@//bazel/patches:patched.patch"],
            }})
        coven = self.packages.crate(
            "coven", "Apache-2.0", repository={"Git": {
                "remote": "https://github.com/bae-fm/coven", "commitish": {"Rev": "def456"}}})
        notices = self.packages.notices([download, git, patched, coven])
        self.assertIn(
            "downloaded 1.0.0\nLicence: MIT\n"
            "Source: https://static.crates.io/crates/downloaded/1.0.0/download\n\n", notices)
        self.assertIn(
            "Source: https://github.com/bae-fm/forked at abc123\nbae changed this package.",
            notices)
        self.assertIn(
            "Source: https://static.crates.io/crates/patched/1.0.0/download\n"
            "bae changed this package.", notices)
        self.assertNotIn("coven", notices)

    def test_an_archive_from_a_fork_of_baes_says_bae_changed_it(self):
        aar = self.packages.directory / "rustls-platform-verifier-0.2.0.aar"
        with zipfile.ZipFile(aar, "w") as archive:
            archive.writestr("META-INF/LICENSE", MIT)
        notices = self.packages.notices([{
            "kind": "maven",
            "coordinates": "org.rustls:rustls-platform-verifier:0.2.0",
            "source": None,
            "files": [[aar.name, str(aar)]],
            "comments": {},
        }])
        self.assertIn(
            "Source: https://github.com/bae-fm/rustls-platform-verifier\n"
            "bae changed this package.", notices)

    def test_a_patched_package_of_no_graph_says_bae_changed_it(self):
        text = str(self.packages.file("reporter/LICENSE", MIT))
        notices = self.packages.notices([{
            "kind": "entry",
            "name": "reporter",
            "version": "1.0.0",
            "licence": "MIT",
            "source": "https://example.invalid/reporter",
            "changed": True,
            "files": [["LICENSE", text]],
            "comments": {},
        }])
        self.assertIn(
            "Source: https://example.invalid/reporter\nbae changed this package.", notices)


class TableTest(unittest.TestCase):
    def test_uniffis_row_names_the_pinned_revision(self):
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
        pinned = manifest["patch"]["crates-io"]["uniffi"]["rev"]
        self.assertEqual(TABLE["CRATE_ROWS"]["uniffi"]["revision"], pinned)

    def test_the_crash_reporters_notice_names_the_pinned_release(self):
        pinned = re.search(
            r"sentry-native/releases/download/([^/]+)/", (ROOT / "MODULE.bazel").read_text())
        notice = (ROOT / "apps/bae-gpui/release/BUILD.bazel").read_text()
        self.assertIn(f'version = "{pinned.group(1)}",', notice)


if __name__ == "__main__":
    unittest.main()
