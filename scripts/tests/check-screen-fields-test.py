#!/usr/bin/env python3
"""Exercise the screen field check: its verdicts, its Swift reader over the
index store of a compiled source and over sources alone, its Rust reader over
sources, and its Kotlin reader over a class file."""

from __future__ import annotations

import contextlib
import importlib.util
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).absolute().parents[2]
MODULE_PATH = ROOT / "scripts" / "check-screen-fields.py"
sys.dont_write_bytecode = True
sys.path.insert(0, str(MODULE_PATH.parent))
SPEC = importlib.util.spec_from_file_location("check_screen_fields", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

import swift_index  # noqa: E402


def field(type_name: str, name: str, variant: str | None = None, position: int = 0) -> dict:
    return {
        "id": f"{type_name}::{variant}.{name}" if variant else f"{type_name}.{name}",
        "type": type_name,
        "variant": variant,
        "swift_variant": variant[0].lower() + variant[1:] if variant else None,
        "property": name,
        "position": position,
        "reads": ["RowSubscription"],
    }


def lists(unread=(), android=(), ios=(), gpui=()) -> dict[str, set[str]]:
    return {
        "unread": set(unread), "android": set(android), "ios": set(ios), "gpui": set(gpui)
    }


class VerdictTests(unittest.TestCase):
    FIELDS = [field("Row", "title"), field("Row", "count")]

    def found(self, app: str, read: set[str], listed: dict[str, set[str]]) -> list[str]:
        return CHECK.problems(app, self.FIELDS, read, listed)

    def test_the_mac_fails_a_field_it_does_not_read_and_names_its_screen_read(self) -> None:
        found = self.found("mac", {"Row.title"}, lists())
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].startswith("Row.count (answered by RowSubscription): "))

    def test_the_mac_passes_a_field_a_list_names(self) -> None:
        for name in ("unread", "android", "ios", "gpui"):
            self.assertEqual(
                self.found("mac", {"Row.title"}, lists(**{name: ["Row.count"]})), []
            )

    def test_the_mac_fails_a_listed_field_it_reads(self) -> None:
        found = self.found("mac", {"Row.title", "Row.count"}, lists(unread=["Row.count"]))
        self.assertIn("the Mac app reads it", found[0])

    def test_the_mac_fails_a_listed_field_no_screen_read_answers(self) -> None:
        found = self.found("mac", {"Row.title", "Row.count"}, lists(unread=["Row.gone"]))
        self.assertIn("no screen read answers it", found[0])

    def test_a_phone_fails_a_field_its_list_names_that_it_does_not_read(self) -> None:
        found = self.found("android", set(), lists(android=["Row.count"]))
        self.assertIn("does not read it", found[0])
        self.assertEqual(self.found("android", {"Row.count"}, lists(android=["Row.count"])), [])

    def test_a_phone_fails_an_unread_field_it_reads(self) -> None:
        found = self.found("android", {"Row.count"}, lists(unread=["Row.count"]))
        self.assertIn("the Android app reads it", found[0])

    def test_a_phone_judges_no_field_its_list_leaves_out(self) -> None:
        self.assertEqual(self.found("android", set(), lists(ios=["Row.count"])), [])

    def test_the_iphone_fails_a_field_its_list_names_that_it_does_not_read(self) -> None:
        found = self.found("ios", set(), lists(ios=["Row.count"]))
        self.assertIn("does not read it", found[0])
        self.assertEqual(self.found("ios", {"Row.count"}, lists(ios=["Row.count"])), [])

    def test_the_iphone_fails_an_unread_field_it_reads(self) -> None:
        found = self.found("ios", {"Row.count"}, lists(unread=["Row.count"]))
        self.assertIn("the iPhone app reads it", found[0])

    def test_the_iphone_judges_no_field_that_the_android_list_names(self) -> None:
        self.assertEqual(self.found("ios", set(), lists(android=["Row.count"])), [])

    def test_the_windows_and_linux_app_answers_for_its_own_list_alone(self) -> None:
        listed = lists(unread=["Row.title"], gpui=["Row.count"])
        found = self.found("gpui-sources", {"Row.title"}, listed)
        self.assertEqual(len(found), 1)
        self.assertIn("`gpui` in screen-fields.toml names it", found[0])
        self.assertEqual(self.found("gpui-sources", {"Row.title", "Row.count"}, listed), [])

    def test_the_source_check_fails_an_unread_field_and_an_unanswered_name_as_the_mac_does(
        self,
    ) -> None:
        listed = lists(unread=["Row.gone"])
        found = self.found("mac-sources", {"Row.title"}, listed)
        self.assertEqual(len(found), 2)
        self.assertEqual(found, self.found("mac", {"Row.title"}, listed))

    def test_the_source_check_passes_a_listed_field_that_a_source_names(self) -> None:
        self.assertEqual(
            self.found("mac-sources", {"Row.title", "Row.count"}, lists(unread=["Row.count"])),
            [],
        )


class KeptTests(unittest.TestCase):
    def written(self, *unread: str) -> str:
        return f"unread = {list(unread)}\nandroid = []\nios = []\ngpui = []\n"

    def test_the_unread_list_takes_no_new_name(self) -> None:
        self.assertEqual(
            CHECK.grown(self.written("Row.count"), self.written("Row.count", "Row.title")),
            ["Row.title"],
        )

    def test_the_unread_list_shrinks(self) -> None:
        self.assertEqual(CHECK.grown(self.written("Row.count"), self.written()), [])

    def test_the_first_version_of_the_lists_passes(self) -> None:
        self.assertEqual(CHECK.grown(None, self.written("Row.count")), [])

    def test_a_commit_that_adds_a_list_still_compares_the_unread_one(self) -> None:
        before = 'unread = ["Row.count"]\nandroid = []\nios = []\n'
        self.assertEqual(CHECK.grown(before, self.written("Row.count")), [])
        self.assertEqual(CHECK.grown(before, self.written("Row.title")), ["Row.title"])


BINDINGS = """
public struct Row: Equatable, Hashable {
    public var id: String
    public var title: String
    public var unread: Int
    public var keyPath: Int
    public var written: Int
    public init(id: String, title: String, unread: Int, keyPath: Int, written: Int) {
        self.id = id
        self.title = title
        self.unread = unread
        self.keyPath = keyPath
        self.written = written
    }
}
public enum Place: Equatable {
    case drive(driveId: String, folderId: String, label: String)
    case bucket(name: String)
    case share(host: String)
}
"""

APP = """
import Bindings
extension Row: @retroactive Identifiable {}
func use(_ rows: [Row], _ place: Place) -> String {
    var row = Row(id: "", title: "", unread: 1, keyPath: 1, written: 1)
    row.written = 2
    _ = rows.map(\\.keyPath)
    _ = row == rows[0]
    _ = Place.share(host: "built, not read")
    switch place {
    case .drive(_, let folder, _): return folder + row.title
    case .bucket: return ""
    case .share(_): return ""
    }
}
"""


class SwiftReadTests(unittest.TestCase):
    FIELDS = [
        field("Row", name) for name in ("id", "title", "unread", "keyPath", "written")
    ] + [
        field("Place", "driveId", "Drive", 0),
        field("Place", "folderId", "Drive", 1),
        field("Place", "label", "Drive", 2),
        field("Place", "name", "Bucket", 0),
        field("Place", "host", "Share", 0),
    ]
    READ = {"Row.id", "Row.title", "Row.keyPath", "Place::Drive.folderId"}

    def test_the_reads_an_index_store_records(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            bindings = root / "bindings" / "Bindings.swift"
            app = root / "app" / "App.swift"
            for path, text in ((bindings, BINDINGS), (app, APP)):
                path.parent.mkdir()
                path.write_text(text)
            sdk = subprocess.run(
                ["xcrun", "--show-sdk-path"], check=True, capture_output=True, text=True
            ).stdout.strip()
            subprocess.run(
                [
                    "xcrun", "swiftc", "-emit-module", "-module-name", "Bindings",
                    "-sdk", sdk, str(bindings),
                ],
                cwd=root,
                check=True,
            )
            # As Bazel compiles a module with `swift.index_while_building`,
            # which records each source by its path from the compile's folder.
            store = root / "App.indexstore"
            subprocess.run(
                [
                    "xcrun", "swiftc", "-c", "app/App.swift", "-index-store-path", str(store),
                    "-sdk", sdk, "-I", str(root), "-module-name", "App",
                    "-o", str(root / "App.o"),
                ],
                cwd=root,
                check=True,
            )
            with contextlib.chdir(root):
                uses = CHECK.index_uses([store], [Path("app")])
                read = CHECK.swift_reads(self.FIELDS, CHECK.module_members(uses, "Bindings"))
        self.assertEqual(read, self.READ)

    def source_reads(self, fields: list[dict], source: str) -> set[str]:
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "App.swift").write_text(source)
            return CHECK.swift_reads(fields, CHECK.source_members(fields, [Path(directory)]))

    def test_sources_may_read_each_field_that_the_index_records(self) -> None:
        self.assertLessEqual(self.READ, self.source_reads(self.FIELDS, APP))

    def test_a_field_that_sources_name_as_an_argument_label_alone_is_unread(self) -> None:
        source = """
        let detail = Detail(title: "", waitingFile: nil)
        """
        self.assertEqual(self.source_reads([field("Inspector", "waitingFile")], source), set())

    def test_a_case_matched_without_its_value_is_unread(self) -> None:
        source = """
        func use(_ fix: Fix) {
            switch fix {
            case .resetDevice: break
            }
        }
        """
        fields = [field("Fix", "cause", "ResetDevice")]
        self.assertEqual(self.source_reads(fields, source), set())

    def test_a_name_before_a_colon_that_is_no_label_may_be_read(self) -> None:
        source = """
        func use(_ row: inout Row, _ other: Row?, _ flag: Bool) {
            row.count = 1
            row.size = 1
            _ = max(flag ? row.count : 0, flag ? other?.size : 0)
            _ = [row.id: 1]
        }
        """
        fields = [field("Row", name) for name in ("count", "size", "id")]
        self.assertEqual(
            self.source_reads(fields, source), {"Row.count", "Row.size", "Row.id"}
        )


class RustReadTests(unittest.TestCase):
    def reads(self, fields: list[dict], source: str, **tests: str) -> set[str]:
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "app.rs").write_text(source)
            for name, text in tests.items():
                path = Path(directory, *name.split("__")).with_suffix(".rs")
                path.parent.mkdir(exist_ok=True)
                path.write_text(text)
            return CHECK.rust_reads(fields, [Path(directory)])

    def test_a_case_s_value_is_read_where_its_braces_name_it(self) -> None:
        source = """
        fn show(serving: &Serving) {
            match serving {
                Serving::Running { addresses, firewall: _ } => list(addresses),
                Serving::Stopped { reason: Reason::Failed { detail } } => say(detail),
                Serving::Waiting { .. } => {}
            }
        }
        """
        fields = [
            field("Serving", "addresses", "Running"),
            field("Serving", "firewall", "Running", 1),
            field("Serving", "reason", "Stopped"),
            field("Serving", "since", "Waiting"),
            field("Reason", "detail", "Failed"),
        ]
        self.assertEqual(
            self.reads(fields, source),
            {"Serving::Running.addresses", "Serving::Stopped.reason", "Reason::Failed.detail"},
        )

    def test_a_record_s_field_is_read_after_a_dot_or_in_its_braces(self) -> None:
        source = """
        fn show(row: &Row) {
            let Row { title, unread: _, .. } = row;
            draw(title, row.count);
            draw(rows.first()?.subtitle, pair.0.year);
            for disc in 0..row.discs {}
        }
        """
        read = ["title", "count", "subtitle", "year", "discs"]
        fields = [field("Row", name) for name in [*read, "unread"]]
        self.assertEqual(self.reads(fields, source), {f"Row.{name}" for name in read})

    def reads_of_test_file(self, name: str) -> set[str]:
        """What is read where the file `name` alone names `Row.count`."""
        reads = "fn a(row: Row) { draw(row.count); }"
        return self.reads([field("Row", "count")], "fn b() {}", **{name: reads})

    def test_a_field_that_a_tests_suffixed_file_alone_names_is_unread(self) -> None:
        self.assertEqual(self.reads_of_test_file("row_tests"), set())

    def test_a_field_that_tests_rs_alone_names_is_unread(self) -> None:
        self.assertEqual(self.reads_of_test_file("tests"), set())

    def test_a_field_that_a_file_of_a_tests_folder_alone_names_is_unread(self) -> None:
        self.assertEqual(self.reads_of_test_file("tests__row"), set())

    def test_a_value_of_a_case_that_a_dot_names_is_unread(self) -> None:
        fields = [field("Serving", "firewall", "Running")]
        self.assertEqual(self.reads(fields, "fn a(b: B) { b.firewall(); }"), set())


def class_file(members: list[tuple[str, str]]) -> bytes:
    """A class file's header and a constant pool that calls `members`."""
    pool: list[bytes] = []

    def add(entry: bytes) -> int:
        pool.append(entry)
        return len(pool)

    def text(value: str) -> int:
        return add(struct.pack(">BH", 1, len(value)) + value.encode())

    # A long takes two places, which the reader has to step over.
    add(struct.pack(">Bq", 5, 7))
    pool.append(b"")
    for owner, member in members:
        owner_class = add(struct.pack(">BH", 7, text(owner)))
        shape = add(struct.pack(">BHH", 12, text(member), text("()V")))
        add(struct.pack(">BHH", 10, owner_class, shape))
    return struct.pack(">IHHH", 0xCAFEBABE, 0, 61, len(pool) + 1) + b"".join(pool)


class KotlinReadTests(unittest.TestCase):
    def test_the_reads_a_compiled_class_makes(self) -> None:
        fields = [
            field("Row", "title", position=0),
            field("Row", "count", position=1),
            field("Row", "isCover", position=2),
            field("Row", "unread", position=3),
            field("Place", "label", "OneDrive", 0),
        ]
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "Screen.class").write_bytes(
                class_file(
                    [
                        ("uniffi/bae_bridge/Row", "getTitle"),
                        # Kotlin's name for the getter of an unsigned number.
                        ("uniffi/bae_bridge/Row", "component2-pVg5ArA"),
                        ("uniffi/bae_bridge/Row", "isCover"),
                        ("uniffi/bae_bridge/Place$OneDrive", "getLabel"),
                        ("fm/bae/app/Other", "getUnread"),
                    ]
                )
            )
            read = CHECK.kotlin_reads(fields, [Path(directory)])
        self.assertEqual(
            read, {"Row.title", "Row.count", "Row.isCover", "Place::OneDrive.label"}
        )

    def test_the_reads_of_a_type_of_the_shared_crate(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            Path(directory, "Screen.class").write_bytes(
                class_file([("uniffi/bae_bridge_shared/Row", "getTitle")])
            )
            read = CHECK.kotlin_reads(
                [field("Row", "title", position=0)], [Path(directory)]
            )
        self.assertEqual(read, {"Row.title"})


if __name__ == "__main__":
    unittest.main()
