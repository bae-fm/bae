#!/usr/bin/env python3
"""Flag unreferenced keys in the macOS, Android and shared UI string catalogs."""
import argparse
import json
import pathlib
import re
import sys
import tomllib
import xml.etree.ElementTree as ET

from rust_modules import ReachedFile, read_rust
from source_tokens import tokenize

ROOT = pathlib.Path(__file__).absolute().parent.parent
ALLOWLIST = "scripts/loc-orphans-allowlist.txt"
MAC_CATALOG = "apps/bae-macos/bae/bae/Localizable.xcstrings"
MAC_SOURCES = ["apps/bae-macos/bae/Modules", "apps/BaeKit/Sources"]
SHARED_CATALOG = "bae-bridge/loc/catalog.toml"

def allow(root):
    path = root / ALLOWLIST
    if path.exists():
        return {l.strip() for l in path.read_text().splitlines()
                if l.strip() and not l.startswith("#")}
    return set()

def grep_refs(root, src_dirs, exts):
    """All text content of source files (joined) for substring checks."""
    blobs = []
    for d in src_dirs:
        p = root / d
        if not p.exists():
            continue
        for f in p.rglob("*"):
            if f.suffix in exts and f.is_file():
                try:
                    blobs.append(f.read_text(errors="ignore"))
                except OSError as e:
                    # A file we can't read might be the one referencing a key, so
                    # a silent skip could produce a false orphan (this gates CI) —
                    # make it visible rather than swallow it.
                    print(f"warning: could not read {f}: {e}", file=sys.stderr)
    return "\n".join(blobs)

def xcstrings_keys(root, path):
    d = json.loads((root / path).read_text())
    return list(d.get("strings", {}).keys())

def android_keys(root, path):
    txt = (root / path).read_text()
    return re.findall(r'<string name="([^"]+)"', txt) + re.findall(r'<plurals name="([^"]+)"', txt)

def swift_escaped(s):
    # Swift source writes non-ASCII as `\u{XXXX}` (e.g. `…` -> `\u{2026}`,
    # `–` -> `\u{2013}`), so the literal key won't grep-match; check that form too.
    return "".join(c if ord(c) < 128 else f"\\u{{{ord(c):04x}}}" for c in s)

def apple_ref(k, src):
    # A key with a format specifier is the format string of an interpolated
    # `Text("\(a) by \(b)")` / `String(format:)` — the literal never appears in
    # source, so grep can't verify it. Treat as used (don't false-flag).
    if re.search(r"%(\d+\$)?[@a-zA-Z]|%lld", k):
        return True
    return (k in src) or (swift_escaped(k) in src)

def mac_refs(root):
    """The Mac catalog's keys that the Mac sources under `root` name."""
    src = grep_refs(root, MAC_SOURCES, {".swift"})
    return {k for k in xcstrings_keys(root, MAC_CATALOG) if apple_ref(k, src)}


def android_refs(root, keys):
    # Scan all of src/main so strings referenced from the manifest
    # (android:label) and res/xml (a widget provider's android:description), not
    # just Kotlin and layouts, count as used.
    src = grep_refs(root, ["apps/bae-android/app/src/main"], {".kt", ".xml"})
    return {
        k for k in keys
        if (f"R.string.{k}" in src) or (f"@string/{k}" in src)
        or (f"R.plurals.{k}" in src) or (f"@plurals/{k}" in src)
    }


def shared_source(path):
    """Skip fixtures and generated inputs within the app source filegroups."""
    excluded_dirs = {
        "androidtest", "benches", "examples", "fixtures", "generated", "previews",
        "test", "testmodules", "tests", "testsupport", "uitestsupport",
    }
    if excluded_dirs.intersection(part.lower() for part in path.parts[:-1]):
        return False
    if path.stem in {"UITestFixture", "PreviewData"} or path.stem.startswith("PreviewData+"):
        return False
    if path.suffix == ".rs" and (path.name == "build.rs" or path.stem.endswith(("_test", "_tests"))):
        return False
    if path.parts[:2] == ("apps", "bae-android"):
        return any(path.parts[i : i + 2] == ("src", "main") for i in range(len(path.parts) - 1))
    return True


def shared_xml_refs(path):
    document = ET.parse(path).getroot()
    if document.tag == "resources":
        for entry in list(document):
            # Catalog declarations contain translations, including text that looks like a key.
            if entry.tag in {"string", "plurals", "string-array"}:
                document.remove(entry)
    for element in document.iter():
        values = [element.text or ""] + [
            value for name, value in element.attrib.items()
            if not name.startswith("{http://schemas.android.com/tools}")
        ]
        for value in values:
            value = value.strip()
            if value.startswith("ui."):
                yield value
            resource = re.fullmatch(r"@(?:string|plurals)/(ui_[a-z0-9_]+)", value)
            if resource:
                yield resource[1]


def shared_code_refs(path):
    language = {".kt": "kotlin", ".rs": "rust", ".swift": "swift"}[path.suffix]
    tokens = tokenize(path.read_text(), language, keep_literals=True)
    literals = [
        (index, token.literal) for index, token in enumerate(tokens)
        if token.literal is not None and token.literal.startswith("ui.")
    ]
    if language == "rust" and literals:
        rust = ReachedFile(tokens, read_rust(tokens), test=False)
        yield from (value for index, value in literals if not rust.in_test(index))
    else:
        yield from (value for _, value in literals)
    if language == "kotlin":
        for index, token in enumerate(tokens[:-4]):
            if token.text != "R" or token.kind != "id":
                continue
            dot, kind, member, name = tokens[index + 1 : index + 5]
            if (dot.text == member.text == "." and kind.text in {"string", "plurals"}
                    and name.kind == "id" and name.text.startswith("ui_")):
                yield name.text


def shared_refs(root, sources):
    refs = set()
    for path in sources:
        if not shared_source(path):
            continue
        try:
            if path.suffix == ".xml":
                refs.update(shared_xml_refs(root / path))
            elif path.suffix in {".kt", ".rs", ".swift"}:
                refs.update(shared_code_refs(root / path))
        except (ET.ParseError, IndexError, ValueError) as error:
            raise ValueError(f"{path}: {error}") from error
    return refs


def read_refs(paths):
    return {key for path in paths for key in json.loads(path.read_text())}


def android_id(key):
    # Keep this mapping in step with sanitize_android_id in bae-loc.
    return key.replace(".", "_").replace("-", "_")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=pathlib.Path, default=ROOT, help="repository root")
    parser.add_argument("--write-mac-refs", type=pathlib.Path)
    parser.add_argument("--write-shared-refs", type=pathlib.Path)
    parser.add_argument("--platform", choices=["macos", "android", "shared"])
    parser.add_argument("--mac-refs", type=pathlib.Path, action="append", default=[])
    parser.add_argument("--shared-refs", type=pathlib.Path, action="append", default=[])
    parser.add_argument("sources", type=pathlib.Path, nargs="*")
    args = parser.parse_args()
    if args.write_mac_refs:
        args.write_mac_refs.write_text(json.dumps(sorted(mac_refs(args.root))))
        return 0
    if args.write_shared_refs:
        args.write_shared_refs.write_text(json.dumps(sorted(shared_refs(args.root, args.sources))))
        return 0

    if args.platform == "macos":
        label = "macOS"
        keys = xcstrings_keys(args.root, MAC_CATALOG)
        used = read_refs(args.mac_refs)
    elif args.platform == "android":
        label = "Android"
        keys = android_keys(args.root, "apps/bae-android/app/src/main/res/values/strings.xml")
        used = android_refs(args.root, keys)
    elif args.platform == "shared":
        label = "Shared UI"
        catalog = tomllib.loads((args.root / SHARED_CATALOG).read_text())
        keys = [key for key in catalog["messages"] if key.startswith("ui.")]
        refs = read_refs(args.shared_refs)
        used = {key for key in keys if key in refs or android_id(key) in refs}
    else:
        parser.error("Name a platform or a reference output.")

    allowed = allow(args.root)
    orphans = [k for k in keys if k not in used and k not in allowed]
    print(f"=== {label}: {len(orphans)} orphan(s) of {len(keys)} keys ===")
    for k in sorted(orphans):
        print(f"  {k!r}")
    print(f"\nTOTAL candidate orphans: {len(orphans)} (allowlist: {len(allowed)})")
    if orphans:
        print(
            f"\nDelete the unreferenced strings. If the app builds a key at runtime, "
            f"add the key to {ALLOWLIST}.",
            file=sys.stderr,
        )
    return 1 if orphans else 0

if __name__ == "__main__":
    sys.exit(main())
