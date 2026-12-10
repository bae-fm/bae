#!/usr/bin/env python3
"""check-deny.py <cargo-deny> <cargo> <rustc>

cargo-deny's checks of the workspace's dependencies (deny.toml): their
advisories, licenses, bans and sources. It reads the dependency graph through
`cargo metadata`, which downloads every dependency's manifest, and fetches the
advisory database, so the check needs the network.

The check's inputs are the Cargo manifests, Cargo.lock and deny.toml alone,
so an edit to a crate's code never reruns it. cargo still wants each target's
file to exist, so this copies the manifests into a workspace of its own and
writes an empty file for each target and build script they name or cargo
infers.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path


def target_files(manifest: dict) -> set[str]:
    """The files of a crate's targets that cargo reads: the paths its
    manifest names, the inferred library, and the build script that `links`
    or `build` calls for."""
    package = manifest.get("package", {})
    files = {manifest.get("lib", {}).get("path", "src/lib.rs")}
    defaults = {"bin": "src/bin/{}.rs", "test": "tests/{}.rs", "bench": "benches/{}.rs", "example": "examples/{}.rs"}
    for kind, default in defaults.items():
        for target in manifest.get(kind, []):
            if "path" in target:
                files.add(target["path"])
            elif kind == "bin" and target.get("name") == package.get("name"):
                files.add("src/main.rs")
            else:
                files.add(default.format(target["name"]))
    build = package.get("build")
    if isinstance(build, str):
        files.add(build)
    elif build is True or "links" in package:
        files.add("build.rs")
    return files


def main() -> int:
    deny, cargo, rustc = (str(Path(argument).absolute()) for argument in sys.argv[1:4])
    tree = Path(os.environ["TEST_TMPDIR"])
    workspace = tree / "workspace"
    for manifest_path in Path(".").glob("**/Cargo.toml"):
        copy = workspace / manifest_path
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(manifest_path, copy)
        for name in target_files(tomllib.loads(manifest_path.read_text())):
            stub = copy.parent / name
            if not stub.exists():
                stub.parent.mkdir(parents=True, exist_ok=True)
                stub.write_text("")
    for name in ("Cargo.lock", "deny.toml"):
        shutil.copyfile(name, workspace / name)
    environment = dict(
        os.environ,
        CARGO=cargo,
        RUSTC=rustc,
        CARGO_HOME=str(tree / "cargo-home"),
        # .cargo/config.toml's sccache, which the test's machine need not have.
        RUSTC_WRAPPER="",
    )
    return subprocess.run([deny, "check"], cwd=workspace, env=environment).returncode


if __name__ == "__main__":
    sys.exit(main())
