"""Assemble the folder of the GPUI app that a release ships (release.bzl).

On Linux the program and its crash reporter go in bin/ and the shared libraries
it loads, each under the name it is loaded by, in lib/, where the program's
runpath points. On Windows the DLLs go beside the program, where the loader
looks first. Either folder has the notices in licenses/, among them the licence
texts of the libraries it bundles, and staging fails when one is missing.

The program's symbols go to a folder of their own: on Linux this splits them
from the program, and on Windows the linker wrote them to a PDB.
"""

import argparse
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys


def load_checker(path):
    spec = importlib.util.spec_from_file_location("check_bundled_libraries", path)
    module = importlib.util.module_from_spec(spec)
    # dataclasses look their module up here.
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def library_files(paths):
    """The files under the archives' paths, by name."""
    found = {}
    for path in paths:
        files = [path] if path.is_file() else [f for f in path.rglob("*") if f.is_file()]
        for file in files:
            found.setdefault(file.name, file)
    return found


def copy(source, target, mode):
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        sys.exit(f"two files of the app are named {target.name}")
    shutil.copyfile(source, target)
    os.chmod(target, mode)


def stage_linux(args, checker):
    program = args.app / "bin" / args.name
    copy(args.program, program, 0o755)
    debug = args.symbols / f"{args.name}.debug"
    subprocess.run([args.objcopy, "--only-keep-debug", program, debug], check=True)
    # The debug link names the symbols file, and the build ID, which both files
    # keep, is what a crash report matches them by.
    subprocess.run([args.objcopy, "--strip-all", f"--add-gnu-debuglink={debug}", program], check=True)
    for file in args.beside:
        copy(file, args.app / "bin" / file.name, 0o755)

    # The libraries that the program loads and that those load in turn. The
    # archives also have the names that a link looks for, and libraries that
    # the app does not load.
    libraries = library_files(args.libraries)
    pending = checker.parse_elf(program.read_bytes()).needed
    carried, system = set(), set()
    while pending:
        name = pending.pop()
        if name in carried or name in system:
            continue
        if name not in libraries:
            system.add(name)
            continue
        carried.add(name)
        copy(libraries[name], args.app / "lib" / name, 0o755)
        pending += checker.parse_elf(libraries[name].read_bytes()).needed
    if not carried:
        sys.exit(f"{program} loads none of the bundled libraries")
    print(f"{args.name} carries {', '.join(sorted(carried))}", file=sys.stderr)
    print(f"{args.name} loads {', '.join(sorted(system))} from the system", file=sys.stderr)


def stage_windows(args):
    copy(args.program, args.app / f"{args.name}.exe", 0o755)
    for pdb in args.pdb:
        copy(pdb, args.symbols / f"{args.name}.pdb", 0o644)
    if not args.pdb:
        sys.exit("the linker wrote no PDB for the program")
    dlls = [f for name, f in library_files(args.libraries).items() if name.lower().endswith(".dll")]
    for file in dlls + args.beside:
        copy(file, args.app / file.name, 0o755)
    subprocess.run([sys.executable, args.checker, "--pe-machine", args.windows,
                    "--windows-app", args.app], check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--checker", type=Path, required=True)
    parser.add_argument("--licenses-checker", type=Path, required=True)
    parser.add_argument("--name", required=True)
    parser.add_argument("--program", type=Path, required=True)
    parser.add_argument("--libraries", type=Path, nargs="*", default=[])
    parser.add_argument("--beside", type=Path, nargs="*", default=[])
    parser.add_argument("--notices", type=Path, nargs="*", default=[])
    parser.add_argument("--pdb", type=Path, nargs="*", default=[])
    parser.add_argument("--app", type=Path, required=True)
    parser.add_argument("--symbols", type=Path, required=True)
    parser.add_argument("--objcopy")
    parser.add_argument("--windows", metavar="CPU")
    args = parser.parse_args()

    args.symbols.mkdir(parents=True, exist_ok=True)
    if args.windows:
        stage_windows(args)
    else:
        stage_linux(args, load_checker(args.checker))
    for notice in args.notices:
        copy(notice, args.app / "licenses" / notice.name, 0o644)
    subprocess.run([sys.executable, args.licenses_checker,
                    "windows" if args.windows else "linux", args.app], check=True)


if __name__ == "__main__":
    main()
