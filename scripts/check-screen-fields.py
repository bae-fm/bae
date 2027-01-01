#!/usr/bin/env python3
"""Checks that every field a screen read answers is read by some app.

The Mac, iPhone and Android builds run this over their own code, with the
fields of their own bridge (bae-uniffi-bindgen's `screen-fields`):

    check-screen-fields.py mac --fields <json> --index-stores <folder>...
        --bindings-module BaeBridge --sources <folder>...
    check-screen-fields.py ios --fields <json> --index-stores <folder>...
        --bindings-module BaeBridge --sources <folder>...
    check-screen-fields.py android --fields <json> --classes <folder or jar>...

a branch's checks run it over the sources of the Mac app and of the Windows and
Linux app, with no app compile (//scripts:mac_screen_fields_in_sources and
//scripts:gpui_screen_fields_in_sources):

    check-screen-fields.py mac-sources --fields <json> --sources <folder>...
    check-screen-fields.py gpui-sources --fields <json> --sources <folder>...

and the commit hook runs

    check-screen-fields.py kept

screen-fields.toml lists the fields the Mac does not read. The Mac's bridge has
every field a phone's has, so the Mac's build fails on a field that the Mac does
not read and no list names. The `android`, `ios` and `gpui` lists name fields
that the Android app, the iPhone app, and the Windows and Linux app read and the
Mac does not. That app's check fails on a field of its list that it does not
read. The `unread` list names fields that no app reads yet, and the Mac, iPhone
and Android builds each fail on one their app reads. So a field that no app
reads fails a build unless `unread` names it, and `kept` refuses an `unread`
name that the last commit lacks.

A Swift read is a reference to the field's property in its type that the
compiler records, other than one the source only assigns to, such as a read, a
key path or a protocol conformance the field answers; or, for an enum case's
value, a pattern that binds it. The Mac's and the iPhone's compiles record each
reference in the index stores of their modules. A Kotlin read is a call of the field's getter or of
its destructuring function in the app's compiled classes. Reads in the generated
bindings, tests and shots do not count.

`mac-sources` reads the fields that the Mac's sources may read: a file refers to
a member of a bridge type when it has the member's name as an identifier other
than an argument label. It fails a field that no list names and no source may
read, and a listed name that no screen read answers. A name in a source can
belong to another type, so sources don't show that the Mac reads a listed field,
and a field whose name a file uses for another type passes: the Mac's build
judges both.

`gpui-sources` fails a field of the `gpui` list that the Rust sources of the
Windows and Linux app cannot read. A file may read an enum case's value where it
has the case with the value's name in braces, other than as `name: _`, and a
record's field there or where it has the name after a `.`. A file that builds
the value passes too, so the check reads the crates that the app ships, and not
those of its tests, fixtures and shots, and leaves out the test files of the
crates it reads: `*_tests.rs`, `tests.rs` and the files of a `tests` folder. It
judges no field of another list.
"""

from __future__ import annotations

import argparse
import json
import struct
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

sys.dont_write_bytecode = True

from source_tokens import CLOSING, OPENING, bracket_pairs, tokenize  # noqa: E402

REPO = Path(__file__).absolute().parent.parent
LISTS = REPO / "screen-fields.toml"
APPS = {
    "mac": "the Mac app",
    "mac-sources": "the Mac app",
    "ios": "the iPhone app",
    "android": "the Android app",
    "gpui-sources": "the Windows and Linux app",
}
# The list in screen-fields.toml of the fields that each of these apps reads and
# the Mac does not.
OWN_LISTS = {"android": "android", "ios": "ios", "gpui-sources": "gpui"}


def read_lists(path: Path) -> dict[str, set[str]]:
    return parse_lists(path.read_text(), path)


def parse_lists(text: str, path: Path) -> dict[str, set[str]]:
    written = tomllib.loads(text)
    if set(written) != {"unread", *OWN_LISTS.values()}:
        raise SystemExit(f"{path.name}: it holds the lists `unread`, `android`, `ios` and `gpui`.")
    lists = {name: set(entries) for name, entries in written.items()}
    for own in OWN_LISTS.values():
        for both in sorted(lists["unread"] & lists[own]):
            raise SystemExit(f"{path.name}: `unread` and `{own}` both name {both}.")
    return lists


def problems(
    app: str, fields: list[dict], read: set[str], lists: dict[str, set[str]]
) -> list[str]:
    """What fails the check of `app`, which reads `read` of `fields`, or, for
    `mac-sources` and `gpui-sources`, may read them."""
    answered = {field["id"]: field for field in fields}
    listed = set().union(*lists.values())
    # The names this app's check answers for.
    own = lists[OWN_LISTS[app]] if app in OWN_LISTS else listed
    found = []

    def say(name: str, what: str) -> None:
        reads = answered[name]["reads"] if name in answered else []
        where = f" (answered by {', '.join(reads)})" if reads else ""
        found.append(f"{name}{where}: {what}")

    if app in OWN_LISTS:
        for name in sorted(own & set(answered)):
            if name not in read:
                say(
                    name,
                    f"`{OWN_LISTS[app]}` in {LISTS.name} names it, and {APPS[app]} does not "
                    "read it. Cut the field and what only it reads.",
                )
        if app != "gpui-sources":
            for name in sorted(lists["unread"] & read):
                say(name, f"{APPS[app]} reads it. Remove it from `unread` in {LISTS.name}.")
    else:
        for name in sorted(set(answered) - read - listed):
            say(
                name,
                "the Mac app does not read it. Cut the field and what only it reads, "
                "or, if another app reads it, name it in that app's list, `android`, `ios` "
                f"or `gpui`, in {LISTS.name}.",
            )
        if app == "mac":
            for name in sorted(listed & read):
                say(name, f"the Mac app reads it. Remove it from {LISTS.name}.")
    for name in sorted(own - set(answered)):
        say(name, f"no screen read answers it. Remove it from {LISTS.name}.")
    return found


def grown(before: str | None, after: str) -> list[str]:
    """The fields that the `unread` list of `after` names and that of `before`
    lacks. The file's first version has no `before` and names what it names."""
    if before is None:
        return []
    # The commit that changes which lists the file has compares them too.
    return sorted(parse_lists(after, LISTS)["unread"] - set(tomllib.loads(before)["unread"]))


def committed(revision: str) -> str | None:
    """The lists at `revision` (`HEAD`, or the empty string for the index)."""
    listed = subprocess.run(
        ["git", "show", f"{revision}:{LISTS.name}"], cwd=REPO, capture_output=True, text=True
    )
    return listed.stdout if listed.returncode == 0 else None


def check_kept() -> None:
    staged = committed("")
    if staged is None:
        raise SystemExit(f"{LISTS.name} is missing.")
    added = grown(committed("HEAD"), staged)
    for name in added:
        print(
            f"screen field: {name}: `unread` in {LISTS.name} only shrinks. "
            "Cut the field, or read it.",
            file=sys.stderr,
        )
    if added:
        raise SystemExit(1)


# Swift


def index_uses(stores: list[Path], sources: list[Path]) -> dict[Path, set]:
    """The members each Swift source under `sources` refers to, from the index
    `stores` of the modules that compiled them. A compile records a source by
    the path it had where it ran, so a source is the file of the same path
    from the first of `sources` that its recorded path ends in."""
    import swift_index

    found: dict[Path, set] = {}
    for recorded, uses in swift_index.uses(stores).items():
        for folder in sources:
            marker = "/" + folder.as_posix().strip("/") + "/"
            at = ("/" + recorded).rfind(marker)
            if at >= 0:
                source = Path(("/" + recorded)[at + 1 :])
                if not source.is_file():
                    raise SystemExit(f"{source}: the index names it, and it is not here.")
                found.setdefault(source, set()).update(uses)
                break
    if not found:
        folders = ", ".join(str(folder) for folder in sources)
        raise SystemExit(f"the build compiled no source under {folders}.")
    return found


def module_members(uses: dict[Path, set], module: str) -> dict[Path, set[tuple[str, str]]]:
    """The members of the types of the bindings' module `module` that each file
    of `uses` looks up, each as its type and name."""
    prefix = module + "."
    return {
        source: {
            (use.context[len(prefix) :], use.name) for use in found if use.context.startswith(prefix)
        }
        for source, found in uses.items()
    }


def source_members(fields: list[dict], sources: list[Path]) -> dict[Path, set[tuple[str, str]]]:
    """The members of the `fields`' types that each Swift file under `sources`
    may look up: those whose name the file has as an identifier other than an
    argument label."""
    declared = {(field["type"], field["swift_variant"] or field["property"]) for field in fields}
    found = {}
    for folder in sources:
        for source in folder.rglob("*.swift"):
            names = unlabelled_names(tokenize(source.read_text(), "swift"))
            found[source] = {member for member in declared if member[1] in names}
    return found


def unlabelled_names(tokens) -> set[str]:
    """The identifiers of the file other than its argument labels. A label has
    `:` after it and `(` or `,` before it, and its innermost open bracket is
    `(`."""
    names = set()
    opened = []
    for at, token in enumerate(tokens):
        if token.kind == "punct":
            if token.text in OPENING:
                opened.append(token.text)
            elif token.text in CLOSING:
                opened.pop()
        elif token.kind == "id":
            label = (
                opened[-1:] == ["("]
                and tokens[at - 1].text in ("(", ",")
                and tokens[at + 1].text == ":"
            )
            if not label:
                names.add(token.text)
    return names


def swift_reads(fields: list[dict], members: dict[Path, set[tuple[str, str]]]) -> set[str]:
    """The fields that the app's Swift files read, from the members of the
    bindings' types that each file looks up (`members`: the file, and each
    member's type and name).

    A file looks up each member whether it reads it, writes it, makes a key
    path of it or conforms to a protocol it answers. The file's own tokens then
    tell a read from a write: a member every mention of which in the file is
    assigned to is not read there. An enum case's value is read where a pattern
    of the case binds or compares it."""
    properties = {
        (field["type"], field["property"]): field["id"]
        for field in fields
        if field["variant"] is None
    }
    cases: dict[tuple[str, str], list[str]] = {}
    for field in fields:
        if field["variant"] is not None:
            cases.setdefault((field["type"], field["swift_variant"]), []).append(field["id"])

    parsed = {}
    for source in members:
        tokens = tokenize(source.read_text(), "swift")
        parsed[source] = (tokens, bracket_pairs(tokens))
    requirements = protocol_requirements(parsed.values())

    read = set()
    for source, looked_up in members.items():
        tokens, pairs = parsed[source]
        found = set(looked_up)
        # A type that conforms to a protocol answers its requirements, which
        # the index store records as no reference.
        for type_name, protocols in conformances(tokens):
            for protocol in protocols:
                found.update((type_name, name) for name in requirements.get(protocol, ()))
        for member in found:
            if member in properties and not only_written(tokens, member[1]):
                read.add(properties[member])
            values = cases.get(member)
            if values:
                for position in bound_positions(tokens, pairs, member[1], len(values)):
                    read.add(values[position])
    return read


def protocol_requirements(files) -> dict[str, set[str]]:
    """The properties and functions each protocol declared in `files` (their
    tokens and bracket pairs) requires, with the standard library's
    Identifiable."""
    found: dict[str, set[str]] = {"Identifiable": {"id"}}
    for tokens, pairs in files:
        for at, token in enumerate(tokens):
            if token.text != "protocol" or at + 1 >= len(tokens) or tokens[at + 1].kind != "id":
                continue
            opening = next((i for i in range(at, len(tokens)) if tokens[i].text == "{"), None)
            if opening is None:
                continue
            names = found.setdefault(tokens[at + 1].text, set())
            for inside in range(opening, pairs[opening]):
                if tokens[inside].text in ("var", "let", "func") and tokens[inside + 1].kind == "id":
                    names.add(tokens[inside + 1].text)
    return found


def conformances(tokens) -> list[tuple[str, list[str]]]:
    """Each `extension Type: Protocol, ...` of the file: the type, and the
    protocols that the extension adds."""
    found = []
    for at, token in enumerate(tokens):
        if token.text != "extension":
            continue
        header = []
        for later in tokens[at + 1 :]:
            if later.text in ("{", "where"):
                break
            header.append(later)
        names = [t.text for t in header]
        if ":" not in names:
            continue
        colon = names.index(":")
        type_ids = [t.text for t in header[:colon] if t.kind == "id"]
        protocols = [t.text for t in header[colon + 1 :] if t.kind == "id" and t.text != "retroactive"]
        if type_ids:
            found.append((type_ids[-1], protocols))
    return found


def only_written(tokens, name: str) -> bool:
    """Whether the file mentions `name` and each mention is the target of an
    assignment. A name before a `:` is a label or a declaration's name, and no
    mention, unless it follows a `.` or a `?`, as a ternary's value does."""
    mentions = [
        at
        for at, token in enumerate(tokens)
        if token.kind == "id"
        and token.text == name
        and not (
            at + 1 < len(tokens)
            and tokens[at + 1].text == ":"
            and tokens[at - 1].text not in (".", "?.", "?")
        )
    ]
    return bool(mentions) and all(
        at + 1 < len(tokens) and tokens[at + 1].text == "=" for at in mentions
    )


def bound_positions(tokens, pairs, case: str, count: int) -> set[int]:
    """The positions of the values that the file's patterns of `case` bind or
    compare, of the case's `count` values."""
    positions = set()
    for at, token in enumerate(tokens):
        if token.text != case or token.kind != "id":
            continue
        opening = at + 1
        if at == 0 or tokens[at - 1].text != "." or opening >= len(tokens):
            continue
        if tokens[opening].text != "(":
            continue
        closing = pairs[opening]
        elements = [[]]
        inside = opening + 1
        while inside < closing:
            if tokens[inside].text in "([{":
                elements[-1].extend(tokens[inside : pairs[inside] + 1])
                inside = pairs[inside] + 1
                continue
            if tokens[inside].text == ",":
                elements.append([])
            else:
                elements[-1].append(tokens[inside])
            inside += 1
        # A label does not change what the element does with its value.
        texts = [
            [token.text for token in (element[2:] if is_labelled(element) else element)]
            for element in elements
        ]
        binds = any(text == ["_"] or text[:1] in (["let"], ["var"]) for text in texts)
        if not binds and not in_pattern(tokens, at - 1):
            continue
        if len(texts) == 1 and count > 1:
            # One name for the whole tuple of values.
            if texts[0] != ["_"]:
                positions.update(range(count))
            continue
        if len(texts) != count:
            # A case of the same name with another count of values: another
            # type's.
            continue
        positions.update(position for position, text in enumerate(texts) if text != ["_"])
    return positions


def is_labelled(element) -> bool:
    return len(element) > 2 and element[0].kind == "id" and element[1].text == ":"


def in_pattern(tokens, dot: int) -> bool:
    """Whether the `.` at `dot` is in the pattern of a `case` or a `catch`."""
    for token in reversed(tokens[:dot]):
        if token.text in ("case", "catch"):
            return True
        if not (token.kind == "id" or token.text in (".", "(", ",", "?")):
            return False
    return False


# Rust


def rust_reads(fields: list[dict], sources: list[Path]) -> set[str]:
    """The fields that the Rust files under `sources`, other than their test
    files, may read: an enum case's value where a file names it in the case's
    braces, and a record's field there or after a `.`."""
    files = [
        source
        for folder in sources
        for source in folder.rglob("*.rs")
        if not is_rust_test(source.relative_to(folder))
    ]
    if not files:
        folders = ", ".join(str(folder) for folder in sources)
        raise SystemExit(f"no Rust file of the app is under {folders}.")
    read = set()
    for source in files:
        tokens = tokenize(source.read_text(), "rust")
        pairs = bracket_pairs(tokens)
        dotted = {
            after.text
            for dot, after in zip(tokens, tokens[1:])
            if dot.text == "." and after.kind == "id"
        }
        named = rust_named(tokens, pairs)
        for field in fields:
            name = field["id"].rpartition(".")[2]
            if (field["variant"] or field["type"], name) in named or (
                field["variant"] is None and name in dotted
            ):
                read.add(field["id"])
    return read


def is_rust_test(source: Path) -> bool:
    """Whether the file at `source`, a path below a crate's source folder, contains tests."""
    return source.stem == "tests" or source.stem.endswith("_tests") or "tests" in source.parts[:-1]


def rust_named(tokens, pairs) -> set[tuple[str, str]]:
    """The fields that the file's `Name { field, .. }` name with more than a `_`,
    each as the last word of the name before the braces and the field."""
    found = set()
    for opening, token in enumerate(tokens):
        if token.text != "{" or opening == 0 or tokens[opening - 1].kind != "id":
            continue
        at = opening + 1
        starts = True
        while at < pairs[opening]:
            if starts and tokens[at].kind == "id":
                ignored = [part.text for part in tokens[at + 1 : at + 3]] == [":", "_"]
                if not ignored:
                    found.add((tokens[opening - 1].text, tokens[at].text))
            starts = tokens[at].text == ","
            at = pairs[at] + 1 if tokens[at].text in OPENING else at + 1
    return found


# Kotlin

# The package of each component of the bridge's library, one of which declares
# a field's type.
BINDINGS_PACKAGES = (
    "uniffi/bae_bridge/",
    "uniffi/bae_bridge_shared/",
    "uniffi/bae_bridge_editing/",
    "uniffi/bae_bridge_import/",
    "uniffi/bae_bridge_people/",
    "uniffi/bae_bridge_playback/",
    "uniffi/bae_bridge_playlists/",
    "uniffi/bae_bridge_search/",
    "uniffi/bae_bridge_motion/",
    "uniffi/bae_bridge_album_grid/",
    "uniffi/bae_bridge_albums/",
    "uniffi/bae_bridge_settings/",
    "uniffi/bae_bridge_transfers/",
    "uniffi/bae_bridge_sync/",
)


def kotlin_reads(fields: list[dict], classes: list[Path]) -> set[str]:
    by_member = {}
    for field in fields:
        declared = field["type"]
        if field["variant"] is not None:
            declared += "$" + field["variant"]
        name = field["property"]
        getter = name if name[:2] == "is" and name[2:3].isupper() else "get" + upper_first(name)
        for package in BINDINGS_PACKAGES:
            by_member[(package + declared, getter)] = field["id"]
            by_member[(package + declared, f"component{field['position'] + 1}")] = field["id"]

    read = set()
    for path in classes:
        compiled = compiled_classes(path)
        if not compiled:
            raise SystemExit(f"{path}: no compiled classes. Compile the app first.")
        for data in compiled:
            for owner, member in referenced_members(data):
                # Kotlin appends a hash to the name of a getter of an unsigned
                # number.
                found = by_member.get((owner, member.partition("-")[0]))
                if found:
                    read.add(found)
    return read


def compiled_classes(path: Path) -> list[bytes]:
    """The class files of a folder of classes, or of a jar such as Bazel's."""
    if path.is_dir():
        return [file.read_bytes() for file in sorted(path.rglob("*.class"))]
    with zipfile.ZipFile(path) as jar:
        return [jar.read(name) for name in sorted(jar.namelist()) if name.endswith(".class")]


def upper_first(name: str) -> str:
    return name[:1].upper() + name[1:]


def referenced_members(data: bytes):
    """Each (class, member) the constant pool of a class file refers to."""
    (count,) = struct.unpack_from(">H", data, 8)
    pool: dict[int, tuple] = {}
    offset = 10
    index = 1
    # The bytes each kind of constant takes after its tag, but for text.
    sizes = {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4, 12: 4,
             15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}
    while index < count:
        tag = data[offset]
        offset += 1
        if tag == 1:
            (length,) = struct.unpack_from(">H", data, offset)
            pool[index] = (tag, data[offset + 2 : offset + 2 + length].decode("utf-8", "replace"))
            offset += 2 + length
        else:
            if tag == 7:
                pool[index] = (tag, *struct.unpack_from(">H", data, offset))
            elif tag in (9, 10, 11, 12):
                pool[index] = (tag, *struct.unpack_from(">HH", data, offset))
            offset += sizes[tag]
        # A long or a double takes two places in the pool.
        index += 2 if tag in (5, 6) else 1
    for entry in pool.values():
        if entry[0] in (9, 10, 11):
            owner = pool[pool[entry[1]][1]][1]
            member = pool[pool[entry[2]][1]][1]
            yield owner, member


def main() -> None:
    if sys.argv[1:] == ["kept"]:
        check_kept()
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("app", choices=sorted(APPS))
    parser.add_argument("--fields", type=Path, required=True)
    parser.add_argument("--index-stores", type=Path, nargs="+")
    parser.add_argument("--bindings-module")
    parser.add_argument("--sources", type=Path, nargs="+")
    parser.add_argument("--classes", type=Path, nargs="+")
    arguments = parser.parse_args()

    fields = json.loads(arguments.fields.read_text())["fields"]
    if not fields:
        raise SystemExit(f"{arguments.fields}: it lists no fields.")
    if arguments.app == "android":
        if not arguments.classes:
            parser.error("android takes --classes")
        read = kotlin_reads(fields, arguments.classes)
    elif arguments.app == "mac-sources":
        if not arguments.sources:
            parser.error("mac-sources takes --sources")
        read = swift_reads(fields, source_members(fields, arguments.sources))
    elif arguments.app == "gpui-sources":
        if not arguments.sources:
            parser.error("gpui-sources takes --sources")
        read = rust_reads(fields, arguments.sources)
    else:
        if not (arguments.bindings_module and arguments.sources):
            parser.error(f"{arguments.app} takes --bindings-module and --sources")
        if not arguments.index_stores:
            parser.error(f"{arguments.app} takes --index-stores")
        uses = index_uses(arguments.index_stores, arguments.sources)
        read = swift_reads(fields, module_members(uses, arguments.bindings_module))

    found = problems(arguments.app, fields, read, read_lists(LISTS))
    for problem in found:
        print(f"screen field: {problem}", file=sys.stderr)
    if found:
        raise SystemExit(f"{len(found)} screen field problems in {APPS[arguments.app]}.")
    reads = "may read" if arguments.app in ("mac-sources", "gpui-sources") else "reads"
    print(f"{APPS[arguments.app]} {reads} {len(read)} of {len(fields)} screen fields.")


if __name__ == "__main__":
    main()
