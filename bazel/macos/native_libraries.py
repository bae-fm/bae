"""Finds the dylibs a Rust static library links, from its build scripts' link
flags, and writes the app's link arguments for them and the folder of dylibs
the app carries in Contents/Frameworks.

The build scripts name each library as cargo does: `-l[KIND=]NAME` lines in
their linker flags files and `-Lnative=DIR` lines in their search path files,
with `${pwd}` for the folder the action runs in and `${PATH}` for a path of
the build's outputs. A library of kind `static` is in the static library
already. A dylib or plain library that a search folder holds as lib<NAME>.dylib
is linked by its copy in the frameworks folder; any other plain library, and
each framework, is the system's, passed to the linker as it is.

Each linked dylib is carried under the name it is installed by
(@rpath/<name>), and so is each @rpath dylib that a carried one loads, from
the first search folder that holds a dylib of that install name: dyld then
loads each library once, under one name.

Usage: native_libraries.py --linkflags F... --searchpaths F... \
           --params OUT --frameworks DIR
"""

import argparse
import os
import re
import shutil
import struct
import sys

LC_REQ_DYLD = 0x80000000
LC_ID_DYLIB = 0xD
LOAD_COMMANDS = {
    0xC,  # LC_LOAD_DYLIB
    0x18 | LC_REQ_DYLD,  # LC_LOAD_WEAK_DYLIB
    0x1F | LC_REQ_DYLD,  # LC_REEXPORT_DYLIB
    0x20,  # LC_LAZY_LOAD_DYLIB
    0x23 | LC_REQ_DYLD,  # LC_LOAD_UPWARD_DYLIB
}
MH_MAGIC_64 = 0xFEEDFACF


def dylib_commands(path):
    """The install name of the thin 64-bit Mach-O dylib at path, and the
    names it loads."""
    with open(path, "rb") as stream:
        data = stream.read()
    magic, _, _, _, ncmds, _, _, _ = struct.unpack_from("<8I", data, 0)
    if magic != MH_MAGIC_64:
        sys.exit(f"{path} is not a thin 64-bit Mach-O file")
    offset = 32
    install_name, loads = None, []
    for _ in range(ncmds):
        cmd, size, name_offset = struct.unpack_from("<3I", data, offset)
        if cmd == LC_ID_DYLIB or cmd in LOAD_COMMANDS:
            raw = data[offset + name_offset : offset + size]
            name = raw.split(b"\0", 1)[0].decode()
            if cmd == LC_ID_DYLIB:
                install_name = name
            else:
                loads.append(name)
        offset += size
    return install_name, loads


def expand(line):
    """A search path line's folder, relative to the action's folder."""
    path = re.sub(r"\$\{([^}]*)\}", lambda m: "." if m.group(1) == "pwd" else m.group(1), line)
    return os.path.normpath(path)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--linkflags", nargs="*", default=[])
    parser.add_argument("--searchpaths", nargs="*", default=[])
    parser.add_argument("--params", required=True)
    parser.add_argument("--frameworks", required=True)
    args = parser.parse_args()

    search = []
    for path in args.searchpaths:
        for line in open(path).read().split():
            if line.startswith("-Lnative="):
                folder = expand(line[len("-Lnative=") :])
                if folder not in search:
                    search.append(folder)

    params, linked = [], []
    for path in args.linkflags:
        for flag in open(path).read().split():
            if not flag.startswith("-l"):
                sys.exit(f"{path}: unexpected link flag {flag}")
            kind, _, name = flag[2:].rpartition("=")
            if kind == "static":
                continue
            if kind == "framework":
                params += ["-framework", name]
                continue
            found = next(
                (os.path.join(d, f"lib{name}.dylib") for d in search if os.path.isfile(os.path.join(d, f"lib{name}.dylib"))),
                None,
            )
            if found is None:
                if kind == "dylib":
                    sys.exit(f"{path} links the dylib {name}, which no search folder holds: {search}")
                params.append(f"-l{name}")
            elif found not in linked:
                linked.append(found)

    # Each search folder's dylibs by the name they are installed by.
    by_install_name = {}
    for folder in search:
        for entry in sorted(os.listdir(folder)):
            path = os.path.join(folder, entry)
            if entry.endswith(".dylib") and os.path.isfile(path):
                install_name, _ = dylib_commands(path)
                by_install_name.setdefault(install_name, path)

    os.makedirs(args.frameworks, exist_ok=True)
    linked_names = [dylib_commands(path)[0] for path in linked]
    pending = list(linked_names)
    carried = set()
    while pending:
        install_name = pending.pop()
        if install_name in carried:
            continue
        if not install_name.startswith("@rpath/") or "/" in install_name[len("@rpath/") :]:
            sys.exit(f"a linked dylib is installed as {install_name}, not as @rpath/<name>")
        source = by_install_name.get(install_name)
        if source is None:
            sys.exit(f"no search folder holds a dylib installed as {install_name}: {search}")
        carried.add(install_name)
        target = os.path.join(args.frameworks, install_name[len("@rpath/") :])
        shutil.copyfile(source, target)
        os.chmod(target, 0o755)
        pending += [name for name in dylib_commands(source)[1] if name.startswith("@rpath/")]

    # The link names each dylib by its copy, so that it reads no build script's
    # folder: the copy has the install name the binary loads.
    params += [os.path.join(args.frameworks, name[len("@rpath/") :]) for name in linked_names]
    with open(args.params, "w") as out:
        out.write("".join(f"{param}\n" for param in params))


if __name__ == "__main__":
    main()
