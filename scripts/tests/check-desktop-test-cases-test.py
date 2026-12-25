#!/usr/bin/env python3
"""Check the comparison of the desktop apps' test names."""

import runpy
import unittest
from pathlib import Path

checker = runpy.run_path(str(Path(__file__).absolute().parents[1] / "check-desktop-test-cases.py"))
file_names = checker["file_names"]
compare = checker["compare"]
gained = checker["gained"]

MAC = "apps/bae-macos/bae/TestModules/"
GPUI = "apps/bae-gpui/"
MAC_FILE = MAC + "baeTests/MarkTests.swift"
GPUI_FILE = GPUI + "app-host/tests/mark.rs"


def mac(*names):
    return "".join(f'@Test("words") func {name}() {{}}\n' for name in names)


def gpui(*names):
    return "".join(f"#[gpui::test]\nasync fn {name}(cx: &mut TestAppContext) {{}}\n" for name in names)


def row(table, **keys):
    lines = [f"[[{table}]]"]
    for key, value in keys.items():
        lines.append(f"{key} = {value!r}" if isinstance(value, list) else f'{key} = "{value}"')
    return "\n".join(lines) + "\n"


def run(files, lists=""):
    names = [{path: file_names(path, source) for path, source in files.items()}]
    return compare(names, lists)


def failures(mac_source, gpui_source, lists="", **files):
    return run({MAC_FILE: mac_source, GPUI_FILE: gpui_source, **files}, lists)[0]


class Namesakes(unittest.TestCase):
    def assert_fails(self, found, *parts):
        self.assertTrue(
            any(all(part in failure for part in parts) for failure in found),
            f"no failure has {parts}: {found}",
        )

    def test_one_name_in_each_app_passes(self):
        found, passed = run({MAC_FILE: mac("theMarkShows"), GPUI_FILE: gpui("the_mark_shows")})
        self.assertEqual(found, [])
        self.assertEqual(passed, "desktop test cases: 0 owed and 0 uncompared tests.")

    def test_a_mac_test_without_a_namesake(self):
        found = failures(mac("theMarkShows"), "")
        self.assert_fails(found, "::theMarkShows", "`the_mark_shows`", "[[owed]]", "[[one_app]]")

    def test_a_gpui_test_without_a_namesake(self):
        found = failures("", gpui("the_mark_shows"))
        self.assert_fails(found, "::the_mark_shows", "`theMarkShows`", "[[owed]]", "[[one_app]]")

    def test_a_rename_in_one_app_fails_both_and_says_to_rename_the_other(self):
        found = failures(mac("theMarkShows"), gpui("the_mark_appears"))
        self.assert_fails(found, "::theMarkShows")
        self.assert_fails(found, "::the_mark_appears")
        self.assert_fails(found, "renamed", "same commit")

    def test_a_row_of_a_test_that_does_not_exist(self):
        lists = row("owed", tests=[f"{MAC_FILE}::theMarkShows"])
        self.assert_fails(failures("", "", lists), "there is no such test")

    def test_a_row_of_a_folder_that_does_not_exist(self):
        lists = row("one_app_folder", path=GPUI + "fake", reason="Machinery.")
        self.assert_fails(failures("", "", lists), "there is no test under it")

    def test_a_row_of_a_file_that_does_not_exist(self):
        lists = row("uncompared", file=GPUI + "gone.rs", tests=["a_test"])
        self.assert_fails(failures("", "", lists), "there is no such GPUI test")

    def test_a_folder_of_machinery_needs_no_namesakes(self):
        machinery = {GPUI + "fake/src/a.rs": gpui("the_fake_counts")}
        lists = row("one_app_folder", path=GPUI + "fake", reason="Machinery.")
        self.assertEqual(failures("", "", lists, **machinery), [])

    def test_an_owed_test_that_has_a_namesake_now(self):
        lists = row("owed", tests=[f"{MAC_FILE}::theMarkShows"])
        found = failures(mac("theMarkShows"), gpui("the_mark_shows"), lists)
        self.assertEqual(len(found), 1, found)
        self.assert_fails(found, "has a namesake in the GPUI app now")

    def test_an_uncompared_test_that_has_a_namesake_now(self):
        lists = row("uncompared", file=GPUI_FILE, tests=["the_mark_shows"])
        found = failures(mac("theMarkShows"), gpui("the_mark_shows"), lists)
        self.assert_fails(found, "has a namesake in the Mac app now")

    def test_a_pair_whose_names_are_the_same(self):
        lists = row(
            "pair",
            mac=[f"{MAC_FILE}::theMarkShows"],
            gpui=[f"{GPUI_FILE}::the_mark_shows"],
            reason="Two names.",
        )
        found = failures(mac("theMarkShows"), gpui("the_mark_shows"), lists)
        self.assert_fails(found, "is not needed", "the same names")

    def test_a_pair_of_two_names_passes(self):
        lists = row(
            "pair",
            mac=[f"{MAC_FILE}::theMarkShows"],
            gpui=[f"{GPUI_FILE}::the_mark_appears"],
            reason="Two names.",
        )
        self.assertEqual(failures(mac("theMarkShows"), gpui("the_mark_appears"), lists), [])

    def test_a_test_that_two_rows_name(self):
        test = f"{MAC_FILE}::theMarkShows"
        lists = row("one_app", tests=[test], reason="A fact.") + row("owed", tests=[test])
        self.assert_fails(failures(mac("theMarkShows"), "", lists), "two rows name")

    def test_a_name_in_more_files_of_one_app(self):
        other = {MAC + "baeTests/OtherTests.swift": mac("theMarkShows")}
        found = failures(mac("theMarkShows"), gpui("the_mark_shows"), "", **other)
        self.assert_fails(found, "2 Mac files and 1 GPUI files")

    def test_a_row_takes_a_test_out_of_the_count_of_files(self):
        path = MAC + "baeTests/OtherTests.swift"
        lists = row("one_app", tests=[f"{path}::theMarkShows"], reason="A fact.")
        other = {path: mac("theMarkShows")}
        self.assertEqual(failures(mac("theMarkShows"), gpui("the_mark_shows"), lists, **other), [])

    def test_rows_out_of_order(self):
        lists = row("owed", tests=[f"{MAC_FILE}::b"]) + row("owed", tests=[f"{MAC_FILE}::a"])
        found = failures(mac("a", "b"), "", lists)
        self.assert_fails(found, "`[[owed]]` is out of order", "::a")

    def test_a_rows_tests_out_of_order(self):
        lists = row("owed", tests=[f"{MAC_FILE}::b", f"{MAC_FILE}::a"])
        found = failures(mac("a", "b"), "", lists)
        self.assert_fails(found, "`[[owed]]` is out of order", "::a")

    def test_a_row_without_its_reason(self):
        lists = row("one_app", tests=[f"{MAC_FILE}::a"])
        self.assert_fails(failures(mac("a"), "", lists), "`[[one_app]]` row has reason, tests")


class Names(unittest.TestCase):
    def test_a_module_of_two_languages_is_one_mac_tests_case(self):
        source = "mod the_mark_is_at_the_right {\n" + gpui("in_hebrew", "in_arabic") + "}\n"
        self.assertEqual(failures(mac("theMarkIsAtTheRight"), source), [])

    def test_an_xctest_method_is_named_without_its_test(self):
        source = """
        final class MarkTests: XCTestCase {
            func testTheMarkShows() throws {}
            private func testHelper() {}
            func testMark(_ kind: Int) {}
        }
        private func testBridgeConfig() {}
        """
        self.assertEqual(failures(source, gpui("the_mark_shows")), [])

    def test_an_argument_and_a_comment_name_no_test(self):
        source = '// @Test func a() {}\n@Test(arguments: [1]) @MainActor\nfunc theMarkShows(n: Int) {}\n'
        self.assertEqual(failures(source, gpui("the_mark_shows")), [])

    def test_a_helper_is_no_counterpart(self):
        found = failures(mac("theMarkShows"), "fn the_mark_shows() {}\n")
        self.assertEqual(len(found), 1, found)


class Macros(unittest.TestCase):
    def names(self, source, *expected, **files):
        """Checks that the tests of `source` are those of `expected`."""
        swift = mac(*expected)
        self.assertEqual(failures(swift, source, **files), [])

    def test_entries_of_a_name_and_expressions(self):
        self.names(
            """
            macro_rules! cases {
                ($($test:ident: $locale:literal, $count:literal => $expected:literal),+ $(,)?) => {
                    $(#[test] fn $test() { check($locale, $count, $expected); })+
                };
            }
            cases! { one: "a", 1 => "b", two: "c", 2 => "d", }
            """,
            "one",
            "two",
        )

    def test_a_module_named_by_the_call_after_a_word(self):
        self.names(
            """
            macro_rules! at_widths {
                (async $check:ident: $($case:ident => $width:expr),+ $(,)?) => {
                    mod $check { use super::*; $(#[gpui::test] async fn $case() {})+ }
                };
                ($check:ident: $($case:ident => $width:expr),+ $(,)?) => {
                    mod $check { $(#[test] fn $case() {})+ }
                };
            }
            at_widths!(async the_title_fills: at_700 => px(700.), at_800 => px(800.));
            at_widths!(the_row_fits: narrow => W::min(a, b) - px(1.),);
            """,
            "theTitleFills",
            "theRowFits",
        )

    def test_entries_ended_by_a_semicolon_in_two_modules(self):
        self.names(
            """
            macro_rules! in_both_windows {
                ($($case:ident: $run:ident($($argument:expr),*);)*) => {
                    mod wide { $(#[gpui::test] async fn $case() { $run(W $(, $argument)*) })* }
                    mod tall { $(#[gpui::test] async fn $case() { $run(T $(, $argument)*) })* }
                };
            }
            in_both_windows! { opening: opens(A, B); closing: closes(); }
            """,
            "opening",
            "closing",
        )

    def test_one_name_and_its_arguments(self):
        self.names(
            """
            macro_rules! config_test {
                ($name:ident, $input:expr, $($field:ident).+) => {
                    #[test] fn $name() { assert_eq!(config.$($field).+, $input); }
                };
            }
            macro_rules! sync_command {
                ($name:ident $(, $arg:expr)*) => { #[test] fn $name() {} }
            }
            config_test!(set_port, 4534, subsonic.port);
            sync_command!(retry_now);
            sync_command!(cancel, "release".into());
            """,
            "setPort",
            "retryNow",
            "cancel",
        )

    def test_names_alone(self):
        self.names(
            """
            macro_rules! cases {
                ($($locale:ident),+ $(,)?) => { $(#[test] fn $locale() {})+ };
            }
            cases!(en, fr);
            """,
            "en",
            "fr",
        )

    def test_words_between_the_parts_of_an_entry(self):
        self.names(
            """
            macro_rules! baselines {
                ($($test:ident: $role:ident at $baseline:literal,)*) => {$(
                    #[test] fn $test() {}
                )*};
            }
            baselines! { hero: HERO at 28.5, title: TITLE at 21.0, }
            """,
            "hero",
            "title",
        )

    def test_a_table_of_another_file_handed_to_a_macro_that_calls_a_third(self):
        exported = """
        macro_rules! shipped {
            ($each:ident) => { $crate::shipped! { @table $each, en: "en", fr: "fr" } };
            (@table $each:ident, $($test:ident: $locale:literal),+) => {
                $each! { $($test: $locale),+ }
                #[test] fn covers_locales() {}
            };
        }
        """
        self.names(
            """
            mod plurals {
                macro_rules! counts {
                    ($locale:literal, $($test:ident: $count:literal),+) => {
                        $(#[test] fn $test() {})+
                    };
                }
                macro_rules! locales {
                    ($($test:ident: $locale:literal),+) => {
                        $(mod $test {
                            #[test] fn forms() {}
                            counts!($locale, zero: 0, one: 1);
                        })+
                    };
                }
                shipped!(locales);
            }
            """,
            "forms",
            "zero",
            "one",
            "coversLocales",
            **{GPUI + "bae-kit/src/strings.rs": exported},
        )

    def test_two_macros_of_one_name_in_two_modules(self):
        self.names(
            """
            mod first {
                macro_rules! cases { ($($a:ident),+) => { $(#[test] fn $a() {})+ }; }
                cases!(one);
            }
            mod second {
                macro_rules! cases { ($($a:ident => $b:literal),+) => { $(#[test] fn $a() {})+ }; }
                cases!(two => 2);
            }
            """,
            "one",
            "two",
        )

    def test_a_macro_whose_matcher_it_cannot_read(self):
        source = """
        macro_rules! typed { ($name:ident: $kind:ty) => { #[test] fn $name() {} }; }
        typed!(a: u8);
        """
        found = failures("", source)
        self.assertTrue(any("`typed!`" in line and GPUI_FILE in line for line in found), found)

    def test_a_macro_of_another_crate_that_takes_tests(self):
        found = failures("", "proptest! { #[test] fn a(x in 0..3) {} }\n")
        self.assertTrue(any("`proptest!`" in line for line in found), found)


class Kept(unittest.TestCase):
    def lists(self, file, *tests):
        return row("uncompared", file=file, tests=list(tests))

    def test_a_name_that_uncompared_gains(self):
        before = self.lists("a.rs", "one")
        self.assertEqual(gained(before, self.lists("a.rs", "one", "two")), ["two"])
        self.assertEqual(gained(before, before + self.lists("b.rs", "one")), ["one"])

    def test_a_moved_file_and_a_shorter_table_gain_nothing(self):
        before = self.lists("a.rs", "one", "two")
        self.assertEqual(gained(before, self.lists("b.rs", "one", "two")), [])
        self.assertEqual(gained(before, self.lists("a.rs", "one")), [])

    def test_the_first_version_gains_nothing(self):
        self.assertEqual(gained(None, self.lists("a.rs", "one")), [])


if __name__ == "__main__":
    unittest.main()
