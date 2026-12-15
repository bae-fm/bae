#!/usr/bin/env python3
"""The macOS chrome-string gate: compiled code ⇄ Localizable.xcstrings.

The Swift compiler writes each file's localizable strings to a .stringsdata
file during compilation (the `swift.emit_localized_strings` feature of the
app's modules, bazel/macos/swift.bzl). This script unions that ground truth for
the app's modules and BaeKit's, and holds it against the macOS app's
Localizable.xcstrings:

  1. every extracted key has a catalog entry;
  2. every catalog entry is extracted from compiled code (no orphans), unless
     the build intentionally contains only a subset of the product's features;
  3. every catalog entry carries a "translated"-state value for every locale
     bae ships (`loc-gen locales`, i.e. bae-loc's TARGET_LOCALES — this script
     keeps no list of its own).

Exits non-zero listing every offender. Xcode's parser-based catalog sync is
not trustworthy for this codebase — it misses strings in some closure shapes
and then prunes their keys — so only the compile-emitted data is used.

The catalog has one truth for what belongs in it: the build this rides is the
fullest edition, so a key behind a feature flag is extracted and must be
present. An edition that compiles less carries surplus keys, which are inert
data — there is no per-edition key set.
"""

import argparse
import json
import subprocess
import sys
from pathlib import Path

CATALOG = Path("apps/bae-macos/bae/bae/Localizable.xcstrings")


def extracted_keys(folders: list[Path]) -> set[str]:
    """The keys of the strings that the compile of each module found, from the
    .stringsdata files under `folders`, the compiles' output."""
    files = sorted(
        file
        for folder in folders
        for file in folder.rglob("*.stringsdata")
        if file.is_file()
    )
    if not files:
        sys.exit(f"no .stringsdata under {', '.join(map(str, folders))}")
    keys: set[str] = set()
    for file in files:
        for entry in json.loads(file.read_text()).get("tables", {}).get("Localizable", []):
            keys.add(entry["key"])
    return keys


def target_locales(loc_gen: Path) -> set[str]:
    """The shipping locale set, straight from bae-loc's TARGET_LOCALES."""
    out = subprocess.run(
        [loc_gen, "locales"],
        capture_output=True,
        text=True,
    )
    if out.returncode != 0:
        sys.exit(f"`loc-gen locales` failed:\n{out.stderr}")
    locales = {line.strip() for line in out.stdout.splitlines() if line.strip()}
    if not locales:
        sys.exit("`loc-gen locales` printed nothing")
    return locales


def translated(localization: dict) -> bool:
    """A localization carries either a plain stringUnit or per-plural
    variations; it counts as translated when every unit it has is."""
    if "stringUnit" in localization:
        unit = localization["stringUnit"]
        return unit.get("state") == "translated" and bool(unit.get("value"))
    variations = localization.get("variations", {}).get("plural", {})
    if not variations:
        return False
    return all(
        v.get("stringUnit", {}).get("state") == "translated"
        and bool(v.get("stringUnit", {}).get("value"))
        for v in variations.values()
    )


def untranslated(entry: dict, locales: set[str]) -> list[str]:
    """The target locales this entry has no translated value for. The source
    language is not among them — the key itself is the English source, so an
    explicit en slot is optional."""
    localizations = entry.get("localizations", {})
    return [
        locale
        for locale in sorted(locales)
        if not translated(localizations.get(locale, {}))
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--stringsdata",
        type=Path,
        nargs="+",
        required=True,
        help="the folders of the .stringsdata files that the app's compile wrote",
    )
    parser.add_argument(
        "--catalog",
        type=Path,
        default=CATALOG,
        help="the app's string catalog",
    )
    parser.add_argument(
        "--loc-gen",
        type=Path,
        required=True,
        help="bae-loc's loc-gen program",
    )
    parser.add_argument(
        "--allow-unreferenced-catalog-keys",
        action="store_true",
        help=(
            "check compiled keys and translations without treating catalog keys "
            "from a feature-rich build as orphans"
        ),
    )
    args = parser.parse_args()

    extracted = extracted_keys(args.stringsdata)
    catalog = json.loads(args.catalog.read_text())["strings"]
    locales = target_locales(args.loc_gen)

    missing = sorted(extracted - catalog.keys())
    orphans = (
        []
        if args.allow_unreferenced_catalog_keys
        else sorted(catalog.keys() - extracted)
    )
    gaps = {
        key: locs
        for key in sorted(catalog)
        if (locs := untranslated(catalog[key], locales))
    }

    ok = True
    if missing:
        ok = False
        print(f"❌ {len(missing)} extracted string(s) missing from the catalog")
        print("   (translate them, or Text(verbatim:) if not prose):")
        for key in missing:
            print(f"   + {key!r}")
    if orphans:
        ok = False
        print(f"❌ {len(orphans)} catalog key(s) no compiled code references:")
        for key in orphans:
            print(f"   - {key!r}")
    if gaps:
        ok = False
        print(f"❌ {len(gaps)} catalog key(s) missing translations:")
        for key, locs in gaps.items():
            print(f"   ~ {key!r}: {', '.join(locs)}")
    if not ok:
        return 1
    relationship = (
        "compiled strings are present in the catalog"
        if args.allow_unreferenced_catalog_keys
        else "catalog and code agree"
    )
    print(f"✓ {len(extracted)} strings, {len(locales)} locales — {relationship}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
