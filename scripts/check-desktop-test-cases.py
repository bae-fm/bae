#!/usr/bin/env python3
"""Checks that a desktop test case has one name in the Mac app and in the GPUI
app, and that desktop-test-cases.toml names each test that one of them lacks.

A check's step for each package reads the names that its files declare:

    check-desktop-test-cases.py --root=. --write-names=<json> <file>...

the check compares the names of every package with the file:

    check-desktop-test-cases.py --root=. --names=<json>...

and the commit hook runs

    check-desktop-test-cases.py kept

A Mac test's name is its function's: one with Swift Testing's `@Test`, or a
`test…` method of an `XCTestCase` class without its `test`. A GPUI test's
names are its function's, one with a test attribute, and those of the inline
modules around it: the outermost module with a Mac test's name is the test's
case. Two names are the same when they are equal without underscores and case.

The check reads the tests that a `macro_rules!` macro makes by expanding the
macro's calls with its own definition, and fails on a macro that makes tests
and that it cannot expand.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict
from pathlib import Path

sys.dont_write_bytecode = True

from source_tokens import CLOSING, OPENING, tokenize  # noqa: E402

REPO = Path(__file__).absolute().parent.parent
LISTS = "desktop-test-cases.toml"
FOLDERS = {"mac": "apps/bae-macos/bae/TestModules/", "gpui": "apps/bae-gpui/"}
APPS = {"mac": "Mac", "gpui": "GPUI"}
OTHER = {"mac": "gpui", "gpui": "mac"}
# Each table of desktop-test-cases.toml with the keys of its rows.
TABLES = {
    "one_app": {"tests", "reason"},
    "one_app_folder": {"path", "reason"},
    "pair": {"mac", "gpui", "reason"},
    "owed": {"tests"},
    "uncompared": {"file", "tests"},
}


def key(name: str) -> str:
    return name.replace("_", "").lower()


# Tokens as trees: a leaf is [kind, text], and a bracketed group is
# [opening bracket, [trees]].


def trees(source: str, language: str) -> list:
    stack: list[list] = [[]]
    opened: list[str] = []
    for token in tokenize(source, language):
        if token.kind == "punct" and token.text in OPENING:
            group = [token.text, []]
            stack[-1].append(group)
            stack.append(group[1])
            opened.append(token.text)
        elif token.kind == "punct" and token.text in CLOSING:
            if not opened or OPENING[opened.pop()] != token.text:
                raise ValueError(f"unbalanced {token.text!r} at line {token.line}")
            stack.pop()
        else:
            stack[-1].append([token.kind, token.text])
    if opened:
        raise ValueError(f"unclosed {opened[-1]!r}")
    return stack[0]


def is_group(node: list, opening: str | None = None) -> bool:
    return isinstance(node[1], list) and (opening is None or node[0] == opening)


def leaf(nodes: list, index: int, kind: str, text: str | None = None) -> bool:
    if not 0 <= index < len(nodes):
        return False
    node = nodes[index]
    return node[0] == kind and (text is None or node[1] == text)


# Swift


def swift_names(nodes: list, found: dict) -> None:
    """Adds to `found` the names of `nodes`' `@Test` functions, the classes
    with what each inherits, and the `test…` methods of each type."""
    for index, node in enumerate(nodes):
        if is_group(node):
            swift_names(node[1], found)
        elif leaf(nodes, index, "punct", "@") and leaf(nodes, index + 1, "id", "Test"):
            after = index + 2
            while after < len(nodes) and not is_group(nodes[after], "{"):
                if leaf(nodes, after, "id", "func"):
                    found["tests"].append(nodes[after + 1][1])
                    break
                after += 1
        elif node[0] == "id" and node[1] in ("class", "extension"):
            if not leaf(nodes, index + 1, "id") or nodes[index + 1][1] in ("func", "var"):
                continue
            name = nodes[index + 1][1]
            after = index + 2
            inherited = []
            while after < len(nodes) and not is_group(nodes[after], "{"):
                if nodes[after][0] == "id":
                    inherited.append(nodes[after][1])
                after += 1
            if after == len(nodes):
                continue
            if node[1] == "class":
                found["classes"].append([name, inherited])
            found["methods"].extend([name, method] for method in xctest_methods(nodes[after][1]))


def xctest_methods(body: list) -> list[str]:
    """The names of the methods of a type's `body` that XCTest would run in a
    test case: instance methods `test…` with no parameter."""
    methods = []
    for index in range(len(body)):
        if not (leaf(body, index, "id", "func") and leaf(body, index + 1, "id")):
            continue
        name = body[index + 1][1]
        hidden = index > 0 and body[index - 1][1] in ("private", "fileprivate", "static", "class")
        if name.startswith("test") and not hidden and body[index + 2] == ["(", []]:
            methods.append(name)
    return methods


# Rust


def is_test_attribute(attribute: list) -> bool:
    """Whether the attribute's path ends in `test`: `#[test]`, `#[gpui::test]`."""
    name = None
    for index in range(0, len(attribute), 2):
        if not leaf(attribute, index, "id"):
            break
        name = attribute[index][1]
        if not leaf(attribute, index + 1, "punct", "::"):
            break
    return name == "test"


def rust_items(nodes: list, modules: list[str], found: dict) -> None:
    """Adds to `found` the test functions, `macro_rules!` definitions and macro
    calls that are items of `nodes` or of its inline modules."""
    test = False
    index = 0
    while index < len(nodes):
        node = nodes[index]
        if node == ["punct", "#"]:
            attribute = index + 2 if leaf(nodes, index + 1, "punct", "!") else index + 1
            if attribute < len(nodes) and is_group(nodes[attribute], "["):
                test = test or is_test_attribute(nodes[attribute][1])
                index = attribute + 1
                continue
        if node == ["id", "mod"] and index + 2 < len(nodes) and is_group(nodes[index + 2], "{"):
            rust_items(nodes[index + 2][1], modules + [nodes[index + 1][1]], found)
            test = False
            index += 3
            continue
        if node == ["id", "macro_rules"] and leaf(nodes, index + 1, "punct", "!"):
            found["macros"].append([modules, nodes[index + 2][1], nodes[index + 3][1]])
            test = False
            index += 4
            continue
        if (
            node == ["punct", "!"]
            and leaf(nodes, index - 1, "id")
            and index + 1 < len(nodes)
            and is_group(nodes[index + 1])
        ):
            found["calls"].append([modules, nodes[index - 1][1], nodes[index + 1][1]])
            test = False
            index += 2
            continue
        if node == ["id", "fn"] and leaf(nodes, index + 1, "id"):
            if test:
                found["tests"].append([modules, nodes[index + 1][1]])
            test = False
            while index < len(nodes) - 1 and not (
                is_group(nodes[index], "{") or nodes[index] == ["punct", ";"]
            ):
                index += 1
            index += 1
            continue
        if is_group(node, "{") or node == ["punct", ";"]:
            test = False
        index += 1


def file_names(path: str, source: str) -> dict:
    """What the file at `path` declares, as `compare` reads it."""
    if path.endswith(".swift"):
        found = {"tests": [], "classes": [], "methods": []}
        swift_names(trees(source, "swift"), found)
    else:
        found = {"tests": [], "macros": [], "calls": []}
        rust_items(trees(source, "rust"), [], found)
    return found


# Macros


class Unreadable(Exception):
    pass


def pattern(nodes: list) -> list:
    """A matcher's or transcriber's trees, with `$name:fragment`, `$name` and
    `$(…)` repetitions as nodes of their own."""
    parsed = []
    index = 0
    while index < len(nodes):
        node = nodes[index]
        if node == ["punct", "$"] and leaf(nodes, index + 1, "id"):
            if leaf(nodes, index + 2, "punct", ":") and leaf(nodes, index + 3, "id"):
                parsed.append(("bind", nodes[index + 1][1], nodes[index + 3][1]))
                index += 4
            else:
                parsed.append(("var", nodes[index + 1][1]))
                index += 2
        elif node == ["punct", "$"] and index + 2 < len(nodes) and is_group(nodes[index + 1], "("):
            body = pattern(nodes[index + 1][1])
            separator = None
            after = index + 2
            if nodes[after][1] not in ("*", "+", "?"):
                separator = nodes[after]
                after += 1
            parsed.append(("repeat", body, separator, nodes[after][1]))
            index = after + 1
        elif is_group(node):
            parsed.append(("group", node[0], pattern(node[1])))
            index += 1
        else:
            parsed.append(("leaf", node))
            index += 1
    return parsed


def variables(nodes: list, form: str) -> set[str]:
    """The names of the `form` nodes (`bind` or `var`) in `nodes`."""
    found = set()
    for node in nodes:
        if node[0] == form:
            found.add(node[1])
        elif node[0] in ("repeat", "group"):
            found |= variables(node[1] if node[0] == "repeat" else node[2], form)
    return found


def match(nodes: list, input: list, at: int, bound: dict) -> int | None:
    """Matches the matcher `nodes` against `input` from `at`, adding what each
    name takes to `bound`, and returns where the match ends, or None."""
    for node in nodes:
        if node[0] == "repeat":
            _, body, separator, operator = node
            matches = []
            while True:
                start = at
                if separator is not None and matches:
                    if at >= len(input) or input[at] != separator:
                        break
                    start += 1
                took: dict = {}
                end = match(body, input, start, took)
                if end is None or end == start:
                    break
                matches.append(took)
                at = end
                if operator == "?":
                    break
            if operator == "+" and not matches:
                return None
            for name in variables(body, "bind"):
                bound[name] = ("each", [took[name] for took in matches])
            continue
        if at >= len(input):
            return None
        here = input[at]
        if node[0] == "leaf":
            if here != node[1]:
                return None
            at += 1
        elif node[0] == "group":
            if not is_group(here, node[1]) or match(node[2], here[1], 0, bound) != len(here[1]):
                return None
            at += 1
        elif node[0] == "bind":
            _, name, fragment = node
            end = at + 1
            if fragment == "expr":
                # Only `,`, `;` and `=>` may follow an expression in a matcher.
                while end < len(input) and input[end] not in (
                    ["punct", ","],
                    ["punct", ";"],
                    ["punct", "=>"],
                ):
                    end += 1
            elif fragment == "ident":
                if here[0] != "id":
                    return None
            elif fragment == "literal":
                if here[0] not in ("str", "num"):
                    return None
            elif fragment != "tt":
                raise Unreadable(f"a `${name}:{fragment}` in its matcher")
            bound[name] = ("trees", input[at:end])
            at = end
        else:
            raise Unreadable("a `$name` with no fragment in its matcher")
    return at


def transcribe(nodes: list, bound: dict) -> list:
    made: list = []
    for node in nodes:
        if node[0] == "leaf":
            made.append(node[1])
        elif node[0] == "group":
            made.append([node[1], transcribe(node[2], bound)])
        elif node[0] == "var":
            if node[1] in bound and bound[node[1]][0] == "trees":
                made.extend(bound[node[1]][1])
            elif node[1] == "crate":
                made.append(["id", "crate"])
            else:
                raise Unreadable(f"`${node[1]}` outside its repetition")
        elif node[0] == "repeat":
            _, body, separator, _ = node
            repeated = [
                name for name in variables(body, "var") if bound.get(name, ("",))[0] == "each"
            ]
            counts = {len(bound[name][1]) for name in repeated}
            if len(counts) != 1:
                raise Unreadable("a repetition whose length no one name gives")
            for turn in range(counts.pop()):
                if turn and separator is not None:
                    made.append(separator)
                made.extend(
                    transcribe(body, bound | {name: bound[name][1][turn] for name in repeated})
                )
        else:
            raise Unreadable("a `$name:fragment` in what it writes")
    return made


def has_test_attribute(nodes: list) -> bool:
    return any(
        is_group(node)
        and (
            (node[0] == "[" and leaf(nodes, index - 1, "punct", "#") and is_test_attribute(node[1]))
            or has_test_attribute(node[1])
        )
        for index, node in enumerate(nodes)
    )


def called_names(nodes: list) -> set[str]:
    """The names of the macros that `nodes` calls, `$` for a call of a macro
    that a `$name` gives."""
    called = set()
    for index, node in enumerate(nodes):
        if is_group(node):
            called |= called_names(node[1])
        elif node == ["punct", "!"] and leaf(nodes, index - 1, "id"):
            if index + 1 < len(nodes) and is_group(nodes[index + 1]):
                given = leaf(nodes, index - 2, "punct", "$")
                called.add("$" if given else nodes[index - 1][1])
    return called


def gpui_tests(files: dict[str, dict]) -> tuple[list[tuple[str, list[str], str]], list[str]]:
    """Each test of the GPUI files (its file, modules and function), the ones
    that macros make included, and the failures of the macros that make tests
    and can't be read."""
    definitions: dict[str, list] = defaultdict(list)
    for path, found in files.items():
        for modules, name, body in found["macros"]:
            definitions[name].append((path, modules, body))
    # The names of the macros that make tests, themselves or through a macro
    # they call.
    making: set[str] = set()
    while True:
        more = {
            name
            for name, defined in definitions.items()
            if name not in making
            and any(
                has_test_attribute(body) or called_names(body) & (making | {"$"})
                for _, _, body in defined
            )
        }
        if not more:
            break
        making |= more

    tests = []
    failures = []

    def definition(path: str, modules: list[str], name: str) -> list:
        """The body of the macro `name` that a call in `modules` of `path`
        runs: the file's innermost, else the only one of the GPUI app."""
        local = [
            (len(inside), body)
            for file, inside, body in definitions[name]
            if file == path and modules[: len(inside)] == inside
        ]
        if local:
            return max(local, key=lambda found: found[0])[1]
        if len(definitions[name]) != 1:
            raise Unreadable(f"{len(definitions[name])} macros of that name")
        return definitions[name][0][2]

    def expand(path: str, modules: list[str], name: str, arguments: list, depth: int) -> None:
        if name not in making:
            if has_test_attribute(arguments):
                raise Unreadable("no `macro_rules!` definition of it in the GPUI app")
            return
        if depth > 16:
            raise Unreadable("calls of macros more than 16 deep")
        body = definition(path, modules, name)
        # Rules are `matcher => transcriber`, with `;` between them.
        for start in range(0, len(body), 4):
            bound: dict = {}
            if match(pattern(body[start][1]), arguments, 0, bound) == len(arguments):
                made = {"tests": [], "macros": [], "calls": []}
                rust_items(transcribe(pattern(body[start + 2][1]), bound), modules, made)
                tests.extend((path, inside, function) for inside, function in made["tests"])
                for inside, called, passed in made["calls"]:
                    expand(path, inside, called, passed, depth + 1)
                return
        raise Unreadable("a call that none of its rules match")

    for path, found in sorted(files.items()):
        tests.extend((path, modules, function) for modules, function in found["tests"])
        for modules, name, arguments in found["calls"]:
            try:
                expand(path, modules, name, arguments, 0)
            except Unreadable as why:
                failures.append(
                    f"{path}: `{name}!` makes tests that this check can't read: {why}. "
                    "Write the tests in a form it reads, or teach "
                    "scripts/check-desktop-test-cases.py the form."
                )
    return tests, failures


def mac_tests(files: dict[str, dict]) -> set[tuple[str, str]]:
    """Each Mac test (its file and name)."""
    cases = {"XCTestCase"}
    while True:
        more = {
            name
            for found in files.values()
            for name, inherited in found["classes"]
            if name not in cases and cases & set(inherited)
        }
        if not more:
            break
        cases |= more
    cases.remove("XCTestCase")
    tests = {(path, name) for path, found in files.items() for name in found["tests"]}
    tests |= {
        (path, method.removeprefix("test"))
        for path, found in files.items()
        for kind, method in found["methods"]
        if kind in cases
    }
    return tests


# The lists


def read_lists(text: str) -> tuple[dict[str, list[dict]], list[str]]:
    """The tables of desktop-test-cases.toml, and the failures of its rows'
    shapes."""
    written = tomllib.loads(text)
    failures = [f"{LISTS}: there is no table `{name}`." for name in sorted(set(written) - set(TABLES))]
    tables = {}
    for table, keys in TABLES.items():
        tables[table] = []
        for row in written.get(table, []):
            empty = [name for name in keys if not row.get(name)]
            if set(row) != keys or empty:
                failures.append(
                    f"{LISTS}: a `[[{table}]]` row has {', '.join(sorted(keys))}, each "
                    f"with a value, and this one is {row}."
                )
            else:
                tables[table].append(row)
    return tables, failures


def app_of(path: str) -> str | None:
    return next((app for app, folder in FOLDERS.items() if path.startswith(folder)), None)


def position(test: str) -> tuple[str, str]:
    """Where a row's test sorts: by its path, then its name."""
    path, _, name = test.partition("::")
    return path, name


def disorder(tables: dict[str, list[dict]]) -> list[str]:
    """The first row or test out of order in each table."""
    failures = []
    for table, rows in tables.items():
        lists = []
        if table == "one_app_folder":
            firsts = [(row["path"], "") for row in rows]
        elif table == "uncompared":
            firsts = [(row["file"], "") for row in rows]
            lists = [(row["file"] + "::", row["tests"]) for row in rows]
        elif table == "pair":
            firsts = [position(row["mac"][0]) for row in rows]
            lists = [("", row[app]) for row in rows for app in FOLDERS]
        else:
            firsts = [position(row["tests"][0]) for row in rows]
            lists = [("", row["tests"]) for row in rows]
        out = [second for first, second in zip(firsts, firsts[1:]) if second < first]
        if not out:
            out = [
                position(prefix + second)
                for prefix, tests in lists
                for first, second in zip(tests, tests[1:])
                if position(prefix + second) < position(prefix + first)
            ]
        if out:
            path, name = out[0]
            failures.append(
                f"{LISTS}: `[[{table}]]` is out of order at {path}{'::' if name else ''}{name}. "
                "Order rows, and each row's tests, by path and then by name."
            )
    return failures


def snake(name: str) -> str:
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()


def camel(name: str) -> str:
    first, *rest = name.split("_")
    return first + "".join(word[:1].upper() + word[1:] for word in rest)


def compare(names: list[dict], text: str) -> tuple[list[str], str]:
    """The failures of the files' `names` against the lists in `text`, and what
    a passing check says."""
    files = {path: found for package in names for path, found in package.items()}
    swift = {path: found for path, found in files.items() if path.endswith(".swift")}
    rust = {path: found for path, found in files.items() if path.endswith(".rs")}
    tables, failures = read_lists(text)
    failures += disorder(tables)

    mac = mac_tests(swift)
    gpui, unreadable = gpui_tests(rust)
    failures += unreadable

    # Each test by the id a row names it by, with its app and the key of its
    # case's name.
    mac_keys = {key(name) for _, name in mac}
    tests: dict[str, tuple[str, str, str]] = {
        f"{path}::{name}": ("mac", path, key(name)) for path, name in mac
    }
    for path, modules, function in gpui:
        case = next((key(module) for module in modules if key(module) in mac_keys), key(function))
        tests["::".join([path, *modules, function])] = ("gpui", path, case)

    # The rows that name each test.
    named: dict[str, list[str]] = defaultdict(list)

    def names_test(table: str, test: str, app: str | None = None) -> None:
        if test not in tests or (app is not None and tests[test][0] != app):
            which = f"{APPS[app]} " if app else ""
            failures.append(f"{LISTS}: `[[{table}]]` names {test}, and there is no such {which}test.")
        else:
            named[test].append(table)

    machinery = set()
    for row in tables["one_app_folder"]:
        folder = row["path"].rstrip("/")
        under = [
            test
            for test, (_, path, _) in tests.items()
            if path == folder or path.startswith(folder + "/")
        ]
        if not under:
            failures.append(
                f"{LISTS}: `[[one_app_folder]]` names {row['path']}, and there is no test under it."
            )
        for test in under:
            named[test].append("one_app_folder")
            machinery.add(test)
    for table in ("one_app", "owed"):
        for row in tables[table]:
            for test in row["tests"]:
                names_test(table, test)
    for row in tables["uncompared"]:
        for name in row["tests"]:
            names_test("uncompared", f"{row['file']}::{name}", "gpui")
    for row in tables["pair"]:
        for app in FOLDERS:
            for test in row[app]:
                names_test("pair", test, app)
        sides = [{tests[test][2] for test in row[app] if test in tests} for app in FOLDERS]
        if sides[0] and sides[0] == sides[1]:
            failures.append(
                f"{LISTS}: the `[[pair]]` of {row['mac'][0]} is not needed: its two sides have "
                "the same names. Delete the row."
            )
    for test, rows in sorted(named.items()):
        if len(rows) > 1:
            failures.append(
                f"{LISTS}: two rows name {test} (`[[{'`, `[['.join(sorted(rows))}]]`). "
                "Keep one."
            )

    # The files of each app that have each name, in tests that no row names.
    free: dict[str, dict[str, set[str]]] = {app: defaultdict(set) for app in FOLDERS}
    # The names of each app's tests in rows that a namesake can end.
    waiting: dict[str, set[str]] = {app: set() for app in FOLDERS}
    for test, (app, path, case) in tests.items():
        if test not in named:
            free[app][case].add(path)
    for test, rows in sorted(named.items()):
        table = rows[0]
        if test in machinery or table == "pair":
            continue
        app, _, case = tests[test]
        waiting[app].add(case)
        if len(free[OTHER[app]].get(case, ())) > len(free[app].get(case, ())):
            failures.append(
                f"{LISTS}: the `[[{table}]]` test {test} has a namesake in the "
                f"{APPS[OTHER[app]]} app now. Delete it from the row."
            )

    for case in sorted(set(free["mac"]) & set(free["gpui"])):
        counts = {app: len(free[app][case]) for app in FOLDERS}
        if counts["mac"] != counts["gpui"]:
            where = ", ".join(sorted(free["mac"][case] | free["gpui"][case]))
            failures.append(
                f"`{case}` is in {counts['mac']} Mac files and {counts['gpui']} GPUI files "
                f"({where}). Rename a test to say what its screen is, or add its row to {LISTS}."
            )

    lacking = set()
    for test, (app, _, case) in sorted(tests.items()):
        other = OTHER[app]
        if test in named or case in free[other] or case in waiting[other]:
            continue
        lacking.add(app)
        function = test.rsplit("::", 1)[1]
        wanted = snake(function) if app == "mac" else camel(function)
        failures.append(
            f"{test}: the {APPS[app]} test has no {APPS[other]} namesake. Add the "
            f"{APPS[other]} test `{wanted}`, or add it to `[[owed]]` in {LISTS} while the "
            f"{APPS[other]} app lacks the test, or add a `[[one_app]]` row there with the "
            "platform reason."
        )
    if len(lacking) == 2:
        failures.append(
            "A test of each app is listed above with no namesake. When two of their names "
            "differ in a few words, one test was renamed: give the other app's test, or its "
            "inline module, the same name in the same commit."
        )

    listed = {
        table: sum(len(row["tests"]) for row in tables[table]) for table in ("owed", "uncompared")
    }
    return failures, (
        f"desktop test cases: {listed['owed']} owed and {listed['uncompared']} uncompared tests."
    )


# The commit hook


def uncompared(text: str) -> Counter:
    """The names of `[[uncompared]]`, without their files, which may move."""
    return Counter(
        name for row in tomllib.loads(text).get("uncompared", []) for name in row["tests"]
    )


def gained(before: str | None, after: str) -> list[str]:
    """The test names that `[[uncompared]]` of `after` has more often than that
    of `before`. The file's first version has no `before`."""
    if before is None:
        return []
    return sorted(uncompared(after) - uncompared(before))


def committed(revision: str) -> str | None:
    """The lists at `revision` (`HEAD`, or the empty string for the index)."""
    listed = subprocess.run(
        ["git", "show", f"{revision}:{LISTS}"], cwd=REPO, capture_output=True, text=True
    )
    return listed.stdout if listed.returncode == 0 else None


def check_kept() -> None:
    staged = committed("")
    if staged is None:
        raise SystemExit(f"{LISTS} is missing.")
    added = gained(committed("HEAD"), staged)
    for name in added:
        print(
            f"desktop test cases: {name}: `[[uncompared]]` in {LISTS} only shrinks. Give the "
            "test a namesake in the other app, or a row that says why it has none.",
            file=sys.stderr,
        )
    if added:
        raise SystemExit(1)


def main() -> None:
    if sys.argv[1:] == ["kept"]:
        check_kept()
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--write-names", type=Path)
    parser.add_argument("--names", type=Path, action="append", default=[])
    parser.add_argument("files", nargs="*")
    arguments = parser.parse_args()
    if arguments.write_names:
        names = {
            path: file_names(path, (arguments.root / path).read_text())
            for path in arguments.files
            if app_of(path)
        }
        arguments.write_names.write_text(json.dumps(names, separators=(",", ":")))
        return
    names = [json.loads(path.read_text()) for path in arguments.names]
    failures, passed = compare(names, (arguments.root / LISTS).read_text())
    if failures:
        print("\n".join(failures), file=sys.stderr)
        raise SystemExit(1)
    print(passed)


if __name__ == "__main__":
    main()
