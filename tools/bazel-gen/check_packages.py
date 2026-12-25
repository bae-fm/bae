"""Writes the list of bae's packages and the kinds of file each holds
(bazel/check_packages.bzl), from the files in the tree.

Usage, from the top of the repository:

    python3 tools/bazel-gen/check_packages.py [--check]

Bazel checks that list as it loads the packages (check_srcs() in
bazel/check_srcs.bzl), so a stale list can stop a Bazel command, `bazel run` of
this script included. With --check, the script writes nothing and fails when
the list differs from what it would write.
"""

import ast
import json
import os
import re
import subprocess
import sys
from pathlib import Path

# The checkout: the one `bazel run` names, else the current folder.
ROOT = Path(os.environ.get("BUILD_WORKSPACE_DIRECTORY") or os.getcwd())
HEADER = "# Written by tools/bazel-gen/check_packages.py from the files in the tree; do not edit.\n"
PACKAGES_FILE = Path("bazel/check_packages.bzl")
SRCS = Path("bazel/check_srcs.bzl")


def git_files(*arguments):
    listed = subprocess.run(
        ["git", "ls-files", "-z", *arguments], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True
    ).stdout
    return sorted(name for name in listed.split("\0") if name)


def bzl_kinds(text):
    """KINDS of bazel/check_srcs.bzl: each kind's globs within a package."""
    body = re.search(r"^KINDS = (\{\n.*?^\})", text, re.M | re.S)
    if not body:
        raise SystemExit(f"{SRCS}: no KINDS")
    return ast.literal_eval(re.sub(r"#.*", "", body.group(1)))


def bazel_ignored():
    return {
        line.strip()
        for line in (ROOT / ".bazelignore").read_text().splitlines()
        if line.strip() and not line.startswith("#")
    }


def tree_files(text):
    """Every file that Bazel's globs in check_srcs() see: the tree but git's
    folder, .bazelignore's folders and IGNORED's paths, with the folders of
    TRACKED_UNDER_IGNORED kept. In a Bazel test's runfiles the tree is the
    test's inputs, without the files Bazel wrote for the test itself, which
    link into bazel-out."""
    ignored = [glob_pattern(glob) for glob in bzl_list(text, "IGNORED")]
    tracked = bzl_list(text, "TRACKED_UNDER_IGNORED")
    hidden = bazel_ignored() | {".git"}

    def kept(name):
        if any(name == folder or name.startswith(folder + "/") for folder in tracked):
            return True
        return not any(pattern.match(name) for pattern in ignored)

    def holds_kept(folder):
        return any(other.startswith(folder + "/") for other in tracked) or kept(folder + "/x")

    files = []
    for folder, folders, names in os.walk(ROOT, followlinks=True):
        prefix = Path(folder).relative_to(ROOT).as_posix()
        prefix = "" if prefix == "." else prefix + "/"
        folders[:] = [
            name for name in folders if prefix + name not in hidden and holds_kept(prefix + name)
        ]
        files += [
            prefix + name
            for name in names
            if kept(prefix + name) and "/bazel-out/" not in os.path.realpath(os.path.join(folder, name))
        ]
    return files


def packages_file():
    """bazel/check_packages.bzl: each package with the kinds of file it holds,
    which check_srcs() declares a filegroup for."""
    text = (ROOT / SRCS).read_text()
    kinds = {kind: [glob_pattern(glob) for glob in globs] for kind, globs in bzl_kinds(text).items()}
    files = set(tree_files(text))
    packages = {str(Path(name).parent) for name in files if Path(name).name == "BUILD.bazel"}
    packages = {"" if package == "." else package for package in packages}
    held = {package: set() for package in packages}
    for name in files:
        package = str(Path(name).parent)
        while package not in held and package != ".":
            package = str(Path(package).parent)
        package = "" if package == "." else package
        inside = name[len(package) + 1 :] if package else name
        held[package] |= {kind for kind, patterns in kinds.items() if any(p.match(inside) for p in patterns)}
    lines = "".join(
        f'    "{package}": [{", ".join(json.dumps(kind) for kind in sorted(held[package]))}],\n'
        for package in sorted(held)
    )
    return (
        HEADER
        + '"""Every package of the repository, the root\'s as "", with the kinds of\n'
        + 'file it holds (bazel/check_srcs.bzl)."""\n\n'
        + f"PACKAGES = {{\n{lines}}}\n"
    )


def bzl_list(text: str, name: str) -> list[str]:
    body = re.search(rf"^{name} = \[\n(.*?)^\]", text, re.M | re.S)
    if not body:
        raise SystemExit(f"{SRCS}: no {name} list")
    return re.findall(r'^\s*"([^"]+)",', body.group(1), re.M)


def glob_pattern(glob: str) -> re.Pattern[str]:
    """A Bazel glob as a regular expression: `**` is any number of folders,
    `*` any part of one name but a leading dot."""
    parts = []
    for index, segment in enumerate(glob.split("/")):
        last = index == len(glob.split("/")) - 1
        if segment == "**":
            parts.append("(?:.*)" if last else "(?:[^/]+/)*")
            continue
        piece = "".join("[^/]*" if char == "*" else re.escape(char) for char in segment)
        # As in a shell, Bazel's `*` at the start of a name matches no
        # leading dot: `*.yml` misses `.swiftlint.yml`.
        if segment.startswith("*"):
            piece = r"(?!\.)" + piece
        parts.append(piece if last else piece + "/")
    return re.compile("".join(parts) + "$")


def excluded_tracked_files(tracked) -> list[str]:
    text = (ROOT / SRCS).read_text()
    ignored = [glob_pattern(glob) for glob in bzl_list(text, "IGNORED")]
    tracked_folders = bzl_list(text, "TRACKED_UNDER_IGNORED")
    hidden_folders = bazel_ignored()

    def hidden(name: str) -> bool:
        return any(name == folder or name.startswith(folder + "/") for folder in hidden_folders)

    def excluded(name: str) -> bool:
        if any(name.startswith(folder + "/") for folder in tracked_folders):
            return False
        return any(pattern.match(name) for pattern in ignored)

    problems = []
    for name in tracked:
        if hidden(name) or excluded(name):
            problems.append(f"{name}: git tracks it, and IGNORED in {SRCS} or .bazelignore excludes it")
    return problems


def main():
    check = "--check" in sys.argv[1:]
    # The tracked files that no check would read: git knows them only in a
    # checkout.
    excluded = excluded_tracked_files(git_files("--cached"))
    if excluded:
        sys.exit("\n".join(excluded))
    text = packages_file()
    target = ROOT / PACKAGES_FILE
    if target.exists() and target.read_text() == text:
        return
    if check:
        sys.exit(f"{PACKAGES_FILE} differs from the tree; from the top of the repository, run python3 tools/bazel-gen/check_packages.py")
    target.write_text(text)


if __name__ == "__main__":
    main()
