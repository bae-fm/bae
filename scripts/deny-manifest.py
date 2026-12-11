#!/usr/bin/env python3
"""deny-manifest.py <Cargo.toml>... <output>

Writes the part of a Cargo manifest that decides the dependency graph that
cargo-deny reads: the package, its library, its dependencies, its features,
and the workspace's members, dependencies and patches. It leaves out what
changes no dependency, such as lints, profiles, binaries, tests and benches,
so an edit to those reruns no cargo-deny check. Of the manifests named, it
reads the one called Cargo.toml.
"""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

DROPPED = {"badges", "bench", "bin", "example", "lints", "profile", "test"}
# `build` and `links` go too: a package that names either needs a build script,
# and check-deny.py's workspace has none.
DROPPED_PACKAGE = {
    "autobenches",
    "autobins",
    "autoexamples",
    "autolib",
    "autotests",
    "build",
    "default-run",
    "links",
    "metadata",
}
DROPPED_WORKSPACE = {"lints", "metadata"}


def without(table: dict, keys: set[str]) -> dict:
    return {key: value for key, value in table.items() if key not in keys}


def dependency_part(manifest: dict) -> dict:
    """`manifest` without what changes no dependency."""
    part = without(manifest, DROPPED)
    for name, keys in (("package", DROPPED_PACKAGE), ("workspace", DROPPED_WORKSPACE)):
        if name in part:
            part[name] = without(part[name], keys)
    return part


def value(item: object) -> str:
    """`item` as a TOML value, a table as an inline one. JSON writes strings,
    numbers and booleans as TOML does."""
    if isinstance(item, dict):
        entries = ", ".join(f"{value(key)} = {value(entry)}" for key, entry in item.items())
        return "{" + entries + "}"
    if isinstance(item, list):
        return "[" + ", ".join(value(entry) for entry in item) + "]"
    if isinstance(item, (str, bool, int, float)):
        return json.dumps(item, ensure_ascii=False)
    raise ValueError(f"a manifest value of type {type(item).__name__}: {item}")


def toml(manifest: dict) -> str:
    return "".join(f"{value(key)} = {value(item)}\n" for key, item in manifest.items())


def main() -> int:
    *sources, output = sys.argv[1:]
    [source] = [path for path in map(Path, sources) if path.name == "Cargo.toml"]
    manifest = tomllib.loads(source.read_text())
    Path(output).write_text(toml(dependency_part(manifest)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
