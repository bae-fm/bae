#!/usr/bin/env python3
"""Flag chrome localization keys that no source file references (dead strings).

Per platform, load the chrome catalog's keys and grep that platform's source for
a reference. A key with zero references is a candidate orphan — delete it, or
allowlist it in scripts/loc-orphans-allowlist.txt if it is referenced
dynamically (a key built at runtime that grep can't see).

The Mac app's sources are in two packages. `--write-mac-refs` writes the keys
that the sources under the tree name, one run for each package, and
`--platform=macos --mac-refs=<file>...` joins them; `--platform=android` reads
the Android app, which is one package.

Gates CI: exits non-zero if any chrome key is unreferenced and not allowlisted.
The substring match is permissive (a key that is a substring of other text reads
as "used"), so it does not false-fail on referenced strings; the allowlist is
the escape hatch for genuinely runtime-built keys grep can't see. (core.* keys
are hard-gated separately by the loc_key_coverage test in bae-bridge.)
"""
import argparse, json, re, sys, pathlib

ROOT = pathlib.Path(__file__).absolute().parent.parent
ALLOWLIST = ROOT / "scripts/loc-orphans-allowlist.txt"
MAC_CATALOG = "apps/bae-macos/bae/bae/Localizable.xcstrings"
MAC_SOURCES = ["apps/bae-macos/bae/Modules", "apps/BaeKit/Sources"]

def allow():
    if ALLOWLIST.exists():
        return {l.strip() for l in ALLOWLIST.read_text().splitlines()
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=pathlib.Path, default=ROOT, help="repository root")
    parser.add_argument("--write-mac-refs", type=pathlib.Path)
    parser.add_argument("--platform", choices=["macos", "android"])
    parser.add_argument("--mac-refs", type=pathlib.Path, action="append", default=[])
    args = parser.parse_args()
    if args.write_mac_refs:
        args.write_mac_refs.write_text(json.dumps(sorted(mac_refs(args.root))))
        return 0

    if args.platform == "macos":
        label = "macOS"
        keys = xcstrings_keys(args.root, MAC_CATALOG)
        used = {k for refs in args.mac_refs for k in json.loads(refs.read_text())}
    elif args.platform == "android":
        label = "Android"
        keys = android_keys(args.root, "apps/bae-android/app/src/main/res/values/strings.xml")
        used = android_refs(args.root, keys)
    else:
        parser.error("name a --platform, or --write-mac-refs")

    allowed = allow()
    orphans = [k for k in keys if k not in used and k not in allowed]
    print(f"=== {label}: {len(orphans)} orphan(s) of {len(keys)} keys ===")
    for k in sorted(orphans):
        print(f"  {k!r}")
    print(f"\nTOTAL candidate orphans: {len(orphans)} (allowlist: {len(allowed)})")
    if orphans:
        print(
            f"\nUnreferenced chrome strings — delete them, or if a key is built "
            f"at runtime add it to {ALLOWLIST.name}.",
            file=sys.stderr,
        )
    return 1 if orphans else 0

if __name__ == "__main__":
    sys.exit(main())
