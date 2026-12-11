"""The universe of the bridge's third-party crates (crates_bridge): the
manifest that names them, with the features cargo turns on, and its lock."""

import json
import re
import shutil
import sys
import tempfile
import tomllib
from pathlib import Path

from cargo_resolution import CARGO, CONFIGS, HOST, MEMBER_IDS, PACKAGES, ROOT, run

ROOT_MANIFEST = tomllib.loads((ROOT / "Cargo.toml").read_text())
PATCHED = set(ROOT_MANIFEST.get("patch", {}).get("crates-io", {}))


def toml_string(value):
    return json.dumps(value)


def dependency_line(package_id, features):
    package = PACKAGES[package_id]
    name, version = package["name"], package["version"]
    key = re.sub(r"[^A-Za-z0-9_-]", "_", f"{name}-{version}")
    fields = [f"package = {toml_string(name)}"]
    source = package.get("source") or ""
    if source.startswith("git+") and name not in PATCHED:
        url, _, rest = source[4:].partition("?")
        query = rest.split("#", 1)[0]
        fields.append(f"git = {toml_string(url)}")
        for part in query.split("&"):
            if part:
                k, v = part.split("=", 1)
                fields.append(f"{k} = {toml_string(v)}")
    else:
        fields.append(f'version = "={version}"')
    fields.append("default-features = false")
    named = sorted(f for f in features if f != "default")
    if "default" in features:
        fields[-1] = "default-features = true"
    if named:
        fields.append("features = [" + ", ".join(toml_string(f) for f in named) + "]")
    return f"{key} = {{ {', '.join(fields)} }}"


def patch_table():
    lines = []
    for name, spec in ROOT_MANIFEST.get("patch", {}).get("crates-io", {}).items():
        parts = ", ".join(f"{k} = {toml_string(v)}" for k, v in spec.items())
        lines.append(f"{name} = {{ {parts} }}")
    return lines


def universe_tables(per_config):
    """Each triple's third-party crates, with the features cargo turns on in
    each, over the bridge configurations."""
    tables = {}
    for config in [c for c in CONFIGS if c.universe == "crates_bridge"]:
        for triple, _, resolution in per_config[config.name]:
            for (package_id, host), features in resolution.units.items():
                if package_id in MEMBER_IDS:
                    continue
                table = tables.setdefault(HOST if host else triple, {})
                table.setdefault(package_id, set()).update(features)
    return tables


def universe_manifest(tables):
    """The manifest that names each third-party crate of the bridge
    configurations, with its features, under the triple it is built for."""
    out = [
        "# The third-party crates of the bridge's builds (tools/bazel-gen/gen.py's",
        "# CONFIGS), each with the features cargo turns on, under the triple cargo",
        "# builds it for: a build script's and a proc macro's crates under the host's.",
        "",
        "[package]",
        'name = "bae-bridge-universe"',
        'version = "0.0.0"',
        'edition = "2021"',
        "publish = false",
        "",
        "[lib]",
        'path = "lib.rs"',
        "",
        "[workspace]",
        "",
    ]
    for triple in sorted(tables):
        out.append(f'[target.{triple}.dependencies]')
        for package_id in sorted(tables[triple], key=lambda i: (PACKAGES[i]["name"], PACKAGES[i]["version"])):
            out.append(dependency_line(package_id, tables[triple][package_id]))
        out.append("")
    out.append("[patch.crates-io]")
    out.extend(patch_table())
    out.append("")
    return "\n".join(out)


def universe_lock(manifest_text):
    """The Cargo.lock cargo writes for a universe manifest, from the
    workspace's own lock, so every version stays the workspace's."""
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        (folder / "Cargo.toml").write_text(manifest_text)
        (folder / "lib.rs").write_text("")
        shutil.copy(ROOT / "Cargo.lock", folder / "Cargo.lock")
        run([CARGO, "metadata", "--format-version", "1", "--offline", "--manifest-path", str(folder / "Cargo.toml")])
        lock = (folder / "Cargo.lock").read_text()
    # Each crate of the universe is one of the workspace's, at the same
    # version, from the same source, with the same checksum, so the bridge
    # ships what cargo would.
    def entries(text):
        return {
            (p["name"], p["version"], p.get("source"), p.get("checksum"))
            for p in tomllib.loads(text)["package"]
            if p["name"] != "bae-bridge-universe"
        }

    strays = entries(lock) - entries((ROOT / "Cargo.lock").read_text())
    if strays:
        sys.exit("the bridge's universe resolved crates the workspace's Cargo.lock lacks:\n"
                 + "\n".join(f"  {n} {v} {s}" for n, v, s, _ in sorted(strays, key=str)))
    return lock
