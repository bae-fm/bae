#!/usr/bin/env python3
"""Lists the cases of test targets from their Swift or Kotlin sources.

Usage: list_test_cases.py MANIFEST

MANIFEST is JSON that test_cases.bzl writes. Each target's list goes to its
own file, one case on each line, named as the target's test.xml names it:

  - Swift, as apple_test_results.py names Xcode's cases: `Type/test()` for a
    test of a type, its nested types' names after the type's, and its
    parameters' labels in the parentheses (`Type/test(size:)`), and an XCTest
    method as `Class/testName()`. The list holds each Swift Testing function
    marked `@Test` and each `test` method with no parameters of a class that
    descends from XCTestCase, its inherited methods among them.
  - Kotlin, as JUnit names them: each method marked `@Test` of the classes
    that the target runs and of the classes they descend from, after the
    run class's qualified name and a `.`. A superclass's name resolves as
    Kotlin resolves it: through the file's imports, then its package, then
    its `*` imports.

A Swift manifest names the platform, the compilation conditions, each test
module's files, the files of the modules they use (`context`, read only for
the classes that descend from XCTestCase) and, for each list, the types it
takes (`only`) and leaves out (`skip`), each as `Type` or `Module.Type`. A
Kotlin manifest names the files and, for each list, the classes it runs; the
files declare each class those classes descend from. A source this reader
cannot follow fails the action instead of giving a wrong list.
"""

import json
import re
import sys
from pathlib import Path

_IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*|`[^`\n]+`")


class SourceError(Exception):
    pass


def _blank(text):
    """`text` with each character but a newline made a space."""
    return re.sub(r"[^\n]", " ", text)


def strip_literals(text, language):
    """`text` with its comments and the contents of its string literals made
    spaces, so that braces and words in them count for nothing. Each newline
    stays, so line numbers hold. Swift's interpolations `\\(...)` and Kotlin's
    `${...}` stay as code, since a string inside one ends where the code says.
    """
    out = []
    i = 0
    n = len(text)

    def string(start, raw_hashes, triple):
        """Scans a string literal whose opening quote ends before `start`;
        returns where it ends."""
        quote = '"""' if triple else '"'
        close = quote + "#" * raw_hashes
        escape = "\\" + "#" * raw_hashes
        j = start
        while j < n:
            if text.startswith(close, j):
                out.append(" " * len(close))
                return j + len(close)
            if language == "swift" and text.startswith(escape + "(", j):
                out.append(" " * (len(escape) + 1))
                j = code(j + len(escape) + 1, ")")
                out.append(" ")
                continue
            if language == "kotlin" and text.startswith("${", j):
                out.append("  ")
                j = code(j + 2, "}")
                out.append(" ")
                continue
            if language == "kotlin" and not triple and text[j] == "\\":
                out.append(_blank(text[j : j + 2]))
                j += 2
                continue
            if language == "swift" and text.startswith(escape, j):
                out.append(_blank(text[j : j + len(escape) + 1]))
                j += len(escape) + 1
                continue
            if text[j] == "\n" and not triple:
                raise SourceError("a string literal runs past the end of its line")
            out.append(_blank(text[j]))
            j += 1
        raise SourceError("a string literal has no end")

    def code(start, end):
        """Copies code from `start` until the unmatched `end`, which it
        blanks; returns where it stopped. With no `end`, runs to the text's
        end."""
        depth = 0
        j = start
        while j < n:
            c = text[j]
            if text.startswith("//", j):
                k = text.find("\n", j)
                k = n if k < 0 else k
                out.append(" " * (k - j))
                j = k
                continue
            if text.startswith("/*", j):
                level = 0
                k = j
                while k < n:
                    if text.startswith("/*", k):
                        level += 1
                        k += 2
                    elif text.startswith("*/", k):
                        level -= 1
                        k += 2
                        if level == 0 or language == "kotlin":
                            break
                    else:
                        k += 1
                else:
                    raise SourceError("a comment has no end")
                out.append(_blank(text[j:k]))
                j = k
                continue
            hashes = 0
            if language == "swift":
                while j + hashes < n and text[j + hashes] == "#":
                    hashes += 1
            if j + hashes < n and text[j + hashes] == '"' and (hashes == 0 or language == "swift"):
                triple = text.startswith('"""', j + hashes)
                opening = hashes + (3 if triple else 1)
                out.append(" " * opening)
                j = string(j + opening, hashes, triple)
                continue
            if language == "kotlin" and c == "'":
                k = j + 1
                while k < n and text[k] != "'":
                    k += 2 if text[k] == "\\" else 1
                out.append(_blank(text[j : k + 1]))
                j = k + 1
                continue
            if c in "({[":
                depth += 1
            elif c in ")}]":
                if depth == 0 and c == end:
                    return j + 1
                depth -= 1
            out.append(c)
            j += 1
        if end:
            raise SourceError("an interpolation has no end")
        return j

    code(0, None)
    return "".join(out)


# The UI framework that each platform's code can import, and no other.
_PLATFORM_UI = {"AppKit": "macOS", "UIKit": "iOS"}


def _condition(expression, defines, platform):
    """Whether the `#if` condition `expression` holds."""
    tokens = re.findall(r"&&|\|\||[!()]|[A-Za-z_][A-Za-z0-9_]*\([^()]*\)|[A-Za-z_][A-Za-z0-9_]*|\S", expression)
    position = 0

    def peek():
        return tokens[position] if position < len(tokens) else None

    def take():
        nonlocal position
        position += 1
        return tokens[position - 1]

    def primary():
        token = take()
        if token == "!":
            return not primary()
        if token == "(":
            value = either()
            if take() != ")":
                raise SourceError(f"cannot read the condition {expression}")
            return value
        if token in ("true", "false"):
            return token == "true"
        call = re.fullmatch(r"(os|canImport)\((\w+)\)", token)
        if call and call.group(1) == "os":
            return call.group(2) == platform
        if call and call.group(2) in _PLATFORM_UI:
            return _PLATFORM_UI[call.group(2)] == platform
        if re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", token):
            return token in defines
        raise SourceError(f"cannot read the condition {expression}")

    def both():
        value = primary()
        while peek() == "&&":
            take()
            value = primary() and value
        return value

    def either():
        value = both()
        while peek() == "||":
            take()
            value = both() or value
        return value

    value = either()
    if position != len(tokens):
        raise SourceError(f"cannot read the condition {expression}")
    return value


def apply_conditions(text, defines, platform):
    """`text` with the lines that its `#if` blocks leave out blanked."""
    lines = text.split("\n")
    # Each open block: whether its enclosing code is in, whether a branch of
    # it was taken, and whether the current branch is in.
    blocks = []
    for number, line in enumerate(lines):
        directive = re.match(r"\s*#(if|elseif|else|endif)\b(.*)", line)
        outer = all(block[2] for block in blocks)
        if directive:
            word, rest = directive.group(1), directive.group(2).strip()
            if word == "if":
                taken = _condition(rest, defines, platform)
                blocks.append([outer, taken, taken])
            elif not blocks:
                raise SourceError(f"#{word} with no #if on line {number + 1}")
            elif word == "elseif":
                block = blocks[-1]
                holds = not block[1] and _condition(rest, defines, platform)
                block[1] = block[1] or holds
                block[2] = holds
            elif word == "else":
                block = blocks[-1]
                block[2] = not block[1]
                block[1] = True
            else:
                blocks.pop()
            lines[number] = ""
        elif not outer:
            lines[number] = ""
    if blocks:
        raise SourceError("an #if has no #endif")
    return "\n".join(lines)


def _tokens(text):
    return re.findall(r"[A-Za-z_][A-Za-z0-9_]*|`[^`\n]+`|\S", text)


def _matching(tokens, start, opening, closing):
    """The index just past the token that closes the `opening` at `start`."""
    depth = 0
    for index in range(start, len(tokens)):
        if tokens[index] == opening:
            depth += 1
        elif tokens[index] == closing:
            depth -= 1
            if depth == 0:
                return index + 1
    raise SourceError(f"a {opening} has no {closing}")


def _is_name(token):
    return bool(_IDENTIFIER.fullmatch(token))


def _name(token):
    return token.strip("`")


_SWIFT_TYPE_WORDS = {"struct", "class", "enum", "actor", "extension", "protocol"}
# What may follow `class` when it is a modifier, as in `class func`.
_SWIFT_MEMBER_WORDS = {
    "func", "var", "let", "subscript", "init", "deinit", "override", "final",
    "static", "public", "private", "fileprivate", "internal", "open", "nonisolated",
    "convenience", "required", "dynamic", "lazy", "weak", "unowned", "mutating",
}


def _parameter_labels(tokens):
    """The argument labels of a Swift parameter list's tokens."""
    labels = []
    depth = 0
    current = []
    for token in tokens + [","]:
        if token in "([{<":
            depth += 1
        elif token in ")]}>":
            depth -= 1
        if token == "," and depth == 0:
            if current:
                before = current[: current.index(":")] if ":" in current else current
                names = [t for t in before if _is_name(t) and t not in ("inout", "borrowing", "consuming")]
                if not names:
                    raise SourceError("a parameter has no name")
                labels.append(_name(names[0]))
            current = []
        else:
            current.append(token)
    return labels


class SwiftFile:
    """What one Swift file declares: its types' superclasses, and the tests
    and test methods of each type, by the type's path of names."""

    def __init__(self, text, defines, platform):
        tokens = _tokens(apply_conditions(strip_literals(text, "swift"), defines, platform))
        # Each class's name: the first type it inherits from.
        self.supers = {}
        # Each type's path: its Swift Testing tests.
        self.tests = {}
        # Each type's path: its methods that XCTest runs if it is a test class.
        self.test_methods = {}
        # Each top-level type path the file declares or extends.
        self.types = set()
        scopes = []
        attributes = set()
        modifiers = set()
        index = 0
        while index < len(tokens):
            token = tokens[index]
            if token == "@" and index + 1 < len(tokens):
                attributes.add(tokens[index + 1])
                index += 2
                if index < len(tokens) and tokens[index] == "(" and not tokens[index - 1] in ("escaping", "Sendable"):
                    index = _matching(tokens, index, "(", ")")
                continue
            if token in _SWIFT_TYPE_WORDS and index + 1 < len(tokens) and (index == 0 or tokens[index - 1] != "."):
                following = tokens[index + 1]
                if token == "class" and following in _SWIFT_MEMBER_WORDS:
                    modifiers.add("class")
                    index += 1
                    continue
                if not _is_name(following):
                    index += 1
                    continue
                end = index + 2
                names = [_name(following)]
                while end + 1 < len(tokens) and tokens[end] == "." and _is_name(tokens[end + 1]):
                    names.append(_name(tokens[end + 1]))
                    end += 2
                if end < len(tokens) and tokens[end] == "<":
                    end = _matching(tokens, end, "<", ">")
                inherited = None
                if end < len(tokens) and tokens[end] == ":":
                    words = [t for t in tokens[end + 1 : end + 4] if _is_name(t)]
                    inherited = _name(words[0]) if words else None
                while end < len(tokens) and tokens[end] != "{":
                    end += 1
                if end == len(tokens):
                    raise SourceError(f"the {token} {'.'.join(names)} has no body")
                parent = scopes[-1] if scopes and scopes[-1] is not None else ()
                if scopes and scopes[-1] is None:
                    # A type inside a function is no suite.
                    path = None
                elif token == "extension":
                    path = tuple(names)
                else:
                    path = parent + tuple(names)
                if path is not None:
                    self.types.add(path[:1])
                    if token == "class" and inherited:
                        self.supers[path] = inherited
                scopes.append(path)
                attributes = set()
                modifiers = set()
                index = end + 1
                continue
            if token == "func" and index + 1 < len(tokens) and not _is_name(tokens[index + 1]):
                # An operator, such as `==`, which no test is.
                end = index + 1
                while end < len(tokens) and tokens[end] != "(":
                    end += 1
                if end == len(tokens):
                    raise SourceError("an operator function has no parameter list")
                attributes = set()
                modifiers = set()
                index = _matching(tokens, end, "(", ")")
                continue
            if token == "func" and index + 1 < len(tokens):
                name = _name(tokens[index + 1])
                end = index + 2
                if end < len(tokens) and tokens[end] == "<":
                    end = _matching(tokens, end, "<", ">")
                if end >= len(tokens) or tokens[end] != "(":
                    raise SourceError(f"the function {name} has no parameter list")
                close = _matching(tokens, end, "(", ")")
                labels = _parameter_labels(tokens[end + 1 : close - 1])
                inside = scopes[-1] if scopes else ()
                if inside is not None:
                    signature = name + "(" + "".join(label + ":" for label in labels) + ")"
                    if "Test" in attributes:
                        self.tests.setdefault(inside, []).append(signature)
                        if not inside:
                            self.types.add((signature,))
                    elif (
                        inside
                        and name.startswith("test")
                        and not labels
                        and not modifiers & {"static", "class"}
                    ):
                        self.test_methods.setdefault(inside, []).append(signature)
                attributes = set()
                modifiers = set()
                index = close
                continue
            if token in ("static", "class"):
                modifiers.add(token)
            elif token in ("var", "let", "init", "subscript", "case", "typealias"):
                attributes = set()
                modifiers = set()
            if token == "{":
                scopes.append(None)
                attributes = set()
                modifiers = set()
            elif token == "}":
                if not scopes:
                    raise SourceError("a } closes nothing")
                scopes.pop()
            index += 1
        if scopes:
            raise SourceError("a { has no }")


def swift_cases(manifest):
    defines = set(manifest["defines"])
    platform = manifest["platform"]

    def read(path):
        try:
            return SwiftFile(Path(path).read_text(encoding="utf-8"), defines, platform)
        except SourceError as error:
            raise SourceError(f"{path}: {error}") from None

    modules = {module: [read(path) for path in paths] for module, paths in manifest["modules"].items()}
    context = [read(path) for path in manifest["context"]]
    supers = {}
    for source in context + [s for sources in modules.values() for s in sources]:
        supers.update(source.supers)
    methods = {}
    for source in context + [s for sources in modules.values() for s in sources]:
        for path, names in source.test_methods.items():
            methods.setdefault(path, []).extend(names)

    def ancestors(path):
        found = [path]
        while path in supers:
            name = supers[path]
            path = (name,)
            if path in found:
                raise SourceError(f"the class {name} descends from itself")
            found.append(path)
        return found

    cases = []
    for module, sources in modules.items():
        for source in sources:
            for path, tests in source.tests.items():
                for test in tests:
                    cases.append((module, path, test))
            for path in source.supers:
                lineage = ancestors(path)
                if lineage[-1] != ("XCTestCase",):
                    continue
                for ancestor in lineage:
                    for test in methods.get(ancestor, []):
                        cases.append((module, path, test))
    return cases


def _selected(module, path, selectors):
    for selector in selectors:
        if "/" in selector:
            raise SourceError(f"a list selects whole types, not {selector}")
        named_module, _, name = selector.rpartition(".")
        if path[:1] == (name,) and named_module in ("", module):
            return True
    return False


def swift_lists(manifest):
    cases = swift_cases(manifest)
    lists = {}
    for output, selection in manifest["targets"].items():
        only, skip = selection["only"], selection["skip"]
        lists[output] = sorted(
            {
                "/".join(path + (test,))
                for module, path, test in cases
                if (not only or _selected(module, path, only)) and not _selected(module, path, skip)
            }
        )
    return lists


_KOTLIN_IMPORT = re.compile(r"^\s*import\s+([\w.]+?)(\.\*)?(?:\s+as\s+(\w+))?\s*;?\s*$", re.MULTILINE)


class KotlinFile:
    """What one Kotlin file declares: its package and imports, each top-level
    class's superclass as the file writes it, and each class's methods marked
    `@Test`."""

    def __init__(self, text):
        code = strip_literals(text, "kotlin")
        tokens = _tokens(code)
        # A newline ends Kotlin's package and import headers, which the tokens
        # lose.
        package = re.search(r"^\s*package\s+([\w.]+)", code, re.MULTILINE)
        self.package = package.group(1) if package else ""
        self.imports = {}
        self.star_imports = []
        for match in _KOTLIN_IMPORT.finditer(code):
            path, star, alias = match.groups()
            if star:
                self.star_imports.append(path)
            else:
                self.imports[alias or path.rsplit(".", 1)[-1]] = path
        self.supers = {}
        self.tests = {}
        depth = 0
        current = None
        current_depth = None
        annotations = set()
        index = 0
        while index < len(tokens):
            token = tokens[index]
            if token == "@" and index + 1 < len(tokens):
                annotations.add(tokens[index + 1])
                index += 2
                if index < len(tokens) and tokens[index] == "(":
                    index = _matching(tokens, index, "(", ")")
                continue
            if token == "class" and depth == 0 and index + 1 < len(tokens) and _is_name(tokens[index + 1]):
                current = _name(tokens[index + 1])
                current_depth = depth
                end = index + 2
                while end < len(tokens) and tokens[end] not in ("{", ":", "class", "fun"):
                    if tokens[end] == "(":
                        end = _matching(tokens, end, "(", ")")
                    else:
                        end += 1
                if end < len(tokens) and tokens[end] == ":":
                    superclass, end = _kotlin_superclass(tokens, end + 1)
                    if superclass:
                        self.supers[current] = superclass
                self.tests.setdefault(current, [])
                annotations = set()
                index = end
                continue
            if token == "fun" and index + 1 < len(tokens):
                name_at = index + 1
                if tokens[name_at] == "<":
                    name_at = _matching(tokens, name_at, "<", ">")
                if current and depth == current_depth + 1 and "Test" in annotations:
                    self.tests[current].append(_name(tokens[name_at]))
                annotations = set()
                index = name_at + 1
                continue
            if token in ("val", "var"):
                annotations = set()
            if token == "{":
                depth += 1
                annotations = set()
            elif token == "}":
                depth -= 1
            index += 1


    def qualified(self, name):
        return f"{self.package}.{name}" if self.package else name

    def candidates(self, written):
        """The qualified names that the class name `written` may mean here, in
        the order Kotlin tries them."""
        first, _, rest = written.partition(".")
        if first in self.imports:
            return [self.imports[first] + ("." + rest if rest else "")]
        if rest:
            return [written, self.qualified(written)]
        return [self.qualified(written)] + [f"{package}.{written}" for package in self.star_imports]


def _kotlin_superclass(tokens, start):
    """The superclass in the supertype list at `start`, as the file writes it,
    or None when each supertype is an interface; and the index past the list.
    The superclass is the supertype that calls a constructor."""
    superclass = None
    index = start
    while index < len(tokens) and _is_name(tokens[index]):
        parts = [_name(tokens[index])]
        index += 1
        while index + 1 < len(tokens) and tokens[index] == "." and _is_name(tokens[index + 1]):
            parts.append(_name(tokens[index + 1]))
            index += 2
        if index < len(tokens) and tokens[index] == "<":
            index = _matching(tokens, index, "<", ">")
        if index < len(tokens) and tokens[index] == "(":
            superclass = ".".join(parts)
            index = _matching(tokens, index, "(", ")")
        if index < len(tokens) and tokens[index] == ",":
            index += 1
            continue
        break
    return superclass, index


def kotlin_lists(manifest):
    classes = {}
    supers = {}
    for path in manifest["files"]:
        source = KotlinFile(Path(path).read_text(encoding="utf-8"))
        for name, tests in source.tests.items():
            classes[source.qualified(name)] = tests
        for name, written in source.supers.items():
            supers[source.qualified(name)] = (written, source.candidates(written))

    def superclass(qualified):
        if qualified not in supers:
            return None
        written, candidates = supers[qualified]
        for candidate in candidates:
            if candidate in classes:
                return candidate
        raise SourceError(f"no file declares {written}, the superclass of {qualified}")

    lists = {}
    for output, wanted in manifest["targets"].items():
        found = set()
        for qualified in wanted:
            if qualified not in classes:
                raise SourceError(f"no file declares the class {qualified}")
            tests = list(classes[qualified])
            seen = {qualified}
            name = superclass(qualified)
            while name and name not in seen:
                seen.add(name)
                tests += classes[name]
                name = superclass(name)
            if not tests:
                raise SourceError(f"the class {qualified} declares no test")
            found.update(f"{qualified}.{test}" for test in tests)
        lists[output] = sorted(found)
    return lists


def main(argv):
    manifest = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
    try:
        lists = (swift_lists if manifest["language"] == "swift" else kotlin_lists)(manifest)
    except SourceError as error:
        print(f"list_test_cases: {error}", file=sys.stderr)
        return 1
    for output, cases in lists.items():
        if not cases:
            print(f"list_test_cases: {output} lists no case", file=sys.stderr)
            return 1
        Path(output).write_text("".join(case + "\n" for case in cases), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
