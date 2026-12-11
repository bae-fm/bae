#!/usr/bin/env python3
"""check-deny.py <cargo-deny> <cargo> <rustc> <manifests> <check>...

cargo-deny's `check` of the workspace's dependencies (deny.toml), for the
checks named: advisories, licenses, bans or sources. It reads the dependency
graph through `cargo metadata`, which downloads every dependency's manifest,
and fetches the advisory database, so it needs the network.

`<manifests>` holds the workspace's manifests as deny-manifest.py writes them,
each at its crate's path. This copies them into a workspace of its own, with
Cargo.lock and deny.toml, and writes an empty library for each package, which
cargo wants to exist.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path


def main() -> int:
    deny, cargo, rustc = (str(Path(argument).absolute()) for argument in sys.argv[1:4])
    manifests, checks = Path(sys.argv[4]), sys.argv[5:]
    tree = Path(os.environ["TEST_TMPDIR"])
    workspace = tree / "workspace"
    for manifest_path in manifests.glob("**/Cargo.toml"):
        copy = workspace / manifest_path.relative_to(manifests)
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(manifest_path, copy)
        manifest = tomllib.loads(manifest_path.read_text())
        if "package" in manifest:
            library = copy.parent / manifest.get("lib", {}).get("path", "src/lib.rs")
            library.parent.mkdir(parents=True, exist_ok=True)
            library.write_text("")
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
    return subprocess.run([deny, "check", *checks], cwd=workspace, env=environment).returncode


if __name__ == "__main__":
    sys.exit(main())
