#!/usr/bin/env python3
"""Checks that every field a screen read answers is read by some app.

Each app's build runs this over its own code, with the fields of its own bridge
(bae-uniffi-bindgen's `screen-fields`):

    check-screen-fields.py mac|ios --fields <json> --tree <Xcode build tree>
        --bindings-module BaeBridge --sources <folder>...
    check-screen-fields.py android --fields <json> --classes <folder or jar>...

and the commit hook runs

    check-screen-fields.py kept

screen-fields.toml lists the fields the Mac does not read. The Mac's bridge has
every field a phone's has, so the Mac's build fails on a field that the Mac does
not read and no list names. The `android` and `ios` lists name fields only that app
reads, and that app's build fails on one it does not read. The `unread` list
names fields that no app reads yet, and every build fails on one its app reads.
So a field that no app reads fails a build unless `unread` names it, and
`kept` refuses an `unread` name that the last commit lacks.

A Swift read is a lookup of the field's property in its type that the
compiler records in a source's dependency file, other than one the source only
assigns to, such as a read, a key path or a protocol conformance the field
answers; or, for an enum case's value, a pattern that binds it. Xcode's
compilation cache keeps the dependency files, so a build that the cache
answered whole has them. A Kotlin read is a call of the field's getter
or of its destructuring function in the app's compiled classes. Reads in the
generated bindings, tests and shots do not count.
"""

from __future__ import annotations

import argparse
import json
import os
import struct
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

sys.dont_write_bytecode = True

from source_tokens import bracket_pairs, tokenize  # noqa: E402

REPO = Path(__file__).absolute().parent.parent
LISTS = REPO / "screen-fields.toml"
APPS = {"mac": "the Mac app", "ios": "the iOS app", "android": "the Android app"}


def read_lists(path: Path) -> dict[str, set[str]]:
    return parse_lists(path.read_text(), path)


def parse_lists(text: str, path: Path) -> dict[str, set[str]]:
    written = tomllib.loads(text)
    if set(written) != {"unread", "android", "ios"}:
        raise SystemExit(f"{path.name}: it holds the lists `unread`, `android` and `ios`.")
    lists = {name: set(entries) for name, entries in written.items()}
    for app in ("android", "ios"):
        for both in sorted(lists["unread"] & lists[app]):
            raise SystemExit(f"{path.name}: `unread` and `{app}` both name {both}.")
    return lists


def problems(
    app: str, fields: list[dict], read: set[str], lists: dict[str, set[str]]
) -> list[str]:
    """What fails the build of `app`, which reads `read` of `fields`."""
    answered = {field["id"]: field for field in fields}
    listed = lists["unread"] | lists["android"] | lists["ios"]
    # The lists this app's build holds to account.
    own = listed if app == "mac" else lists[app]
    found = []

    def say(name: str, what: str) -> None:
        reads = answered[name]["reads"] if name in answered else []
        where = f" (answered by {', '.join(reads)})" if reads else ""
        found.append(f"{name}{where}: {what}")

    if app == "mac":
        for name in sorted(set(answered) - read - listed):
            say(
                name,
                "the Mac app does not read it. Cut the field and what only it reads, "
                f"or, if a phone app reads it, name it in `android` or `ios` in {LISTS.name}.",
            )
        for name in sorted(listed & read):
            say(name, f"the Mac app reads it. Remove it from {LISTS.name}.")
    else:
        for name in sorted(lists[app] & set(answered)):
            if name not in read:
                say(
                    name,
                    f"`{app}` in {LISTS.name} names it, and {APPS[app]} does not read it. "
                    "Cut the field and what only it reads.",
                )
        for name in sorted(lists["unread"] & read):
            say(name, f"{APPS[app]} reads it. Remove it from `unread` in {LISTS.name}.")
    for name in sorted(own - set(answered)):
        say(name, f"no screen read answers it. Remove it from {LISTS.name}.")
    return found


def grown(before: str | None, after: str) -> list[str]:
    """The fields that the `unread` list of `after` names and that of `before`
    lacks. The file's first version has no `before` and names what it names."""
    if before is None:
        return []
    added = parse_lists(after, LISTS)["unread"] - parse_lists(before, LISTS)["unread"]
    return sorted(added)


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


def xcode_dependency_files(tree: Path) -> dict[Path, Path]:
    """Each Swift source an Xcode build into `tree` compiled, and the
    dependency file it wrote for it, from each target's output file map."""
    found = {}
    for output_map in sorted((tree / "Build" / "Intermediates.noindex").rglob("*-OutputFileMap.json")):
        for source, outputs in json.loads(output_map.read_text()).items():
            if source and "swift-dependencies" in outputs:
                found[Path(os.path.realpath(source))] = Path(outputs["swift-dependencies"])
    return found


def swift_reads(
    fields: list[dict], dependencies: dict[Path, Path], module: str, sources: list[Path]
) -> set[str]:
    """The fields of the bindings' module `module` that the Swift files under
    `sources` read, from the dependency file of each source (`dependencies`).

    A file's dependency file names each member it looks up and the type it
    looks it up in, whether it reads the member, writes it, makes a key path of
    it or conforms to a protocol it answers. The file's own tokens then tell a
    read from a write: a member every mention of which in the file is assigned
    to is not read there. An enum case's value is read where a pattern of the
    case binds or compares it."""
    import swift_deps

    roots = [os.path.realpath(folder) + os.sep for folder in sources]
    app_files = {
        source: deps for source, deps in dependencies.items() if str(source).startswith(tuple(roots))
    }
    if not app_files:
        raise SystemExit(f"the build compiled no source under {', '.join(roots)}.")

    uses = {}
    for source, deps in app_files.items():
        if not deps.is_file():
            raise SystemExit(f"{deps}: missing, the dependency file of {source}. Build the app first.")
        uses[source] = swift_deps.uses(deps)
    contexts = {use.context.partition("@")[0] for found in uses.values() for use in found}
    types = swift_deps.demangled(contexts)
    prefix = module + "."

    properties = {
        (field["type"], field["property"]): field["id"]
        for field in fields
        if field["variant"] is None
    }
    cases: dict[tuple[str, str], list[str]] = {}
    for field in fields:
        if field["variant"] is not None:
            cases.setdefault((field["type"], field["swift_variant"]), []).append(field["id"])

    read = set()
    for source, found in uses.items():
        members = set()
        for use in found:
            shown = types[use.context.partition("@")[0]]
            if shown.startswith(prefix):
                members.add((shown[len(prefix) :], use.name))
        if not members:
            continue
        tokens = tokenize(source.read_text(), "swift")
        pairs = bracket_pairs(tokens)
        for member in members:
            if member in properties and not only_written(tokens, member[1]):
                read.add(properties[member])
            values = cases.get(member)
            if values:
                for position in bound_positions(tokens, pairs, member[1], len(values)):
                    read.add(values[position])
    return read


def only_written(tokens, name: str) -> bool:
    """Whether the file mentions `name` and each mention, other than as an
    argument's label, is the target of an assignment."""
    mentions = [
        at
        for at, token in enumerate(tokens)
        if token.kind == "id"
        and token.text == name
        and not (at + 1 < len(tokens) and tokens[at + 1].text == ":")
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
    parser.add_argument("--tree", type=Path)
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
    else:
        if not (arguments.tree and arguments.bindings_module and arguments.sources):
            parser.error(f"{arguments.app} takes --tree, --bindings-module and --sources")
        read = swift_reads(
            fields,
            xcode_dependency_files(arguments.tree),
            arguments.bindings_module,
            arguments.sources,
        )

    found = problems(arguments.app, fields, read, read_lists(LISTS))
    for problem in found:
        print(f"screen field: {problem}", file=sys.stderr)
    if found:
        raise SystemExit(f"{len(found)} screen field problems in {APPS[arguments.app]}.")
    print(f"{APPS[arguments.app]} reads {len(read)} of {len(fields)} screen fields.")


if __name__ == "__main__":
    main()
