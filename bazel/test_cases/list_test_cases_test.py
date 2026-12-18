"""Tests of list_test_cases.py."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import list_test_cases  # noqa: E402

SUITE = '''
import Testing

@Suite("Things that hold \\(braces) like } and {")
struct GridTests {
    // @Test func commented() {}
    @Test("A test", arguments: [1, 2])
    func opens(size: Int) async throws {
        func helper() {}
        let text = """
            @Test func inString() {}
            """
    }

    @Test @MainActor func scrolls(_ a: Int, by b: Int, inout c: Int) {}

    struct Inner {
        @Test func nested() {}
    }

    static func == (lhs: GridTests, rhs: GridTests) -> Bool { true }
}

extension GridTests {
    @Test func extended() {}
}

#if BAE_FEATURE
struct FeatureTests {
    @Test func featured() {}
}
#else
struct OtherTests {
    @Test func other() {}
}
#endif

@Test func free() {}
'''

XCTEST = '''
import XCTest

class BaseCase: XCTestCase {
    func testShared() {}
    func helper() {}
}

final class PageTests: BaseCase {
    func testOpens() async throws {}
    func testWith(value: Int) {}
    static func testStatic() {}
    class func testClass() {}
}

final class NotATest: NSObject {
    func testLooksLikeOne() {}
}
'''

KOTLIN = '''
package fm.example

import fm.example.base.RootBase
import org.junit.Test

@RunWith(Runner::class)
class PageTest : Openable, PageBase() {
    @Test
    fun opens() {
        val text = "@Test fun notOne() ${value { "}" }}"
    }

    @Test fun `reads a name`() {}

    @Config(sdk = [35])
    @Test
    fun configured() {}

    fun helper() {}
}

abstract class PageBase : RootBase(1) {
    @Test
    fun inherited() {}
}

class FromRoot : fm.example.base.RootBase(2)
'''

KOTLIN_BASE = '''
package fm.example.base

abstract class RootBase(val size: Int) {
    @Test
    fun fromRoot() {}
}
'''


def run(manifest):
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        for name, text in manifest.pop("sources").items():
            (folder / name).write_text(text)
        manifest = json.loads(json.dumps(manifest).replace("FOLDER", str(folder)))
        path = folder / "manifest.json"
        path.write_text(json.dumps(manifest))
        status = list_test_cases.main(["list_test_cases.py", str(path)])
        if status:
            return None
        return {
            Path(output).name: (folder / Path(output).name).read_text().splitlines()
            for output in manifest["targets"]
        }


def swift(lists, defines=(), sources=None):
    return run(
        {
            "language": "swift",
            "platform": "macOS",
            "defines": list(defines),
            "modules": {"Grid": ["FOLDER/Suite.swift"], "Page": ["FOLDER/Page.swift"]},
            "context": [],
            "sources": sources or {"Suite.swift": SUITE, "Page.swift": XCTEST},
            "targets": {
                f"FOLDER/{name}.test_cases": {
                    "only": [s for s in selection if not s.startswith("-")],
                    "skip": [s[1:] for s in selection if s.startswith("-")],
                }
                for name, selection in lists.items()
            },
        }
    )


class SwiftTests(unittest.TestCase):
    def test_names_each_case_as_xcode_does(self):
        self.assertEqual(
            swift({"all": []})["all.test_cases"],
            [
                "BaseCase/testShared()",
                "GridTests/Inner/nested()",
                "GridTests/extended()",
                "GridTests/opens(size:)",
                "GridTests/scrolls(_:by:c:)",
                "OtherTests/other()",
                "PageTests/testOpens()",
                "PageTests/testShared()",
                "free()",
            ],
        )

    def test_reads_the_branch_its_conditions_take(self):
        cases = swift({"all": ["FeatureTests", "OtherTests"]}, defines=["BAE_FEATURE"])["all.test_cases"]
        self.assertEqual(cases, ["FeatureTests/featured()"])

    def test_takes_and_leaves_out_types_by_module(self):
        # A list that takes no case fails the action.
        self.assertIsNone(swift({"none": ["Grid.PageTests"]}))
        lists = swift({"only": ["Page.PageTests"], "rest": ["-GridTests", "-PageTests", "-BaseCase"]})
        self.assertEqual(lists["only.test_cases"], ["PageTests/testOpens()", "PageTests/testShared()"])
        self.assertEqual(lists["rest.test_cases"], ["OtherTests/other()", "free()"])

    def test_fails_on_a_source_it_cannot_follow(self):
        self.assertIsNone(swift({"all": []}, sources={"Suite.swift": "#if canImport(Foo)\n#endif\n", "Page.swift": ""}))
        self.assertIsNone(swift({"all": []}, sources={"Suite.swift": 'let a = "open\n', "Page.swift": ""}))


def kotlin(lists, base=KOTLIN_BASE):
    return run(
        {
            "language": "kotlin",
            "files": ["FOLDER/PageTest.kt", "FOLDER/RootBase.kt"],
            "sources": {"PageTest.kt": KOTLIN, "RootBase.kt": base},
            "targets": {f"FOLDER/{name}.test_cases": classes for name, classes in lists.items()},
        }
    )


class KotlinTests(unittest.TestCase):
    def test_names_each_case_as_junit_does(self):
        lists = kotlin({"PageTest": ["fm.example.PageTest"], "FromRoot": ["fm.example.FromRoot"]})
        self.assertEqual(
            lists["PageTest.test_cases"],
            [
                "fm.example.PageTest.configured",
                "fm.example.PageTest.fromRoot",
                "fm.example.PageTest.inherited",
                "fm.example.PageTest.opens",
                "fm.example.PageTest.reads a name",
            ],
        )
        self.assertEqual(lists["FromRoot.test_cases"], ["fm.example.FromRoot.fromRoot"])

    def test_fails_on_a_superclass_no_file_declares(self):
        self.assertIsNone(kotlin({"PageTest": ["fm.example.PageTest"]}, base="package fm.example.other\n"))


if __name__ == "__main__":
    unittest.main()
