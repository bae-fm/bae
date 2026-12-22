"""Stage the app or a Rust test with its Windows runtime and check its imports."""

import os
from pathlib import Path
import shutil
import subprocess
import sys


def stage(cpu, binary, external, output, destination):
    destination.mkdir()
    program = destination / binary.name
    shutil.copyfile(binary, program)
    for folder in (external / f"+native_dists+ffmpeg_windows_{cpu}/bin",
                   output / "bazel/deps/libvips_windows/bin"):
        libraries = list(folder.glob("*.dll"))
        if not libraries:
            raise SystemExit(f"{folder} contains no DLLs")
        for library in libraries:
            target = destination / library.name
            if target.exists():
                raise SystemExit(f"Two Windows libraries use the name {library.name}")
            shutil.copyfile(library, target)
    subprocess.run([sys.executable, "scripts/check-bundled-libraries.py",
                    "--pe-machine", cpu, destination], check=True)
    return program


def main(cpu, command, *args):
    if command == "--stage-app":
        execution_root, output, destination = map(Path, args)
        stage(cpu, output / "apps/bae-gpui/bae.exe", execution_root / "external",
              output, destination)
        return 0

    # Bazel runs --run_under in the workspace inside the test's runfiles.
    # Keep that working directory for fixtures. A sharded target runs the
    # shard launcher with the actual Rust executable as its first argument.
    launcher = []
    if int(os.environ.get("TEST_TOTAL_SHARDS", "0")) > 1:
        launcher = [command]
        command, *args = args
    program = stage(cpu, Path(command), Path(os.environ["TEST_SRCDIR"]), Path.cwd(),
                    Path(os.environ["TEST_TMPDIR"]) / "bin")
    return subprocess.call([*launcher, program, *args])


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
