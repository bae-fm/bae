"""Stage the app or a Rust test with its Windows runtime and check its imports."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def media_files(cpu, external, output):
    for folder in (external / f"+native_dists+ffmpeg_windows_{cpu}/bin",
                   output / "bazel/deps/libvips_windows/bin"):
        libraries = list(folder.glob("*.dll"))
        if not libraries:
            raise SystemExit(f"{folder} contains no DLLs")
        yield from libraries


def stage(cpu, binary, runtime, destination):
    destination.mkdir()
    program = destination / binary.name
    shutil.copyfile(binary, program)
    for source in runtime:
        target = destination / source.name
        if target.exists():
            raise SystemExit(f"Two Windows runtime files use the name {source.name}")
        shutil.copyfile(source, target)
    subprocess.run([sys.executable, "scripts/check-bundled-libraries.py",
                    "--pe-machine", cpu, destination], check=True)
    return program


def main(cpu, command, *args):
    if command == "--stage-app":
        execution_root, output, destination = map(Path, args)
        runtime = media_files(cpu, execution_root / "external", output)
        stage(cpu, output / "apps/bae-gpui/bae.exe", runtime, destination)
        return 0

    # Bazel runs --run_under in the workspace inside the test's runfiles.
    # Keep that working directory for fixtures. A sharded target runs the
    # shard launcher with the actual Rust executable as its first argument.
    launcher = []
    if int(os.environ.get("TEST_TOTAL_SHARDS", "0")) > 1:
        launcher = [command]
        command, *args = args
    binary = Path(command)
    if names := os.environ.get("BAE_WINDOWS_TEST_RUNTIME"):
        runtime = (binary.with_name(name) for name in names.split(";"))
    else:
        runtime = media_files(cpu, Path(os.environ["TEST_SRCDIR"]), Path.cwd())
    # Release the executable, symbols and DLLs as each shard finishes.
    with tempfile.TemporaryDirectory(dir=os.environ["TEST_TMPDIR"]) as directory:
        program = stage(cpu, binary, runtime, Path(directory) / "bin")
        shutil.copyfile(binary.with_suffix(".pdb"), program.with_suffix(".pdb"))
        return subprocess.call([*launcher, program, *args])


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
