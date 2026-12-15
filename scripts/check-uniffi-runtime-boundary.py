#!/usr/bin/env python3
"""Reject foreign-language wrappers that put the bridge's async exports on a second thread."""

from pathlib import Path
import argparse
import json
import re
import sys


def reject_flush_on_worker_thread(root: Path, violations: list[str]) -> None:
    """The Avalonia diagnostics flush is an async bridge export, which runs on
    the bridge's runtime: a `Task.Run(...)` around it puts it on a second
    worker thread for nothing."""
    for path in sorted((root / "apps" / "bae-avalonia").rglob("*.cs")):
        masked = mask_non_code(path.read_text())
        for found in re.finditer(r"\bTask\s*\.\s*Run\s*\(", masked):
            opening = found.end() - 1
            closing = matching_bracket(masked, opening, "(", ")")
            if re.search(r"\bFlushDiagnostics\b", masked[opening:closing]):
                violations.append(
                    "Avalonia diagnostics flush duplicates the bridge runtime dispatch"
                )
                return


def reject_detached_async_bridge_calls(root: Path, violations: list[str]) -> None:
    pattern = re.compile(r"Task\.detached(?:\([^)]*\))?\s*\{")
    swift_roots = ("apps/BaeKit", "apps/bae-macos", "apps/bae-ios")
    for path in sorted(
        swift_path
        for base in swift_roots
        for swift_path in (root / base).rglob("*.swift")
        if ".build" not in swift_path.parts and "BaeBridge" not in swift_path.parts
    ):
        source = path.read_text()
        masked = mask_non_code(source)
        for found in pattern.finditer(masked):
            opening = masked.find("{", found.start())
            try:
                closing = matching_brace(masked, opening)
            except ValueError:
                violations.append(
                    f"{path.relative_to(root)} has an unreadable Task.detached body"
                )
                continue
            body = re.sub(
                r"\bawait\s+MainActor\.run\b",
                "MainActor.run",
                source[opening + 1 : closing],
            )
            if re.search(r"\bawait\b", body):
                line = source.count("\n", 0, found.start()) + 1
                violations.append(
                    f"{path.relative_to(root)}:{line} wraps an async bridge call in Task.detached"
                )


def lower_camel(name: str) -> str:
    first, *rest = name.split("_")
    return first + "".join(part.title() for part in rest)


def reject_android_async_worker_wrappers(
    root: Path, async_exports: set[str], violations: list[str]
) -> None:
    if not async_exports:
        return
    pattern = re.compile(r"withContext\s*\([^)]*\)\s*\{")
    method_pattern = re.compile(
        r"\b(" + "|".join(map(re.escape, sorted(async_exports))) + r")\s*\("
    )
    android_root = root / "apps" / "bae-android" / "app" / "src" / "main"
    for path in sorted(android_root.rglob("*.kt")):
        source = path.read_text()
        masked = mask_non_code(source)
        for found in pattern.finditer(masked):
            opening = masked.find("{", found.start())
            try:
                closing = matching_brace(masked, opening)
            except ValueError:
                violations.append(
                    f"{path.relative_to(root)} has an unreadable withContext body"
                )
                continue
            wrapped = method_pattern.search(masked[opening + 1 : closing])
            if wrapped:
                line = source.count("\n", 0, found.start()) + 1
                violations.append(
                    f"{path.relative_to(root)}:{line} wraps async {wrapped.group(1)} "
                    "in withContext"
                )


def mask_non_code(source: str) -> str:
    chars = list(source)
    index = 0
    block_depth = 0
    while index < len(chars):
        if block_depth:
            if source.startswith("/*", index):
                chars[index : index + 2] = "  "
                block_depth += 1
                index += 2
            elif source.startswith("*/", index):
                chars[index : index + 2] = "  "
                block_depth -= 1
                index += 2
            else:
                if chars[index] != "\n":
                    chars[index] = " "
                index += 1
            continue
        if source.startswith("//", index):
            end = source.find("\n", index)
            end = len(source) if end == -1 else end
            chars[index:end] = " " * (end - index)
            index = end
            continue
        if source.startswith("/*", index):
            chars[index : index + 2] = "  "
            block_depth = 1
            index += 2
            continue

        raw = re.match(r"(?:b|c)?r(#+)?\"", source[index:])
        if raw:
            hashes = raw.group(1) or ""
            start_length = raw.end()
            terminator = '"' + hashes
            end = source.find(terminator, index + start_length)
            end = len(source) if end == -1 else end + len(terminator)
            chars[index:end] = " " * (end - index)
            index = end
            continue

        prefix_length = 2 if source.startswith(('b"', 'c"', "b'"), index) else 1
        quote = source[index + prefix_length - 1]
        if quote in ('"', "'"):
            cursor = index + prefix_length
            while cursor < len(source):
                if source[cursor] == "\\":
                    cursor += 2
                    continue
                if source[cursor] == quote:
                    cursor += 1
                    break
                cursor += 1
            chars[index:cursor] = " " * (cursor - index)
            index = cursor
            continue
        index += 1
    return "".join(chars)


def matching_bracket(masked: str, opening: int, open_char: str, close_char: str) -> int:
    depth = 0
    for index in range(opening, len(masked)):
        if masked[index] == open_char:
            depth += 1
        elif masked[index] == close_char:
            depth -= 1
            if depth == 0:
                return index
    raise ValueError(f"unclosed {open_char} at byte {opening}")


def matching_brace(masked: str, opening: int) -> int:
    return matching_bracket(masked, opening, "{", "}")


def exported_methods(path: Path) -> list[tuple[str, bool]]:
    """Each exported method's name and whether it is async."""
    masked = mask_non_code(path.read_text())
    methods: list[tuple[str, bool]] = []
    attribute = re.compile(r"#\s*\[\s*uniffi::export\b")
    method = re.compile(r"\bpub\s+(?:\([^)]*\)\s+)?(async\s+)?fn\s+(\w+)\b")

    for export in attribute.finditer(masked):
        attribute_end = masked.find("]", export.end())
        if attribute_end == -1:
            raise ValueError(f"unclosed export attribute in {path}")
        tail = masked[attribute_end + 1 :]
        impl_match = re.match(r"\s*impl\b", tail)
        if impl_match is None:
            continue
        impl_start = attribute_end + 1 + impl_match.start()
        opening = masked.find("{", impl_start)
        closing = matching_brace(masked, opening)
        impl_masked = masked[opening + 1 : closing]
        for found in method.finditer(impl_masked):
            methods.append((found.group(2), found.group(1) is not None))
    return methods


def async_exports(root: Path) -> set[str]:
    """The generated names of the bridge's async exports. That each runs on its
    owner's runtime is checked by coven's typed lint
    `async_export_off_runtime`, which the landing's clippy runs."""
    return {
        lower_camel(name)
        for crate in (
            "bae-bridge",
            "bae-bridge/shared",
            "bae-bridge/editing",
            "bae-bridge/import",
            "bae-bridge/people",
            "bae-bridge/playback",
            "bae-bridge/playlists",
            "bae-bridge/search",
            "bae-bridge/albums",
            "bae-bridge/settings",
            "bae-bridge/transfers",
            "bae-bridge/sync",
        )
        for path in sorted((root / crate).rglob("*.rs"))
        for name, is_async in exported_methods(path)
        if is_async
    }


def check_apps(root: Path, exports: set[str]) -> list[str]:
    violations: list[str] = []
    reject_flush_on_worker_thread(root, violations)
    reject_detached_async_bridge_calls(root, violations)
    reject_android_async_worker_wrappers(root, exports, violations)
    return violations


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).absolute().parent.parent,
        help="repository root",
    )
    parser.add_argument(
        "--write-async-exports",
        type=Path,
        help="write the bridge's async exports to this file, and check nothing",
    )
    parser.add_argument(
        "--async-exports",
        type=Path,
        help="check the apps with the exports in this file",
    )
    args = parser.parse_args()
    if args.write_async_exports:
        args.write_async_exports.write_text(json.dumps(sorted(async_exports(args.root))))
        return 0
    if args.async_exports:
        exports = set(json.loads(args.async_exports.read_text()))
    else:
        exports = async_exports(args.root)
    violations = check_apps(args.root, exports)
    if violations:
        print("UniFFI runtime boundary violations:", file=sys.stderr)
        for violation in violations:
            print(f"  {violation}", file=sys.stderr)
        return 1
    print(f"UniFFI runtime boundary: no foreign worker wraps any of {len(exports)} async exports")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
